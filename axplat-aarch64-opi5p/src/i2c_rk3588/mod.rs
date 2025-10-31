#![doc = "I2C driver for Rockchip RK3588 SoC (DesignWare I2C Controller)"]

use core::ptr::{read_volatile, write_volatile};

pub mod regs;
pub use regs::{SpeedMode, I2cResult};

/// RK3588 I2C 驱动（DesignWare I2C Controller）
pub struct RK3588I2c {
    base_addr: usize,
}

impl RK3588I2c {
    /// 创建新的 I2C 控制器实例
    ///
    /// # 参数
    /// - `base_addr`: I2C 控制器基地址（虚拟地址）
    ///
    /// # 示例
    /// ```
    /// let i2c0 = RK3588I2c::new(0xffff_0000_fd88_0000);
    /// ```
    pub const fn new(base_addr: usize) -> Self {
        Self { base_addr }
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

    /// 初始化 I2C 控制器
    ///
    /// # 参数
    /// - `speed`: I2C 速度模式
    /// - `target_addr`: 目标设备地址（7 位地址，不包含 R/W 位）
    ///
    /// # 说明
    /// 初始化包括：
    /// 1. 禁用 I2C 控制器
    /// 2. 配置速度模式
    /// 3. 设置目标地址
    /// 4. 配置时钟计数
    /// 5. 使能 I2C 控制器
    pub fn init(&self, speed: SpeedMode, target_addr: u8) {
        // 禁用 I2C 控制器
        self.disable();

        // 等待禁用完成
        self.wait_disable();

        // 清除所有中断
        self.clear_all_interrupts();

        // 配置速度模式
        self.set_speed(speed);

        // 设置目标地址（7 位地址，不包含 R/W 位）
        self.set_target_address(target_addr);

        // 使能 I2C 控制器
        self.enable();
    }

    /// 禁用 I2C 控制器
    fn disable(&self) {
        self.write_reg(regs::offset::IC_ENABLE, 0);
    }

    /// 使能 I2C 控制器
    fn enable(&self) {
        self.write_reg(regs::offset::IC_ENABLE, regs::ic_enable::ENABLE);
    }

    /// 等待 I2C 控制器禁用完成
    fn wait_disable(&self) {
        // 等待使能状态为 0
        let mut timeout = 10000;
        while timeout > 0 {
            let status = self.read_reg(regs::offset::IC_ENABLE_STATUS);
            if (status & 0x1) == 0 {
                return;
            }
            core::hint::spin_loop();
            timeout -= 1;
        }
        log::warn!("I2C wait disable timeout");
    }

    /// 配置速度模式
    fn set_speed(&self, speed: SpeedMode) {
        // 读取当前配置
        let mut con = self.read_reg(regs::offset::IC_CON);
        
        // 清除速度位
        con &= !regs::ic_con::SPEED_MASK;
        
        // 设置速度位
        match speed {
            SpeedMode::Standard => {
                con |= regs::ic_con::SPEED_STD;
                // 设置标准速度时钟计数（100kHz，假设 PCLK = 200MHz）
                self.write_reg(regs::offset::IC_SS_SCL_HCNT, 1000);  // 高电平计数
                self.write_reg(regs::offset::IC_SS_SCL_LCNT, 1000);  // 低电平计数
            }
            SpeedMode::Fast => {
                con |= regs::ic_con::SPEED_FAST;
                // 设置快速速度时钟计数（400kHz，假设 PCLK = 200MHz）
                self.write_reg(regs::offset::IC_FS_SCL_HCNT, 250);    // 高电平计数
                self.write_reg(regs::offset::IC_FS_SCL_LCNT, 250);    // 低电平计数
            }
            SpeedMode::High => {
                con |= regs::ic_con::SPEED_HIGH;
                // 设置高速时钟计数（3.4MHz，假设 PCLK = 200MHz）
                self.write_reg(regs::offset::IC_HS_SCL_HCNT, 30);     // 高电平计数
                self.write_reg(regs::offset::IC_HS_SCL_LCNT, 30);    // 低电平计数
            }
        }

        // 配置为主模式、启用重新启动、禁用从模式
        con |= regs::ic_con::MASTER_MODE;
        con |= regs::ic_con::IC_RESTART_EN;
        con |= regs::ic_con::IC_SLAVE_DISABLE;

        // 写入配置
        self.write_reg(regs::offset::IC_CON, con);
    }

    /// 设置目标地址
    fn set_target_address(&self, addr: u8) {
        // 7 位地址直接写入（不包含 R/W 位）
        self.write_reg(regs::offset::IC_TAR, addr as u32);
    }

    /// 清除所有中断
    fn clear_all_interrupts(&self) {
        self.write_reg(regs::offset::IC_CLR_INTR, 0x1);
        self.write_reg(regs::offset::IC_CLR_RX_UNDER, 0x1);
        self.write_reg(regs::offset::IC_CLR_RX_OVER, 0x1);
        self.write_reg(regs::offset::IC_CLR_TX_OVER, 0x1);
        self.write_reg(regs::offset::IC_CLR_RD_REQ, 0x1);
        self.write_reg(regs::offset::IC_CLR_TX_ABRT, 0x1);
        self.write_reg(regs::offset::IC_CLR_RX_DONE, 0x1);
        self.write_reg(regs::offset::IC_CLR_ACTIVITY, 0x1);
        self.write_reg(regs::offset::IC_CLR_STOP_DET, 0x1);
        self.write_reg(regs::offset::IC_CLR_START_DET, 0x1);
        self.write_reg(regs::offset::IC_CLR_GEN_CALL, 0x1);
    }

    /// 检查并处理错误
    fn check_error(&self) -> I2cResult {
        let raw_intr = self.read_reg(regs::offset::IC_RAW_INTR_STAT);
        
        if (raw_intr & regs::ic_intr_stat::R_TX_ABRT) != 0 {
            let abort_source = self.read_reg(regs::offset::IC_TX_ABRT_SOURCE);
            
            // 清除中止中断
            self.write_reg(regs::offset::IC_CLR_TX_ABRT, 0x1);
            
            // 检查中止原因
            if (abort_source & 0x1) != 0 {
                return I2cResult::Nack;  // NACK
            }
            if (abort_source & 0x4) != 0 {
                return I2cResult::ArbitrationLost;  // 仲裁丢失
            }
            
            return I2cResult::BusError;
        }
        
        I2cResult::Ok
    }

    /// 写入单个字节
    ///
    /// # 参数
    /// - `data`: 要写入的数据
    /// - `stop`: 是否发送停止条件
    ///
    /// # 返回
    /// 操作结果
    pub fn write_byte(&self, data: u8, stop: bool) -> I2cResult {
        // 等待发送 FIFO 有空间
        let mut timeout = 10000;
        while timeout > 0 {
            let status = self.read_reg(regs::offset::IC_STATUS);
            if (status & regs::ic_status::TFNF) != 0 {
                break;
            }
            core::hint::spin_loop();
            timeout -= 1;
        }
        
        if timeout == 0 {
            return I2cResult::Timeout;
        }

        // 检查错误
        let err = self.check_error();
        if err != I2cResult::Ok {
            return err;
        }

        // 写入数据（低 8 位是数据，bit 9 是 STOP）
        let mut cmd = data as u32;
        if stop {
            cmd |= regs::ic_data_cmd::CMD_STOP;
        }
        
        self.write_reg(regs::offset::IC_DATA_CMD, cmd);

        // 等待传输完成（如果发送停止条件）
        if stop {
            timeout = 10000;
            while timeout > 0 {
                let intr = self.read_reg(regs::offset::IC_RAW_INTR_STAT);
                if (intr & (regs::ic_intr_stat::R_STOP_DET | regs::ic_intr_stat::R_TX_EMPTY)) != 0 {
                    break;
                }
                core::hint::spin_loop();
                timeout -= 1;
            }
            
            if timeout == 0 {
                return I2cResult::Timeout;
            }

            // 清除停止检测中断
            self.write_reg(regs::offset::IC_CLR_STOP_DET, 0x1);
        }

        self.check_error()
    }

    /// 读取单个字节
    ///
    /// # 参数
    /// - `stop`: 是否发送停止条件
    ///
    /// # 返回
    /// 读取的数据或错误
    pub fn read_byte(&self, stop: bool) -> Result<u8, I2cResult> {
        // 发送读命令
        let mut cmd = regs::ic_data_cmd::CMD_READ;
        if stop {
            cmd |= regs::ic_data_cmd::CMD_STOP;
        }
        
        self.write_reg(regs::offset::IC_DATA_CMD, cmd);

        // 等待接收 FIFO 有数据
        let mut timeout = 10000;
        while timeout > 0 {
            let status = self.read_reg(regs::offset::IC_STATUS);
            if (status & regs::ic_status::RFNE) != 0 {
                break;
            }
            core::hint::spin_loop();
            timeout -= 1;
        }
        
        if timeout == 0 {
            return Err(I2cResult::Timeout);
        }

        // 检查错误
        let err = self.check_error();
        if err != I2cResult::Ok {
            return Err(err);
        }

        // 读取数据（低 8 位）
        let data = self.read_reg(regs::offset::IC_DATA_CMD);
        
        if stop {
            // 等待停止条件
            timeout = 10000;
            while timeout > 0 {
                let intr = self.read_reg(regs::offset::IC_RAW_INTR_STAT);
                if (intr & regs::ic_intr_stat::R_STOP_DET) != 0 {
                    break;
                }
                core::hint::spin_loop();
                timeout -= 1;
            }
            
            if timeout == 0 {
                return Err(I2cResult::Timeout);
            }

            // 清除停止检测中断
            self.write_reg(regs::offset::IC_CLR_STOP_DET, 0x1);
        }

        Ok(data as u8)
    }

    /// 写入多个字节
    ///
    /// # 参数
    /// - `data`: 要写入的数据缓冲区
    ///
    /// # 返回
    /// 操作结果
    pub fn write(&self, data: &[u8]) -> I2cResult {
        if data.is_empty() {
            return I2cResult::Ok;
        }

        // 写入所有字节（最后一个字节发送停止条件）
        for (i, &byte) in data.iter().enumerate() {
            let stop = i == data.len() - 1;
            let result = self.write_byte(byte, stop);
            if result != I2cResult::Ok {
                return result;
            }
        }

        I2cResult::Ok
    }

    /// 读取多个字节
    ///
    /// # 参数
    /// - `buf`: 接收数据的缓冲区
    ///
    /// # 返回
    /// 操作结果
    pub fn read(&self, buf: &mut [u8]) -> Result<(), I2cResult> {
        if buf.is_empty() {
            return Ok(());
        }

        let buf_len = buf.len();
        // 读取所有字节（最后一个字节发送停止条件）
        for (i, byte) in buf.iter_mut().enumerate() {
            let stop = i == buf_len - 1;
            match self.read_byte(stop) {
                Ok(data) => *byte = data,
                Err(e) => return Err(e),
            }
        }

        Ok(())
    }

    /// 写入后读取（I2C 标准操作：先写地址，再读数据）
    ///
    /// # 参数
    /// - `write_data`: 要写入的数据（通常是寄存器地址）
    /// - `read_buf`: 接收数据的缓冲区
    ///
    /// # 返回
    /// 操作结果
    pub fn write_read(&self, write_data: &[u8], read_buf: &mut [u8]) -> Result<(), I2cResult> {
        // 先写入数据（不发送停止条件）
        for &byte in write_data.iter() {
            let stop = false;
            let result = self.write_byte(byte, stop);
            if result != I2cResult::Ok {
                return Err(result);
            }
        }

        // 然后读取数据
        self.read(read_buf)
    }

    /// 检测 I2C 设备是否存在
    ///
    /// # 参数
    /// - `addr`: 设备地址（7 位地址）
    ///
    /// # 返回
    /// 如果设备存在返回 true，否则返回 false
    pub fn probe(&self, addr: u8) -> bool {
        // 设置目标地址
        self.set_target_address(addr);
        
        // 尝试写入 0 字节（只发送地址 + R/W 位）
        let result = self.write_byte(0, true);
        
        result == I2cResult::Ok
    }

    /// 获取 I2C 状态
    pub fn get_status(&self) -> u32 {
        self.read_reg(regs::offset::IC_STATUS)
    }

    /// 获取中断状态
    pub fn get_interrupt_status(&self) -> u32 {
        self.read_reg(regs::offset::IC_INTR_STAT)
    }
}

// 实现 Send 和 Sync，允许在多核环境中使用
unsafe impl Send for RK3588I2c {}
unsafe impl Sync for RK3588I2c {}

