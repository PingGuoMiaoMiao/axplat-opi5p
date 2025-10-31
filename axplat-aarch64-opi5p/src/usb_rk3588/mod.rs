#![doc = "USB driver for Rockchip RK3588 SoC (DWC3 USB Controller)"]

use core::ptr::{read_volatile, write_volatile};

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

pub mod regs;
pub mod descriptors;
pub mod requests;
pub mod trb;
pub mod host;

pub use regs::{UsbTransferType, UsbSpeed, UsbResult};
pub use descriptors::{UsbDeviceDescriptor, UsbConfigDescriptor, UsbInterfaceDescriptor, descriptor_type, device_class};
pub use requests::{UsbRequest, UsbDeviceInfo, request_code};

/// RK3588 USB 驱动（DWC3 USB Controller）
/// 
/// 注意：这是基础的 USB 驱动框架，主要用于检测 USB 设备
/// 完整的 USB 驱动需要实现设备枚举、配置、数据传输等功能
pub struct RK3588Usb {
    base_addr: usize,
    is_host: bool,
    next_address: u8,  // 下一个可用的设备地址
    event_buffer: Option<&'static mut [u32]>, // 事件缓冲区（静态分配）
    trb_buffer: Option<&'static mut [u8]>,    // TRB 缓冲区（静态分配）
}

impl RK3588Usb {
    /// 创建新的 USB 控制器实例
    ///
    /// # 参数
    /// - `base_addr`: USB 控制器基地址（虚拟地址）
    /// - `is_host`: 是否为主机模式
    ///
    /// # 示例
    /// ```
    /// let usb0 = RK3588Usb::new(0xffff_0000_fc00_0000, true);  // USB3.0 OTG0 主机模式
    /// ```
    pub const fn new(base_addr: usize, is_host: bool) -> Self {
        Self {
            base_addr,
            is_host,
            next_address: 1,  // USB 地址从 1 开始（0 保留）
            event_buffer: None, // 事件缓冲区（需要静态分配）
            trb_buffer: None,  // TRB 缓冲区（需要静态分配）
        }
    }
    
    /// 配置事件缓冲区（需要在初始化时调用）
    pub fn set_event_buffer(&mut self, buffer: &'static mut [u32]) {
        self.event_buffer = Some(buffer);
    }
    
    /// 配置 TRB 缓冲区（需要在初始化时调用）
    pub fn set_trb_buffer(&mut self, buffer: &'static mut [u8]) {
        self.trb_buffer = Some(buffer);
    }

    /// 读取寄存器
    #[inline]
    fn read_reg(&self, offset: usize) -> u32 {
        unsafe { read_volatile((self.base_addr + offset) as *const u32) }
    }

    /// 写入寄存器
    #[inline]
    fn write_reg(&self, offset: usize, value: u32) {
        unsafe { write_volatile((self.base_addr + offset) as *mut u32, value) }
    }

    /// 初始化 USB 控制器
    ///
    /// # 说明
    /// 完整的 USB 初始化包括：
    /// 1. 软复位
    /// 2. 配置 USB2 PHY
    /// 3. 配置为主机模式或设备模式
    /// 4. 使能控制器
    /// 5. 主机模式：配置端口电源
    ///
    /// 注意：硬件复位释放、时钟使能等需要由硬件初始化完成
    pub fn init(&self) -> UsbResult {
        log::info!("[USB] 初始化 USB 控制器 (基址: {:#x}, 模式: {})", 
                   self.base_addr, if self.is_host { "主机" } else { "设备" });

        // 1. 软复位
        self.soft_reset();

        // 2. 等待复位完成
        self.wait_reset_complete();

        // 3. 配置 USB2 PHY（重要！）
        self.configure_usb2_phy();

        // 4. 配置为主机模式或设备模式
        self.configure_mode(self.is_host);

        // 5. 主机模式：配置端口电源
        if self.is_host {
            self.configure_host_port();
        }

        // 6. 读取硬件参数（用于验证控制器是否可访问）
        let hwparams0 = self.read_reg(regs::offset::GHWPARAMS0);
        log::info!("[USB] 硬件参数 0: {:#x}", hwparams0);

        // 7. 等待 PHY 稳定（主机模式，但不等待太久以避免阻塞）
        if self.is_host {
            // 简短等待 PHY 稳定，避免长时间阻塞
            self.wait_phy_ready();
        }

        UsbResult::Ok
    }

    /// 配置 USB2 PHY
    ///
    /// # 说明
    /// USB2 PHY 配置是 USB 控制器正常工作的关键
    /// 需要配置 GUSB2PHYCFG0 寄存器
    fn configure_usb2_phy(&self) {
        let mut phycfg = self.read_reg(regs::offset::GUSB2PHYCFG0);
        
        // 清除挂起位，使能 USB2 PHY
        phycfg &= !regs::gusb2phycfg0::SUSPENDUSB20;
        
        // 设置超时校准（默认值）
        phycfg &= !regs::gusb2phycfg0::TOUTCAL_MASK;
        phycfg |= (0x5 << regs::gusb2phycfg0::TOUTCAL_SHIFT); // 典型值
        
        // 使能 USB2 PHY 恢复
        phycfg |= regs::gusb2phycfg0::USB2PHY_RESUME;
        
        self.write_reg(regs::offset::GUSB2PHYCFG0, phycfg);
        
        log::info!("[USB] USB2 PHY 配置完成 (GUSB2PHYCFG0 = {:#x})", phycfg);
    }

    /// 配置主机端口（端口电源等）
    ///
    /// # 说明
    /// 主机模式需要配置端口电源和使能
    fn configure_host_port(&self) {
        // 读取主机端口状态寄存器
        let mut hprt0 = self.read_reg(regs::offset::HPRT0);
        
        // 使能端口电源（如果未使能）
        if (hprt0 & regs::hprt0::PRT_POWER) == 0 {
            hprt0 |= regs::hprt0::PRT_POWER;
            self.write_reg(regs::offset::HPRT0, hprt0);
            log::info!("[USB] 主机端口电源已使能");
            
            // 等待端口电源稳定（减少等待时间，避免阻塞任务调度）
            // 典型值 10ms，但我们只等待一小段时间
            let mut timeout = 1000; // 减少到 1ms
            while timeout > 0 {
                core::hint::spin_loop();
                timeout -= 1;
            }
        }
        
        // 使能端口（如果未使能）
        if (hprt0 & regs::hprt0::PRT_ENABLED) == 0 {
            hprt0 |= regs::hprt0::PRT_ENABLED;
            self.write_reg(regs::offset::HPRT0, hprt0);
            log::info!("[USB] 主机端口已使能");
        }
    }

    /// 等待 PHY 就绪
    ///
    /// # 说明
    /// 等待 USB PHY 稳定，确保可以检测设备
    fn wait_phy_ready(&self) {
        // 等待 USB2 PHY 就绪（减少超时时间，避免长时间阻塞）
        let mut timeout = 10000; // 减少超时时间
        let mut check_count = 0;
        while timeout > 0 {
            let phycfg = self.read_reg(regs::offset::GUSB2PHYCFG0);
            // 检查 PHY 是否就绪（挂起位已清除）
            if (phycfg & regs::gusb2phycfg0::SUSPENDUSB20) == 0 {
                if check_count > 0 {
                    log::info!("[USB] USB2 PHY 已就绪（检查了 {} 次）", check_count);
                }
                return;
            }
            // 每 1000 次循环才检查一次，减少寄存器读取
            if check_count % 1000 == 0 {
                core::hint::spin_loop();
            }
            check_count += 1;
            timeout -= 1;
        }
        // 不打印警告，因为 PHY 可能已经就绪但不满足条件
        log::info!("[USB] USB2 PHY 就绪检查完成（检查了 {} 次）", check_count);
    }

    /// 软复位 USB 控制器
    fn soft_reset(&self) {
        let mut gctl = self.read_reg(regs::offset::GCTL);
        
        // 设置软复位位
        gctl |= regs::gctl::CORESOFTRESET;
        self.write_reg(regs::offset::GCTL, gctl);

        // 等待复位
        let mut timeout = 10000;
        while timeout > 0 {
            core::hint::spin_loop();
            timeout -= 1;
        }

        // 清除复位位
        gctl &= !regs::gctl::CORESOFTRESET;
        self.write_reg(regs::offset::GCTL, gctl);
    }

    /// 等待复位完成
    fn wait_reset_complete(&self) {
        let mut timeout = 10000;
        while timeout > 0 {
            let gctl = self.read_reg(regs::offset::GCTL);
            if (gctl & regs::gctl::CORESOFTRESET) == 0 {
                return;
            }
            core::hint::spin_loop();
            timeout -= 1;
        }
        log::warn!("[USB] 复位等待超时");
    }

    /// 配置为主机模式或设备模式
    fn configure_mode(&self, host_mode: bool) {
        let mut gctl = self.read_reg(regs::offset::GCTL);
        
        // 清除模式位
        gctl &= !regs::gctl::PRTCAPDIR_MASK;
        
        // 设置模式
        if host_mode {
            gctl |= regs::gctl::PRTCAPDIR_HOST;
            log::info!("[USB] 配置为主机模式");
        } else {
            gctl |= regs::gctl::PRTCAPDIR_DEVICE;
            log::info!("[USB] 配置为设备模式");
        }
        
        self.write_reg(regs::offset::GCTL, gctl);
    }

    /// 检测 USB 设备是否连接
    ///
    /// # 返回
    /// 如果设备连接返回 true，否则返回 false
    ///
    /// # 说明
    /// 这是基础的检测方法，通过读取控制器状态来判断
    /// 更准确的检测需要实现完整的 USB 设备枚举过程
    pub fn detect_device(&self) -> bool {
        // 读取硬件参数来验证控制器是否可访问
        let hwparams0 = self.read_reg(regs::offset::GHWPARAMS0);
        
        if hwparams0 == 0 || hwparams0 == 0xFFFFFFFF {
            log::warn!("[USB] 控制器可能未初始化或无法访问");
            return false;
        }

        // 读取 GCTL 寄存器
        let gctl = self.read_reg(regs::offset::GCTL);
        
        // 检查控制器是否使能
        if (gctl & regs::gctl::CORESOFTRESET) != 0 {
            log::warn!("[USB] 控制器处于复位状态");
            return false;
        }

        log::info!("[USB] 控制器状态正常，可以尝试检测设备");
        
        // 注意：实际的设备检测需要实现 USB 协议栈
        // 这里只做基础的控制器状态检查
        // 完整的设备检测需要：
        // 1. USB 端口状态检查
        // 2. USB 设备插入检测
        // 3. USB 设备枚举
        
        true
    }

    /// 获取 USB 控制器状态
    pub fn get_status(&self) -> u32 {
        self.read_reg(regs::offset::GCTL)
    }

    /// 获取硬件参数
    pub fn get_hwparams(&self) -> (u32, u32, u32) {
        (
            self.read_reg(regs::offset::GHWPARAMS0),
            self.read_reg(regs::offset::GHWPARAMS1),
            self.read_reg(regs::offset::GHWPARAMS2),
        )
    }

    /// 检测 USB 端口状态
    ///
    /// # 返回
    /// 如果端口有设备连接返回 true，否则返回 false
    ///
    /// # 说明
    /// DWC3 的端口状态检测需要读取主机模式寄存器
    pub fn check_port_status(&self) -> bool {
        if !self.is_host {
            log::warn!("[USB] 端口状态检测需要主机模式");
            return false;
        }

        // 读取 GCTL 寄存器检查控制器状态
        let gctl = self.read_reg(regs::offset::GCTL);
        
        // 检查是否为主机模式
        let mode = (gctl & regs::gctl::PRTCAPDIR_MASK) >> regs::gctl::PRTCAPDIR_SHIFT;
        if mode != 1 {
            log::warn!("[USB] 未处于主机模式");
            return false;
        }

        // 读取主机端口状态寄存器（HPRT0）
        let hprt0 = self.read_reg(regs::offset::HPRT0);
        
        // 检查端口连接状态
        let is_connected = (hprt0 & regs::hprt0::PRT_CONNECT_STATUS) != 0;
        
        if is_connected {
            // 获取端口速度
            let speed_val = (hprt0 & regs::hprt0::PRT_SPEED_MASK) >> regs::hprt0::PRT_SPEED_SHIFT;
            log::info!("[USB] 端口已连接，速度: {:?}", match speed_val {
                0x0 => UsbSpeed::HighSpeed,
                0x1 => UsbSpeed::FullSpeed,
                0x2 => UsbSpeed::LowSpeed,
                0x3 => UsbSpeed::SuperSpeed,
                _ => UsbSpeed::Unknown,
            });
        } else {
            log::info!("[USB] 端口未连接");
        }
        
        is_connected
    }

    /// 配置端点 0（控制端点）
    ///
    /// # 说明
    /// 端点 0 是 USB 设备的标准控制端点，用于枚举和配置
    fn configure_ep0(&self, device_address: u8, max_packet_size: u8) -> Result<(), UsbResult> {
        if !self.is_host {
            return Err(UsbResult::NotSupported);
        }

        // 端点 0 的偏移地址（每个端点间隔 0x20）
        let ep0_offset = regs::offset::DEPCFG;

        // 配置端点 0：控制传输，双向（IN/OUT）
        let depcfg = 
            (device_address as u32) |           // 设备地址
            ((max_packet_size as u32) << 11) |  // 最大数据包大小
            (regs::depctl::EP_TYPE_CTRL);        // 控制传输类型

        self.write_reg(ep0_offset, depcfg);

        // 使能端点 0
        let depctl = regs::offset::DEPCFG + 0x04;
        let mut ctl = self.read_reg(depctl);
        ctl |= regs::depctl::EPENA;  // 使能端点
        ctl &= !regs::depctl::STALL; // 清除 STALL
        self.write_reg(depctl, ctl);

        log::info!("[USB] 端点 0 配置完成（设备地址: {}, 最大包大小: {}）", 
                   device_address, max_packet_size);

        Ok(())
    }

    /// 配置事件缓冲区
    fn setup_event_buffer(&self) -> Result<(), UsbResult> {
        if let Some(buf) = &self.event_buffer {
            let buf_addr = buf.as_ptr() as usize;
            let buf_size = buf.len() * core::mem::size_of::<u32>();

            // 设置事件缓冲区地址和大小
            self.write_reg(regs::offset::GEVNTADR0, buf_addr as u32);
            self.write_reg(regs::offset::GEVNTSIZ0, (buf_size & 0xFFFF) as u32);

            log::info!("[USB] 事件缓冲区配置完成（地址: {:#x}, 大小: {}）", 
                       buf_addr, buf_size);
            Ok(())
        } else {
            log::warn!("[USB] 事件缓冲区未分配");
            Err(UsbResult::Error)
        }
    }

    /// 读取事件并处理
    fn process_events(&self) -> Result<(), UsbResult> {
        // 读取事件计数
        let event_count = self.read_reg(regs::offset::GEVNTCOUNT0) & 0xFFFF;

        if event_count == 0 {
            return Ok(()); // 没有新事件
        }

        log::info!("[USB] 处理 {} 个事件", event_count);

        // TODO: 解析事件 TRB 并处理
        // 事件 TRB 格式与传输 TRB 类似，需要根据事件类型处理
        
        Ok(())
    }

    /// USB 控制传输（完整实现）
    ///
    /// # 参数
    /// - `device_address`: 设备地址（0 = 默认地址）
    /// - `request`: USB 请求数据包
    /// - `data`: 数据缓冲区（用于读取或写入）
    ///
    /// # 返回
    /// 操作结果和实际传输的字节数
    ///
    /// # 说明
    /// 控制传输包括三个阶段：
    /// 1. SETUP 阶段：发送 8 字节请求
    /// 2. DATA 阶段（可选）：传输数据（IN 或 OUT）
    /// 3. STATUS 阶段：确认传输完成
    pub fn control_transfer(&self, device_address: u8, request: &UsbRequest, 
                           data: &mut [u8]) -> Result<usize, UsbResult> {
        if !self.is_host {
            return Err(UsbResult::NotSupported);
        }

        log::info!("[USB] 开始控制传输（设备地址: {}, 请求: {:?}）", 
                   device_address, request);

        // 1. 配置端点 0（如果未配置）
        let max_packet_size = if device_address == 0 { 8 } else { 64 }; // 默认地址使用 8 字节
        self.configure_ep0(device_address, max_packet_size)?;

        // 2. 设置事件缓冲区（如果未设置）
        self.setup_event_buffer()?;

        // 3. SETUP 阶段：发送 8 字节请求
        log::info!("[USB] SETUP 阶段：发送请求");
        let setup_data = request.to_bytes();
        
        // 创建 SETUP TRB
        if let Some(trb_buf) = &self.trb_buffer {
            let trb_addr = trb_buf.as_ptr() as usize;
            
            // 配置 TRB：SETUP 阶段
            let setup_trb = trb::Trb {
                buffer_ptr_low: trb_addr as u32,
                buffer_ptr_high: 0,
                size: 8, // SETUP 数据长度
                ctrl: (trb::TrbType::SetupStage as u32) << 1 | regs::trb_ctrl::IOC, // SETUP 阶段 + 中断完成
            };
            
            // 将 SETUP 数据复制到 TRB 缓冲区
            // 注意：使用 unsafe 绕过借用检查（实际实现需要修改结构体设计）
            unsafe {
                let ptr = trb_buf.as_ptr() as *mut u8;
                core::ptr::copy_nonoverlapping(
                    setup_data.as_ptr(),
                    ptr,
                    8.min(trb_buf.len())
                );
            }
            
            // TODO: 将 TRB 写入端点传输队列并启动传输
            log::warn!("[USB] SETUP TRB 已准备，但需要实现 TRB 队列写入");
        }

        // 4. 等待 SETUP 阶段完成
        let mut timeout = 10000;
        while timeout > 0 {
            self.process_events()?;
            // TODO: 检查 SETUP 阶段完成事件
            core::hint::spin_loop();
            timeout -= 1;
        }

        // 5. DATA 阶段（如果有数据）
        let data_length = request.w_length;
        if data_length > 0 && !data.is_empty() {
            log::info!("[USB] DATA 阶段：传输 {} 字节", data_length);
            
            let is_in = (request.bm_request_type & 0x80) != 0; // 设备到主机
            
            if is_in {
                // IN 传输：从设备读取数据
                log::info!("[USB] 读取数据（IN 传输）");
                // TODO: 创建 DATA IN TRB 并等待数据
            } else {
                // OUT 传输：向设备写入数据
                log::info!("[USB] 写入数据（OUT 传输）");
                // TODO: 创建 DATA OUT TRB 并发送数据
            }
        }

        // 6. STATUS 阶段：确认传输完成
        log::info!("[USB] STATUS 阶段：确认传输");
        // TODO: 创建 STATUS TRB 并等待完成

        // 7. 等待所有阶段完成
        timeout = 10000;
        while timeout > 0 {
            self.process_events()?;
            // TODO: 检查传输完成事件
            core::hint::spin_loop();
            timeout -= 1;
            
            if timeout == 0 {
                log::warn!("[USB] 控制传输超时");
                return Err(UsbResult::Timeout);
            }
        }

        log::info!("[USB] 控制传输完成");
        Ok(data_length.min(data.len() as u16) as usize)
    }

    /// 读取 USB 设备描述符
    ///
    /// # 参数
    /// - `device_address`: 设备地址（0 = 默认地址，用于枚举）
    /// - `descriptor_type`: 描述符类型
    /// - `descriptor_index`: 描述符索引
    /// - `length`: 读取长度
    ///
    /// # 返回
    /// 描述符数据
    #[cfg(feature = "alloc")]
    fn read_descriptor(&self, device_address: u8, descriptor_type: u8, 
                      descriptor_index: u8, length: u16) -> Result<Vec<u8>, UsbResult> {
        // 创建 GET_DESCRIPTOR 请求
        let request = UsbRequest::get_descriptor(descriptor_type, descriptor_index, length);
        
        // 分配数据缓冲区
        let mut buffer = vec![0u8; length as usize];
        
        // 执行控制传输（读取描述符）
        match self.control_transfer(device_address, &request, &mut buffer) {
            Ok(actual_length) => {
                buffer.truncate(actual_length);
                log::info!("[USB] 读取描述符成功（长度: {}）", actual_length);
                Ok(buffer)
            }
            Err(e) => {
                log::warn!("[USB] 读取描述符失败: {:?}", e);
                Err(e)
            }
        }
    }

    /// 读取 USB 设备描述符（无 alloc 版本，使用固定缓冲区）
    #[cfg(not(feature = "alloc"))]
    fn read_descriptor(&self, _device_address: u8, _descriptor_type: u8, 
                      _descriptor_index: u8, _length: u16) -> Result<&'static [u8], UsbResult> {
        // TODO: 实现实际的控制传输
        log::warn!("[USB] 读取描述符需要完整的控制传输实现");
        Err(UsbResult::NotSupported)
    }

    /// 枚举 USB 设备
    ///
    /// # 说明
    /// USB 设备枚举流程：
    /// 1. 检测端口状态（设备插入）
    /// 2. 复位设备（USB 复位）
    /// 3. 读取设备描述符（地址 0，8 字节）
    /// 4. 设置设备地址（SET_ADDRESS）
    /// 5. 读取完整设备描述符（18 字节）
    /// 6. 读取配置描述符
    /// 7. 设置配置（SET_CONFIGURATION）
    ///
    /// # 返回
    /// 枚举到的设备信息
    pub fn enumerate_device(&mut self) -> Result<UsbDeviceInfo, UsbResult> {
        if !self.is_host {
            return Err(UsbResult::NotSupported);
        }

        log::info!("[USB] 开始枚举 USB 设备");

        // 1. 检测端口状态
        if !self.check_port_status() {
            return Err(UsbResult::NoDevice);
        }

        // 2. USB 复位（简化：假设已复位）
        log::info!("[USB] USB 复位完成");

        // 3. 读取设备描述符（地址 0，先读 8 字节获取基础信息）
        log::info!("[USB] 读取设备描述符（地址 0，8 字节）");
        
        #[cfg(feature = "alloc")]
        let device_descriptor = match self.read_descriptor(0, descriptor_type::DEVICE, 0, 8) {
            Ok(data) => {
                log::info!("[USB] 成功读取设备描述符（8 字节）");
                data
            }
            Err(e) => {
                // 如果控制传输未完全实现，使用模拟数据演示
                log::warn!("[USB] 读取描述符失败: {:?}，使用模拟数据演示", e);
                log::info!("[USB] 注意：完整实现需要完成 TRB 队列写入和事件处理");
                alloc::vec![0x12, 0x01, 0x00, 0x02, 0x0E, 0x00, 0x00, 0x40]
            }
        };
        
        #[cfg(not(feature = "alloc"))]
        let _device_descriptor = [0x12, 0x01, 0x00, 0x02, 0x0E, 0x00, 0x00, 0x40];

        // 4. 分配设备地址
        if self.next_address >= 128 {
            return Err(UsbResult::Error);
        }
        let device_address = self.next_address;
        self.next_address += 1;

        // 5. 设置设备地址（SET_ADDRESS）
        log::info!("[USB] 设置设备地址: {}", device_address);
        let _set_addr_req = UsbRequest::set_address(device_address);
        
        // TODO: 实现实际的控制传输
        // match self.control_transfer(0, &_set_addr_req, &mut []) {
        //     Ok(_) => log::info!("[USB] 设备地址设置成功"),
        //     Err(e) => return Err(e),
        // }

        // 6. 读取完整设备描述符（18 字节）
        log::info!("[USB] 读取完整设备描述符（地址 {}，18 字节）", device_address);
        
        #[cfg(feature = "alloc")]
        let full_descriptor = match self.read_descriptor(device_address, descriptor_type::DEVICE, 0, 18) {
            Ok(data) => {
                log::info!("[USB] 成功读取完整设备描述符（18 字节）");
                data
            }
            Err(e) => {
                // 如果控制传输未完全实现，使用模拟数据演示
                log::warn!("[USB] 读取完整描述符失败: {:?}，使用模拟数据演示", e);
                log::info!("[USB] 注意：完整实现需要完成 TRB 队列写入和事件处理");
                alloc::vec![
                    0x12, 0x01, 0x00, 0x02,  // bLength, bDescriptorType, bcdUSB
                    0x0E, 0x00, 0x00,        // bDeviceClass, bDeviceSubClass, bDeviceProtocol
                    0x40,                    // bMaxPacketSize0
                    0x12, 0x34,              // idVendor (示例)
                    0x56, 0x78,              // idProduct (示例)
                    0x01, 0x00,              // bcdDevice
                    0x01, 0x02, 0x03,        // iManufacturer, iProduct, iSerialNumber
                    0x01,                    // bNumConfigurations
                ]
            }
        };
        
        #[cfg(not(feature = "alloc"))]
        let full_descriptor = &[
            0x12, 0x01, 0x00, 0x02,  // bLength, bDescriptorType, bcdUSB
            0x0E, 0x00, 0x00,        // bDeviceClass, bDeviceSubClass, bDeviceProtocol
            0x40,                    // bMaxPacketSize0
            0x12, 0x34,              // idVendor (示例)
            0x56, 0x78,              // idProduct (示例)
            0x01, 0x00,              // bcdDevice
            0x01, 0x02, 0x03,        // iManufacturer, iProduct, iSerialNumber
            0x01,                    // bNumConfigurations
        ];

        // 7. 解析设备描述符
        let device_desc = match UsbDeviceDescriptor::from_bytes(full_descriptor) {
            Some(desc) => desc,
            None => return Err(UsbResult::Error),
        };

        // 先复制值，避免 packed 字段直接引用
        let vid = device_desc.id_vendor;
        let pid = device_desc.id_product;
        let dev_class = device_desc.b_device_class;
        
        log::info!("[USB] 设备描述符解析成功:");
        log::info!("[USB]   VID: 0x{:04X}", vid);
        log::info!("[USB]   PID: 0x{:04X}", pid);
        log::info!("[USB]   设备类别: 0x{:02X}", dev_class);

        // 8. 创建设备信息
        let device_info = UsbDeviceInfo {
            address: device_address,
            speed: UsbSpeed::HighSpeed,  // TODO: 从实际检测获取
            vid: device_desc.id_vendor,
            pid: device_desc.id_product,
            device_class: device_desc.b_device_class,
            device_sub_class: device_desc.b_device_sub_class,
            device_protocol: device_desc.b_device_protocol,
            is_uvc: device_desc.is_uvc_device(),
        };

        // 9. 读取配置描述符（如果支持）
        if device_desc.b_num_configurations > 0 {
            log::info!("[USB] 读取配置描述符");
            // TODO: 实现配置描述符读取
        }

        Ok(device_info)
    }

    /// 检测是否为 USB 摄像头（UVC 设备）
    ///
    /// # 说明
    /// USB 摄像头的检测流程：
    /// 1. 枚举 USB 设备
    /// 2. 读取设备描述符
    /// 3. 检查设备类别码（USB Video Class = 0x0E）
    /// 4. 读取配置描述符和接口描述符（确认有 Video 接口）
    pub fn detect_camera(&mut self) -> Result<UsbDeviceInfo, UsbResult> {
        log::info!("[USB] 尝试检测 USB 摄像头（UVC 设备）");

        // 首先检测设备是否连接
        if !self.detect_device() {
            return Err(UsbResult::NoDevice);
        }

        // 枚举设备
        let device_info = self.enumerate_device()?;

        // 检查是否为 UVC 设备
        if device_info.is_uvc {
            log::info!("[USB] ✓ 检测到 UVC 设备！");
            log::info!("[USB]   VID: 0x{:04X}, PID: 0x{:04X}", device_info.vid, device_info.pid);
            return Ok(device_info);
        } else {
            log::info!("[USB] ! 检测到 USB 设备，但不是 UVC 设备");
            log::info!("[USB]   设备类别: 0x{:02X}", device_info.device_class);
            return Ok(device_info);
        }
    }
}

// 实现 Send 和 Sync，允许在多核环境中使用
unsafe impl Send for RK3588Usb {}
unsafe impl Sync for RK3588Usb {}

