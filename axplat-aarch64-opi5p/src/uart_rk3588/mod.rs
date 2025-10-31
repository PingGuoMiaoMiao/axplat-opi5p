#![doc = "UART driver for Rockchip RK3588 SoC (DesignWare APB UART / DW8250)"]

use core::ptr::{read_volatile, write_volatile};

pub mod regs;
pub use regs::{BaudRate, UartResult};

/// RK3588 UART 驱动（DesignWare APB UART / DW8250）
pub struct RK3588Uart {
    base_addr: usize,
}

impl RK3588Uart {
    /// 创建新的 UART 控制器实例
    ///
    /// # 参数
    /// - `base_addr`: UART 控制器基地址（虚拟地址）
    ///
    /// # 示例
    /// ```
    /// let uart0 = RK3588Uart::new(0xffff_0000_feb5_0000);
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

    /// 初始化 UART 控制器
    ///
    /// # 参数
    /// - `baud_rate`: 波特率
    ///
    /// # 说明
    /// 初始化包括：
    /// 1. 配置 FIFO
    /// 2. 配置线路参数（8N1：8 位数据，无奇偶校验，1 位停止位）
    /// 3. 配置波特率
    /// 4. 使能 UART
    ///
    /// # 注意
    /// 默认配置为 8N1（8 位数据，无奇偶校验，1 位停止位）
    pub fn init(&self, baud_rate: BaudRate) {
        // 1. 复位 FIFO
        self.reset_fifo();

        // 2. 配置线路参数（8N1）
        self.set_line_config(8, false, 1);

        // 3. 配置波特率
        self.set_baud_rate(baud_rate);

        // 4. 使能中断（可选，用于 FIFO 模式）
        self.enable_interrupts();

        log::info!("[UART] UART 初始化完成（波特率: {}）", baud_rate as u32);
    }

    /// 复位 FIFO
    fn reset_fifo(&self) {
        let fcr = regs::fcr::FIFO_EN | 
                  regs::fcr::RX_FIFO_RESET | 
                  regs::fcr::TX_FIFO_RESET |
                  regs::fcr::RX_TRIG_1_4; // 1/4 FIFO 触发级别
        self.write_reg(regs::offset::FCR, fcr);
    }

    /// 配置线路参数
    ///
    /// # 参数
    /// - `data_bits`: 数据位数（5-8）
    /// - `parity`: 是否使用奇偶校验
    /// - `stop_bits`: 停止位数（1 或 2）
    fn set_line_config(&self, data_bits: u8, parity: bool, stop_bits: u8) {
        let mut lcr = 0u32;

        // 数据位数
        match data_bits {
            5 => lcr |= regs::lcr::WLS_5,
            6 => lcr |= regs::lcr::WLS_6,
            7 => lcr |= regs::lcr::WLS_7,
            8 => lcr |= regs::lcr::WLS_8,
            _ => lcr |= regs::lcr::WLS_8, // 默认 8 位
        }

        // 停止位
        if stop_bits == 2 {
            lcr |= regs::lcr::STB;
        }

        // 奇偶校验
        if parity {
            lcr |= regs::lcr::PEN | regs::lcr::EPS; // 偶校验
        }

        self.write_reg(regs::offset::LCR, lcr);
    }

    /// 配置波特率
    ///
    /// # 参数
    /// - `baud_rate`: 波特率枚举值
    ///
    /// # 说明
    /// 波特率分频器 = 时钟频率 / (16 * 波特率)
    /// 注意：需要知道实际的 UART 时钟频率，RK3588 通常使用 24MHz 或 150MHz
    fn set_baud_rate(&self, baud_rate: BaudRate) {
        // RK3588 UART 时钟频率通常是 150MHz（需要从设备树确认）
        const UART_CLK_FREQ: u32 = 150_000_000; // 150 MHz
        const DIVISOR: u32 = 16; // 标准 UART 分频因子

        // 计算分频器值
        let divisor = UART_CLK_FREQ / (DIVISOR * baud_rate as u32);
        let dll = (divisor & 0xFF) as u32;  // 低 8 位
        let dlh = ((divisor >> 8) & 0xFF) as u32; // 高 8 位

        // 设置 DLAB 位以访问波特率分频器
        let mut lcr = self.read_reg(regs::offset::LCR);
        lcr |= regs::lcr::DLAB;
        self.write_reg(regs::offset::LCR, lcr);

        // 写入波特率分频器
        self.write_reg(regs::offset::DLL, dll);
        self.write_reg(regs::offset::DLH, dlh);

        // 清除 DLAB 位
        lcr &= !regs::lcr::DLAB;
        self.write_reg(regs::offset::LCR, lcr);

        log::info!("[UART] 波特率配置: {} (分频器: {})", baud_rate as u32, divisor);
    }

    /// 使能中断
    ///
    /// # 说明
    /// 使能接收数据可用和发送保持寄存器空中断
    fn enable_interrupts(&self) {
        let ier = regs::ier::RDA | regs::ier::THRE;
        self.write_reg(regs::offset::IER, ier);
    }

    /// 禁用中断
    #[allow(dead_code)]
    fn disable_interrupts(&self) {
        self.write_reg(regs::offset::IER, 0);
    }

    /// 发送单个字节
    ///
    /// # 参数
    /// - `byte`: 要发送的字节
    ///
    /// # 返回值
    /// - `Ok(())`: 发送成功
    /// - `Err(UartResult::Timeout)`: 超时
    pub fn send_byte(&self, byte: u8) -> Result<(), UartResult> {
        // 等待发送保持寄存器空
        let mut timeout = 10000;
        while timeout > 0 {
            let lsr = self.read_reg(regs::offset::LSR);
            if (lsr & regs::lsr::THRE) != 0 {
                // 发送保持寄存器空，可以写入
                self.write_reg(regs::offset::THR, byte as u32);
                return Ok(());
            }
            core::hint::spin_loop();
            timeout -= 1;
        }
        Err(UartResult::Timeout)
    }

    /// 发送多个字节
    ///
    /// # 参数
    /// - `data`: 要发送的数据
    ///
    /// # 返回值
    /// - `Ok(usize)`: 成功发送的字节数
    /// - `Err(UartResult)`: 错误信息
    pub fn send(&self, data: &[u8]) -> Result<usize, UartResult> {
        let mut sent = 0;
        for &byte in data {
            match self.send_byte(byte) {
                Ok(()) => sent += 1,
                Err(e) => return Err(e),
            }
        }
        Ok(sent)
    }

    /// 接收单个字节
    ///
    /// # 返回值
    /// - `Ok(Some(u8))`: 接收到数据
    /// - `Ok(None)`: 无数据可用
    /// - `Err(UartResult)`: 错误信息
    pub fn receive_byte(&self) -> Result<Option<u8>, UartResult> {
        let lsr = self.read_reg(regs::offset::LSR);

        // 检查错误
        if (lsr & regs::lsr::OE) != 0 {
            return Err(UartResult::Overflow);
        }
        if (lsr & regs::lsr::PE) != 0 {
            return Err(UartResult::ParityError);
        }
        if (lsr & regs::lsr::FE) != 0 {
            return Err(UartResult::FramingError);
        }
        if (lsr & regs::lsr::BI) != 0 {
            return Err(UartResult::BreakError);
        }

        // 检查数据就绪
        if (lsr & regs::lsr::DR) != 0 {
            let byte = self.read_reg(regs::offset::RBR) as u8;
            return Ok(Some(byte));
        }

        Ok(None)
    }

    /// 接收多个字节
    ///
    /// # 参数
    /// - `buf`: 接收缓冲区
    ///
    /// # 返回值
    /// - `Ok(usize)`: 实际接收的字节数
    /// - `Err(UartResult)`: 错误信息
    pub fn receive(&self, buf: &mut [u8]) -> Result<usize, UartResult> {
        let mut received = 0;
        for byte in buf.iter_mut() {
            match self.receive_byte() {
                Ok(Some(b)) => {
                    *byte = b;
                    received += 1;
                }
                Ok(None) => break, // 无数据可用
                Err(e) => return Err(e),
            }
        }
        Ok(received)
    }

    /// 检查是否有数据可读
    ///
    /// # 返回值
    /// - `true`: 有数据可读
    /// - `false`: 无数据可读
    pub fn is_data_ready(&self) -> bool {
        let lsr = self.read_reg(regs::offset::LSR);
        (lsr & regs::lsr::DR) != 0
    }

    /// 检查发送是否完成
    ///
    /// # 返回值
    /// - `true`: 发送完成
    /// - `false`: 发送未完成
    pub fn is_tx_empty(&self) -> bool {
        let lsr = self.read_reg(regs::offset::LSR);
        (lsr & regs::lsr::TEMT) != 0
    }

    /// 等待发送完成
    ///
    /// # 参数
    /// - `timeout`: 超时计数（循环次数）
    ///
    /// # 返回值
    /// - `Ok(())`: 发送完成
    /// - `Err(UartResult::Timeout)`: 超时
    pub fn wait_tx_empty(&self, timeout: usize) -> Result<(), UartResult> {
        let mut count = timeout;
        while count > 0 {
            if self.is_tx_empty() {
                return Ok(());
            }
            core::hint::spin_loop();
            count -= 1;
        }
        Err(UartResult::Timeout)
    }

    /// 获取线路状态
    ///
    /// # 返回值
    /// 返回 LSR 寄存器值
    pub fn get_line_status(&self) -> u32 {
        self.read_reg(regs::offset::LSR)
    }

    /// 获取中断标识
    ///
    /// # 返回值
    /// 返回 IIR 寄存器值
    pub fn get_interrupt_id(&self) -> u32 {
        self.read_reg(regs::offset::IIR)
    }

    /// 回环测试
    ///
    /// # 参数
    /// - `test_data`: 要发送的测试数据
    ///
    /// # 返回值
    /// - `Ok(bool)`: `true` 表示回环测试成功（接收到相同数据）
    /// - `Err(UartResult)`: 错误信息
    ///
    /// # 说明
    /// 回环测试需要短接 RX/TX 引脚，发送数据后应该能接收到相同的数据
    pub fn loopback_test(&self, test_data: &[u8]) -> Result<bool, UartResult> {
        log::info!("[UART] 开始回环测试（请确保 RX/TX 引脚已短接）");
        
        // 1. 清空接收 FIFO
        let mut timeout = 1000;
        while self.is_data_ready() && timeout > 0 {
            let _ = self.receive_byte();
            timeout -= 1;
        }

        // 2. 发送测试数据
        let sent = self.send(test_data)?;
        log::info!("[UART] 已发送 {} 字节测试数据", sent);

        // 3. 等待发送完成
        self.wait_tx_empty(10000)?;

        // 4. 等待一小段时间让数据通过回环
        let mut delay = 10000;
        while delay > 0 {
            core::hint::spin_loop();
            delay -= 1;
        }

        // 5. 接收数据
        let mut recv_buf: [u8; 256] = [0; 256];
        let received = self.receive(&mut recv_buf[..sent.min(256)])?;
        log::info!("[UART] 接收到 {} 字节数据", received);

        // 6. 比较数据
        if received != sent {
            log::warn!("[UART] 回环测试失败：发送 {} 字节，接收 {} 字节", sent, received);
            return Ok(false);
        }

        let mut match_count = 0;
        for i in 0..sent.min(received) {
            if test_data[i] == recv_buf[i] {
                match_count += 1;
            } else {
                log::warn!("[UART] 数据不匹配：位置 {}，发送 0x{:02X}，接收 0x{:02X}", 
                          i, test_data[i], recv_buf[i]);
            }
        }

        if match_count == sent {
            log::info!("[UART] 回环测试成功：所有 {} 字节数据匹配", sent);
            Ok(true)
        } else {
            log::warn!("[UART] 回环测试部分成功：{} / {} 字节匹配", match_count, sent);
            Ok(false)
        }
    }
}
