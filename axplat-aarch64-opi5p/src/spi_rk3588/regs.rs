//! RK3588 SPI 寄存器定义（Rockchip RK3066 SPI Controller）

/// SPI 寄存器偏移量（基于 Rockchip RK3066 SPI 标准）
pub mod offset {
    // 控制寄存器
    pub const CTRLR0: usize = 0x00;    // 控制寄存器 0
    pub const CTRLR1: usize = 0x04;    // 控制寄存器 1（传输长度）
    pub const SSIENR: usize = 0x08;    // SPI 使能寄存器
    pub const MWCR: usize = 0x0C;      // 主写控制寄存器
    pub const SER: usize = 0x10;      // 从设备使能寄存器
    pub const BAUDR: usize = 0x14;    // 波特率分频寄存器
    pub const TXFTLR: usize = 0x18;   // 发送 FIFO 阈值寄存器
    pub const RXFTLR: usize = 0x1C;   // 接收 FIFO 阈值寄存器
    pub const TXFLR: usize = 0x20;    // 发送 FIFO 级别寄存器（只读）
    pub const RXFLR: usize = 0x24;    // 接收 FIFO 级别寄存器（只读）
    pub const SR: usize = 0x28;       // 状态寄存器（只读）
    pub const IMR: usize = 0x2C;      // 中断屏蔽寄存器
    pub const ISR: usize = 0x30;      // 中断状态寄存器（只读）
    pub const RISR: usize = 0x34;     // 原始中断状态寄存器（只读）
    pub const ICR: usize = 0x38;      // 中断清除寄存器
    pub const DMACR: usize = 0x3C;    // DMA 控制寄存器
    pub const DMATDLR: usize = 0x40;  // DMA 发送数据级别寄存器
    pub const DMARDLR: usize = 0x44;  // DMA 接收数据级别寄存器
    pub const IDR: usize = 0xF8;      // 识别寄存器（只读）
    pub const VERSION: usize = 0xFC;   // 版本寄存器（只读）
    // 数据寄存器
    pub const DR: usize = 0x60;        // 数据寄存器
}

/// CTRLR0 寄存器位定义
pub mod ctrlr0 {
    pub const DFS_MASK: u32 = 0x1F;         // 数据帧大小掩码（0-31 位，实际数据位数-1）
    pub const DFS_4BIT: u32 = 0x03;         // 4 位
    pub const DFS_8BIT: u32 = 0x07;         // 8 位
    pub const DFS_16BIT: u32 = 0x0F;         // 16 位
    pub const FRF_MASK: u32 = 0x3 << 4;     // 帧格式掩码
    pub const FRF_MOTOROLA: u32 = 0x0 << 4; // Motorola SPI
    pub const FRF_TI: u32 = 0x1 << 4;       // TI SSP
    pub const FRF_NS: u32 = 0x2 << 4;       // National Microwire
    pub const SCPH: u32 = 1 << 6;           // 串行时钟相位
    pub const SCPOL: u32 = 1 << 7;          // 串行时钟极性
    pub const TMOD_MASK: u32 = 0x3 << 8;    // 传输模式掩码
    pub const TMOD_TX_AND_RX: u32 = 0x0 << 8; // 发送和接收
    pub const TMOD_TX_ONLY: u32 = 0x1 << 8;   // 仅发送
    pub const TMOD_RX_ONLY: u32 = 0x2 << 8;   // 仅接收
    pub const TMOD_EEPROM_READ: u32 = 0x3 << 8; // EEPROM 读模式
    pub const SLV_OE: u32 = 1 << 10;        // 从设备输出使能
    pub const SRL: u32 = 1 << 11;           // 移位寄存器循环
    pub const CFS_MASK: u32 = 0xF << 12;    // 控制帧大小掩码
    pub const DFS_32BIT: u32 = 0x1F;         // 32 位（扩展到 CTRLR1）
}

/// SSIENR 寄存器位定义
pub mod ssienr {
    pub const SSI_EN: u32 = 1 << 0;        // SPI 使能
}

/// SR 状态寄存器位定义
pub mod sr {
    pub const BUSY: u32 = 1 << 0;           // 忙标志
    pub const TFNF: u32 = 1 << 1;           // 发送 FIFO 非满
    pub const TFE: u32 = 1 << 2;            // 发送 FIFO 空
    pub const RFNE: u32 = 1 << 3;           // 接收 FIFO 非空
    pub const RFF: u32 = 1 << 4;           // 接收 FIFO 满
    pub const TXE: u32 = 1 << 5;            // 传输错误
    pub const DCOL: u32 = 1 << 6;          // 数据冲突
}

/// IMR 中断屏蔽寄存器位定义
pub mod imr {
    pub const TXEIM: u32 = 1 << 0;          // 传输错误中断屏蔽
    pub const TXOIM: u32 = 1 << 1;          // 发送溢出中断屏蔽
    pub const RXUIM: u32 = 1 << 2;          // 接收下溢中断屏蔽
    pub const RXOIM: u32 = 1 << 3;          // 接收溢出中断屏蔽
    pub const RXFIM: u32 = 1 << 4;          // 接收 FIFO 满中断屏蔽
    pub const MSTIM: u32 = 1 << 5;          // 主模式中断屏蔽
}

/// SPI 模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiMode {
    Mode0 = 0,  // CPOL=0, CPHA=0
    Mode1 = 1,  // CPOL=0, CPHA=1
    Mode2 = 2,  // CPOL=1, CPHA=0
    Mode3 = 3,  // CPOL=1, CPHA=1
}

/// SPI 数据位宽
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiDataBits {
    Bits4 = 4,
    Bits8 = 8,
    Bits16 = 16,
    Bits32 = 32,
}

/// SPI 传输模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiTransferMode {
    TxAndRx,      // 发送和接收
    TxOnly,       // 仅发送
    RxOnly,       // 仅接收
    EepromRead,   // EEPROM 读模式
}

/// SPI 操作结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiResult {
    Ok,
    Timeout,
    Overflow,
    Underflow,
    Busy,
    Error,
}
