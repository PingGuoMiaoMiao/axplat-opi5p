//! RK3588 I2C 寄存器定义（DesignWare I2C Controller）

/// I2C 寄存器偏移量（基于 DesignWare I2C 标准）
pub mod offset {
    // 控制寄存器
    pub const IC_CON: usize = 0x00;              // 控制寄存器
    pub const IC_TAR: usize = 0x04;              // 目标地址寄存器（主模式）
    pub const IC_SAR: usize = 0x08;              // 从机地址寄存器（从模式）
    
    // 数据命令寄存器
    pub const IC_DATA_CMD: usize = 0x10;         // 数据命令寄存器
    
    // SCL 时钟计数寄存器（标准速度 100kHz）
    pub const IC_SS_SCL_HCNT: usize = 0x14;      // 标准速度 SCL 高计数
    pub const IC_SS_SCL_LCNT: usize = 0x18;      // 标准速度 SCL 低计数
    
    // SCL 时钟计数寄存器（快速速度 400kHz）
    pub const IC_FS_SCL_HCNT: usize = 0x1C;      // 快速速度 SCL 高计数
    pub const IC_FS_SCL_LCNT: usize = 0x20;      // 快速速度 SCL 低计数
    
    // HS 模式（高速 3.4MHz，可选）
    pub const IC_HS_SCL_HCNT: usize = 0x24;      // 高速 SCL 高计数
    pub const IC_HS_SCL_LCNT: usize = 0x28;      // 高速 SCL 低计数
    
    // 中断寄存器
    pub const IC_INTR_STAT: usize = 0x2C;        // 中断状态寄存器
    pub const IC_INTR_MASK: usize = 0x30;        // 中断屏蔽寄存器
    pub const IC_RAW_INTR_STAT: usize = 0x34;   // 原始中断状态寄存器
    
    // FIFO 阈值寄存器
    pub const IC_RX_TL: usize = 0x38;            // 接收 FIFO 阈值
    pub const IC_TX_TL: usize = 0x3C;          // 发送 FIFO 阈值
    
    // 清除中断寄存器
    pub const IC_CLR_INTR: usize = 0x40;        // 清除中断
    pub const IC_CLR_RX_UNDER: usize = 0x44;    // 清除接收下溢
    pub const IC_CLR_RX_OVER: usize = 0x48;     // 清除接收上溢
    pub const IC_CLR_TX_OVER: usize = 0x4C;     // 清除发送上溢
    pub const IC_CLR_RD_REQ: usize = 0x50;      // 清除读请求
    pub const IC_CLR_TX_ABRT: usize = 0x54;     // 清除发送中止
    pub const IC_CLR_RX_DONE: usize = 0x58;     // 清除接收完成
    pub const IC_CLR_ACTIVITY: usize = 0x5C;     // 清除活动状态
    pub const IC_CLR_STOP_DET: usize = 0x60;    // 清除停止检测
    pub const IC_CLR_START_DET: usize = 0x64;   // 清除起始检测
    pub const IC_CLR_GEN_CALL: usize = 0x68;    // 清除通用调用
    
    // 使能寄存器
    pub const IC_ENABLE: usize = 0x6C;          // 使能寄存器
    pub const IC_STATUS: usize = 0x70;           // 状态寄存器
    
    // 传输长度寄存器
    pub const IC_TXFLR: usize = 0x74;            // 发送 FIFO 长度（只读）
    pub const IC_RXFLR: usize = 0x78;           // 接收 FIFO 长度（只读）
    
    // SDA 保持寄存器
    pub const IC_SDA_HOLD: usize = 0x7C;        // SDA 保持时间
    
    // 发送中止源寄存器（只读）
    pub const IC_TX_ABRT_SOURCE: usize = 0x80;  // 发送中止源
    
    // 从模式地址屏蔽寄存器
    pub const IC_SLV_DATA_NACK_ONLY: usize = 0x84; // 从模式数据 NACK 仅
    
    // DMA 寄存器
    pub const IC_DMA_CR: usize = 0x88;          // DMA 控制寄存器
    pub const IC_DMA_TDLR: usize = 0x8C;        // DMA 传输数据级别
    pub const IC_DMA_RDLR: usize = 0x90;        // DMA 接收数据级别
    
    // 设置寄存器
    pub const IC_SDA_SETUP: usize = 0x94;      // SDA 设置时间
    pub const IC_ACK_GENERAL_CALL: usize = 0x98; // ACK 通用调用
    pub const IC_ENABLE_STATUS: usize = 0x9C;   // 使能状态（只读）
    
    // 压缩参数寄存器
    pub const IC_FS_SPKLEN: usize = 0xA0;       // 快速速度尖峰长度
    pub const IC_HS_SPKLEN: usize = 0xA4;       // 高速尖峰长度
    
    // 压缩参数寄存器（兼容）
    pub const IC_COMP_PARAM_1: usize = 0xF4;   // 压缩参数 1
    pub const IC_COMP_VERSION: usize = 0xF8;   // 压缩版本
    pub const IC_COMP_TYPE: usize = 0xFC;      // 压缩类型
}

/// IC_CON 寄存器位定义
pub mod ic_con {
    pub const MASTER_MODE: u32 = 1 << 0;        // 主模式（1）或从模式（0）
    pub const SPEED_MASK: u32 = 0x3 << 1;        // 速度选择掩码
    pub const SPEED_STD: u32 = 0x2 << 1;        // 标准速度 100kHz
    pub const SPEED_FAST: u32 = 0x1 << 1;        // 快速速度 400kHz
    pub const SPEED_HIGH: u32 = 0x0 << 1;        // 高速 3.4MHz
    pub const IC_10BITADDR_MASTER: u32 = 1 << 4; // 10 位地址主模式
    pub const IC_10BITADDR_SLAVE: u32 = 1 << 3; // 10 位地址从模式
    pub const IC_RESTART_EN: u32 = 1 << 5;      // 重新启动使能
    pub const IC_SLAVE_DISABLE: u32 = 1 << 6;   // 禁用从模式
}

/// IC_DATA_CMD 寄存器位定义
pub mod ic_data_cmd {
    pub const CMD_READ: u32 = 1 << 8;            // 读命令（1）或写命令（0）
    pub const CMD_STOP: u32 = 1 << 9;           // 停止条件（1）或继续（0）
    pub const CMD_RESTART: u32 = 1 << 10;       // 重新启动条件
    pub const FIRST_DATA_BYTE: u32 = 1 << 11;    // 第一个数据字节
    pub const DATA_MASK: u32 = 0xFF;            // 数据掩码（低 8 位）
}

/// IC_ENABLE 寄存器位定义
pub mod ic_enable {
    pub const ENABLE: u32 = 1 << 0;             // 使能 I2C 控制器
    pub const ABORT: u32 = 1 << 1;              // 中止传输
}

/// IC_STATUS 寄存器位定义
pub mod ic_status {
    pub const ACTIVITY: u32 = 1 << 0;           // 活动状态
    pub const TFNF: u32 = 1 << 1;               // 发送 FIFO 未满
    pub const TFE: u32 = 1 << 2;                // 发送 FIFO 空
    pub const RFNE: u32 = 1 << 3;               // 接收 FIFO 非空
    pub const RFF: u32 = 1 << 4;                // 接收 FIFO 满
    pub const MST_ACTIVITY: u32 = 1 << 5;       // 主模式活动
    pub const SLV_ACTIVITY: u32 = 1 << 6;       // 从模式活动
}

/// IC_INTR_STAT 中断位定义
pub mod ic_intr_stat {
    pub const R_RX_UNDER: u32 = 1 << 0;         // 接收下溢
    pub const R_RX_OVER: u32 = 1 << 1;         // 接收上溢
    pub const R_RX_FULL: u32 = 1 << 2;          // 接收 FIFO 满
    pub const R_TX_OVER: u32 = 1 << 3;          // 发送上溢
    pub const R_TX_EMPTY: u32 = 1 << 4;         // 发送 FIFO 空
    pub const R_RD_REQ: u32 = 1 << 5;          // 读请求（从模式）
    pub const R_TX_ABRT: u32 = 1 << 6;          // 发送中止
    pub const R_RX_DONE: u32 = 1 << 7;          // 接收完成
    pub const R_ACTIVITY: u32 = 1 << 8;         // 活动状态
    pub const R_STOP_DET: u32 = 1 << 9;         // 停止检测
    pub const R_START_DET: u32 = 1 << 10;       // 起始检测
    pub const R_GEN_CALL: u32 = 1 << 11;        // 通用调用
}

/// I2C 速度模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedMode {
    Standard = 0,  // 标准速度 100kHz
    Fast = 1,      // 快速速度 400kHz
    High = 2,      // 高速 3.4MHz（RK3588 支持）
}

/// I2C 操作结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum I2cResult {
    Ok,
    Timeout,
    ArbitrationLost,
    BusError,
    Nack,
    Unknown,
}

