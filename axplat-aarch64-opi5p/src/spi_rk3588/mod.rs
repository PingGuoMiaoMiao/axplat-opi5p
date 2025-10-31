#![doc = "SPI driver for Rockchip RK3588 SoC (Rockchip RK3066 SPI Controller)"]

use core::ptr::{read_volatile, write_volatile};

pub mod regs;
pub use regs::{SpiMode, SpiDataBits, SpiTransferMode, SpiResult};

/// RK3588 SPI 驱动（Rockchip RK3066 SPI Controller）
pub struct RK3588Spi {
    base_addr: usize,
}

impl RK3588Spi {
    /// 创建新的 SPI 控制器实例
    ///
    /// # 参数
    /// - `base_addr`: SPI 控制器基地址（虚拟地址）
    ///
    /// # 示例
    /// ```
    /// let spi0 = RK3588Spi::new(0xffff_0000_feb0_0000);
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

    /// 初始化 SPI 控制器
    ///
    /// # 参数
    /// - `mode`: SPI 模式（Mode0-Mode3）
    /// - `data_bits`: 数据位宽（4/8/16/32 位）
    /// - `speed_hz`: 时钟频率（Hz）
    /// - `chip_select`: 片选编号（0-1）
    ///
    /// # 说明
    /// 初始化包括：
    /// 1. 禁用 SPI 控制器
    /// 2. 配置控制寄存器
    /// 3. 配置波特率
    /// 4. 配置 FIFO 阈值
    /// 5. 使能 SPI 控制器
    pub fn init(&self, mode: SpiMode, data_bits: SpiDataBits, speed_hz: u32, chip_select: u8) {
        // 1. 禁用 SPI
        self.disable();

        // 2. 等待禁用完成
        self.wait_idle();

        // 3. 清除所有中断
        self.clear_all_interrupts();

        // 4. 配置控制寄存器
        self.configure_ctrlr0(mode, data_bits);

        // 5. 配置波特率
        self.set_baud_rate(speed_hz);

        // 6. 配置 FIFO 阈值
        self.configure_fifo_thresholds();

        // 7. 配置片选
        self.set_chip_select(chip_select);

        // 8. 使能 SPI
        self.enable();

        log::info!("[SPI] SPI 初始化完成（模式: {:?}, 数据位: {:?}, 频率: {} Hz, CS: {}）", 
                   mode, data_bits, speed_hz, chip_select);
    }

    /// 配置 CTRLR0 寄存器
    fn configure_ctrlr0(&self, mode: SpiMode, data_bits: SpiDataBits) {
        let mut ctrlr0 = 0u32;

        // 数据帧大小
        match data_bits {
            SpiDataBits::Bits4 => ctrlr0 |= regs::ctrlr0::DFS_4BIT,
            SpiDataBits::Bits8 => ctrlr0 |= regs::ctrlr0::DFS_8BIT,
            SpiDataBits::Bits16 => ctrlr0 |= regs::ctrlr0::DFS_16BIT,
            SpiDataBits::Bits32 => ctrlr0 |= regs::ctrlr0::DFS_32BIT,
        }

        // 帧格式：Motorola SPI
        ctrlr0 |= regs::ctrlr0::FRF_MOTOROLA;

        // SPI 模式：CPOL 和 CPHA
        match mode {
            SpiMode::Mode0 => {
                // CPOL=0, CPHA=0
                ctrlr0 &= !regs::ctrlr0::SCPOL;
                ctrlr0 &= !regs::ctrlr0::SCPH;
            }
            SpiMode::Mode1 => {
                // CPOL=0, CPHA=1
                ctrlr0 &= !regs::ctrlr0::SCPOL;
                ctrlr0 |= regs::ctrlr0::SCPH;
            }
            SpiMode::Mode2 => {
                // CPOL=1, CPHA=0
                ctrlr0 |= regs::ctrlr0::SCPOL;
                ctrlr0 &= !regs::ctrlr0::SCPH;
            }
            SpiMode::Mode3 => {
                // CPOL=1, CPHA=1
                ctrlr0 |= regs::ctrlr0::SCPOL;
                ctrlr0 |= regs::ctrlr0::SCPH;
            }
        }

        // 传输模式：发送和接收
        ctrlr0 |= regs::ctrlr0::TMOD_TX_AND_RX;

        self.write_reg(regs::offset::CTRLR0, ctrlr0);
    }

    /// 配置波特率
    ///
    /// # 参数
    /// - `speed_hz`: 期望的时钟频率（Hz）
    ///
    /// # 说明
    /// 波特率分频器 = 源时钟频率 / 期望频率
    /// RK3588 SPI 源时钟通常是 200MHz
    fn set_baud_rate(&self, speed_hz: u32) {
        const SPI_CLK_FREQ: u32 = 200_000_000; // 200 MHz（需要从设备树确认）

        // 计算分频器值（最小为 2）
        let divisor = (SPI_CLK_FREQ / speed_hz).max(2).min(65535);
        self.write_reg(regs::offset::BAUDR, divisor);

        log::info!("[SPI] 波特率配置: {} Hz (分频器: {})", speed_hz, divisor);
    }

    /// 配置 FIFO 阈值
    fn configure_fifo_thresholds(&self) {
        // 发送 FIFO 阈值：1/2 FIFO（通常为 16）
        self.write_reg(regs::offset::TXFTLR, 16);
        // 接收 FIFO 阈值：1/4 FIFO（通常为 8）
        self.write_reg(regs::offset::RXFTLR, 8);
    }

    /// 设置片选
    ///
    /// # 参数
    /// - `chip_select`: 片选编号（0 或 1）
    fn set_chip_select(&self, chip_select: u8) {
        let ser = 1 << chip_select; // 片选位
        self.write_reg(regs::offset::SER, ser);
    }

    /// 使能 SPI 控制器
    fn enable(&self) {
        self.write_reg(regs::offset::SSIENR, regs::ssienr::SSI_EN);
    }

    /// 禁用 SPI 控制器
    fn disable(&self) {
        self.write_reg(regs::offset::SSIENR, 0);
    }

    /// 等待 SPI 空闲
    fn wait_idle(&self) -> Result<(), SpiResult> {
        let mut timeout = 10000;
        while timeout > 0 {
            let sr = self.read_reg(regs::offset::SR);
            if (sr & regs::sr::BUSY) == 0 {
                return Ok(());
            }
            core::hint::spin_loop();
            timeout -= 1;
        }
        Err(SpiResult::Timeout)
    }

    /// 清除所有中断
    fn clear_all_interrupts(&self) {
        // 读取 ISR 以清除中断
        let _isr = self.read_reg(regs::offset::ISR);
        // 写入 ICR 清除中断
        self.write_reg(regs::offset::ICR, 0xFFFFFFFF);
    }

    /// 检查发送 FIFO 是否非满
    fn is_tx_fifo_not_full(&self) -> bool {
        let sr = self.read_reg(regs::offset::SR);
        (sr & regs::sr::TFNF) != 0
    }

    /// 检查接收 FIFO 是否非空
    fn is_rx_fifo_not_empty(&self) -> bool {
        let sr = self.read_reg(regs::offset::SR);
        (sr & regs::sr::RFNE) != 0
    }

    /// 发送单个字节
    ///
    /// # 参数
    /// - `byte`: 要发送的字节
    ///
    /// # 返回值
    /// - `Ok(())`: 发送成功
    /// - `Err(SpiResult)`: 错误信息
    pub fn send_byte(&self, byte: u8) -> Result<(), SpiResult> {
        // 等待发送 FIFO 非满
        let mut timeout = 10000;
        while timeout > 0 {
            if self.is_tx_fifo_not_full() {
                self.write_reg(regs::offset::DR, byte as u32);
                return Ok(());
            }
            core::hint::spin_loop();
            timeout -= 1;
        }
        Err(SpiResult::Timeout)
    }

    /// 接收单个字节
    ///
    /// # 返回值
    /// - `Ok(Some(u8))`: 接收到数据
    /// - `Ok(None)`: 无数据可用
    /// - `Err(SpiResult)`: 错误信息
    pub fn receive_byte(&self) -> Result<Option<u8>, SpiResult> {
        if self.is_rx_fifo_not_empty() {
            let data = self.read_reg(regs::offset::DR) as u8;
            return Ok(Some(data));
        }
        Ok(None)
    }

    /// SPI 传输（发送并接收）
    ///
    /// # 参数
    /// - `tx_data`: 发送数据
    /// - `rx_buf`: 接收缓冲区
    ///
    /// # 返回值
    /// - `Ok(usize)`: 实际传输的字节数
    /// - `Err(SpiResult)`: 错误信息
    ///
    /// # 说明
    /// 如果 `tx_data` 长度大于 `rx_buf` 长度，只接收 `rx_buf` 长度的数据
    /// 如果 `rx_buf` 长度大于 `tx_data` 长度，只发送 `tx_data` 长度的数据
    pub fn transfer(&self, tx_data: &[u8], rx_buf: &mut [u8]) -> Result<usize, SpiResult> {
        let len = tx_data.len().min(rx_buf.len());
        let mut sent = 0;
        let mut received = 0;

        // 发送数据
        for &byte in tx_data.iter().take(len) {
            self.send_byte(byte)?;
            sent += 1;
        }

        // 等待传输完成
        self.wait_idle()?;

        // 接收数据
        let mut timeout = 10000;
        while received < len && timeout > 0 {
            if let Some(byte) = self.receive_byte()? {
                rx_buf[received] = byte;
                received += 1;
            } else {
                core::hint::spin_loop();
                timeout -= 1;
            }
        }

        Ok(received)
    }

    /// 仅发送数据
    ///
    /// # 参数
    /// - `data`: 要发送的数据
    ///
    /// # 返回值
    /// - `Ok(usize)`: 实际发送的字节数
    /// - `Err(SpiResult)`: 错误信息
    pub fn send(&self, data: &[u8]) -> Result<usize, SpiResult> {
        let mut sent = 0;
        for &byte in data {
            self.send_byte(byte)?;
            sent += 1;
        }
        self.wait_idle()?;
        Ok(sent)
    }

    /// 仅接收数据
    ///
    /// # 参数
    /// - `buf`: 接收缓冲区
    /// - `dummy_byte`: 用于触发接收的虚拟字节（通常为 0xFF）
    ///
    /// # 返回值
    /// - `Ok(usize)`: 实际接收的字节数
    /// - `Err(SpiResult)`: 错误信息
    pub fn receive(&self, buf: &mut [u8], dummy_byte: u8) -> Result<usize, SpiResult> {
        // 发送虚拟字节以触发接收
        for byte in buf.iter_mut() {
            self.send_byte(dummy_byte)?;
            self.wait_idle()?;
            if let Some(rx_byte) = self.receive_byte()? {
                *byte = rx_byte;
            }
        }
        Ok(buf.len())
    }

    /// 读取 SPI Flash ID（常用命令：0x9F）
    ///
    /// # 返回值
    /// - `Ok(u32)`: Flash ID（通常是 24 位，高 8 位为 0）
    /// - `Err(SpiResult)`: 错误信息
    ///
    /// # 说明
    /// 发送 RDID 命令（0x9F），接收 3 字节 ID
    pub fn read_flash_id(&self) -> Result<u32, SpiResult> {
        let mut id_buf = [0u8; 4];
        let cmd = [0x9F, 0x00, 0x00, 0x00]; // RDID 命令

        self.transfer(&cmd, &mut id_buf)?;

        // 组合 3 字节 ID（忽略第一个字节，通常是命令回显）
        let id = ((id_buf[1] as u32) << 16) | ((id_buf[2] as u32) << 8) | (id_buf[3] as u32);
        Ok(id)
    }

    /// 获取状态寄存器值
    pub fn get_status(&self) -> u32 {
        self.read_reg(regs::offset::SR)
    }

    /// 获取版本寄存器值
    pub fn get_version(&self) -> u32 {
        self.read_reg(regs::offset::VERSION)
    }
}
