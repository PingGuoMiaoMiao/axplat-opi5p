//! RK3588 UART 寄存器定义（DesignWare APB UART / DW8250）

/// UART 寄存器偏移量（基于 DesignWare APB UART 标准）
/// 注意：RK3588 使用 reg-shift=2, reg-io-width=4，寄存器偏移量已按 4 字节对齐
pub mod offset {
    // 基本寄存器（使用 4 字节对齐）
    pub const RBR: usize = 0x00;      // 接收缓冲寄存器（只读）
    pub const THR: usize = 0x00;       // 发送保持寄存器（只写）
    pub const DLL: usize = 0x00;      // 波特率分频器低位（DLAB=1）
    pub const IER: usize = 0x04;       // 中断使能寄存器
    pub const DLH: usize = 0x04;      // 波特率分频器高位（DLAB=1）
    pub const IIR: usize = 0x08;       // 中断标识寄存器（只读）
    pub const FCR: usize = 0x08;       // FIFO 控制寄存器（只写）
    pub const LCR: usize = 0x0C;       // 线路控制寄存器
    pub const MCR: usize = 0x10;       // 调制解调器控制寄存器
    pub const LSR: usize = 0x14;      // 线路状态寄存器（只读）
    pub const MSR: usize = 0x18;      // 调制解调器状态寄存器（只读）
    pub const SCR: usize = 0x1C;       // 暂存寄存器
    pub const SFE: usize = 0x20;       // 软件流控制使能寄存器
    pub const SRF: usize = 0x24;       // 软件流控制流控寄存器
    pub const SRTS: usize = 0x28;      // 软件 RTS 寄存器
    pub const SBC: usize = 0x2C;      // 软件断点控制寄存器
    pub const SDMAM: usize = 0x30;     // 软件 DMA 模式寄存器
    pub const SFE_REG: usize = 0x70;  // 软件流控制使能寄存器（扩展）
    pub const SRTS_REG: usize = 0x74; // 软件 RTS 寄存器（扩展）
    pub const SBC_REG: usize = 0x78;  // 软件断点控制寄存器（扩展）
}

/// IER (Interrupt Enable Register) 位定义
pub mod ier {
    pub const RDA: u32 = 1 << 0;      // 接收数据可用中断
    pub const THRE: u32 = 1 << 1;     // 发送保持寄存器空中断
    pub const RLSE: u32 = 1 << 2;     // 接收线路状态中断
    pub const MS: u32 = 1 << 3;       // 调制解调器状态中断
}

/// IIR (Interrupt Identification Register) 位定义
pub mod iir {
    pub const IP: u32 = 1 << 0;       // 中断挂起（0=有中断，1=无中断）
    pub const IID_MASK: u32 = 0x0E;   // 中断标识掩码
    pub const IID_NONE: u32 = 0x01;   // 无中断
    pub const IID_RLSE: u32 = 0x06;   // 接收线路状态
    pub const IID_RDA: u32 = 0x04;    // 接收数据可用
    pub const IID_THRE: u32 = 0x02;   // 发送保持寄存器空
    pub const IID_MS: u32 = 0x00;     // 调制解调器状态
    pub const FIFO_ENABLED: u32 = 0xC0; // FIFO 已使能
}

/// FCR (FIFO Control Register) 位定义
pub mod fcr {
    pub const FIFO_EN: u32 = 1 << 0;  // FIFO 使能
    pub const RX_FIFO_RESET: u32 = 1 << 1; // 接收 FIFO 复位
    pub const TX_FIFO_RESET: u32 = 1 << 2; // 发送 FIFO 复位
    pub const DMA_MODE: u32 = 1 << 3; // DMA 模式
    pub const RX_TRIG_1: u32 = 0x00;  // 接收触发级别：1 字节
    pub const RX_TRIG_1_4: u32 = 0x40; // 接收触发级别：1/4 FIFO
    pub const RX_TRIG_1_2: u32 = 0x80; // 接收触发级别：1/2 FIFO
    pub const RX_TRIG_3_4: u32 = 0xC0; // 接收触发级别：3/4 FIFO
}

/// LCR (Line Control Register) 位定义
pub mod lcr {
    pub const WLS_MASK: u32 = 0x03;   // 字符长度掩码
    pub const WLS_5: u32 = 0x00;      // 5 位
    pub const WLS_6: u32 = 0x01;      // 6 位
    pub const WLS_7: u32 = 0x02;      // 7 位
    pub const WLS_8: u32 = 0x03;      // 8 位
    pub const STB: u32 = 1 << 2;      // 停止位（0=1 位，1=1.5/2 位）
    pub const PEN: u32 = 1 << 3;      // 奇偶校验使能
    pub const EPS: u32 = 1 << 4;      // 偶校验选择（0=奇，1=偶）
    pub const SP: u32 = 1 << 5;       // 粘性奇偶校验
    pub const SB: u32 = 1 << 6;       // 设置断点
    pub const DLAB: u32 = 1 << 7;     // 分频器锁存访问位
}

/// LSR (Line Status Register) 位定义
pub mod lsr {
    pub const DR: u32 = 1 << 0;       // 数据就绪
    pub const OE: u32 = 1 << 1;       // 溢出错误
    pub const PE: u32 = 1 << 2;       // 奇偶校验错误
    pub const FE: u32 = 1 << 3;       // 帧错误
    pub const BI: u32 = 1 << 4;       // 断点指示
    pub const THRE: u32 = 1 << 5;     // 发送保持寄存器空
    pub const TEMT: u32 = 1 << 6;     // 发送器空
    pub const RX_FIFO_ERR: u32 = 1 << 7; // 接收 FIFO 错误
}

/// MCR (Modem Control Register) 位定义
pub mod mcr {
    pub const DTR: u32 = 1 << 0;      // 数据终端就绪
    pub const RTS: u32 = 1 << 1;      // 请求发送
    pub const OUT1: u32 = 1 << 2;     // 输出 1
    pub const OUT2: u32 = 1 << 3;     // 输出 2
    pub const LOOP: u32 = 1 << 4;     // 回环模式
}

/// MSR (Modem Status Register) 位定义
pub mod msr {
    pub const DCTS: u32 = 1 << 0;     // CTS 变化
    pub const DDSR: u32 = 1 << 1;     // DSR 变化
    pub const TERI: u32 = 1 << 2;     // 铃音指示
    pub const DDCD: u32 = 1 << 3;     // DCD 变化
    pub const CTS: u32 = 1 << 4;      // 清除发送
    pub const DSR: u32 = 1 << 5;      // 数据设置就绪
    pub const RI: u32 = 1 << 6;       // 振铃指示
    pub const DCD: u32 = 1 << 7;      // 数据载波检测
}

/// 波特率预设值
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaudRate {
    B115200 = 115200,
    B57600 = 57600,
    B38400 = 38400,
    B19200 = 19200,
    B9600 = 9600,
    B4800 = 4800,
    B2400 = 2400,
    B1200 = 1200,
}

impl BaudRate {
    /// 从数值创建波特率
    pub fn from_value(value: u32) -> Option<Self> {
        match value {
            115200 => Some(BaudRate::B115200),
            57600 => Some(BaudRate::B57600),
            38400 => Some(BaudRate::B38400),
            19200 => Some(BaudRate::B19200),
            9600 => Some(BaudRate::B9600),
            4800 => Some(BaudRate::B4800),
            2400 => Some(BaudRate::B2400),
            1200 => Some(BaudRate::B1200),
            _ => None,
        }
    }
}

/// UART 操作结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UartResult {
    Ok,
    Timeout,
    Overflow,
    FramingError,
    ParityError,
    BreakError,
    Error,
}
