//! RK3588 USB 寄存器定义（DWC3 USB Controller）

/// DWC3 USB 控制器寄存器偏移量（基于 Synopsys DWC3 标准）
pub mod offset {
    // 全局寄存器
    pub const GSBUSCFG0: usize = 0x00;        // 全局总线配置 0
    pub const GSBUSCFG1: usize = 0x04;        // 全局总线配置 1
    pub const GTXTHRCFG: usize = 0x08;        // TX 阈值配置
    pub const GRXTHRCFG: usize = 0x0C;        // RX 阈值配置
    pub const GCTL: usize = 0xC110;          // 全局控制寄存器
    pub const GUCTL: usize = 0xC118;         // 全局用户控制寄存器
    pub const GUSB2PHYCFG0: usize = 0xC200;  // USB2 PHY 配置 0
    pub const GUSB3PIPECTL0: usize = 0xC2C0; // USB3 管道控制 0
    
    // 设备事件寄存器
    pub const GEVNTADR0: usize = 0xC204;     // 事件缓冲区地址 0
    pub const GEVNTADR1: usize = 0xC208;     // 事件缓冲区地址 1
    pub const GEVNTSIZ0: usize = 0xC20C;     // 事件缓冲区大小 0
    pub const GEVNTSIZ1: usize = 0xC210;     // 事件缓冲区大小 1
    pub const GEVNTCOUNT0: usize = 0xC214;   // 事件计数 0
    pub const GEVNTCOUNT1: usize = 0xC218;   // 事件计数 1
    
    // 设备模式寄存器
    pub const DCFG: usize = 0xC700;          // 设备配置寄存器
    pub const DCTL: usize = 0xC704;          // 设备控制寄存器
    pub const DEVTEN: usize = 0xC708;        // 设备事件使能
    pub const DSTS: usize = 0xC708;         // 设备状态
    pub const DGVMDIS: usize = 0xC710;       // 设备通用 MDIS
    pub const DCTL2: usize = 0xC710;         // 设备控制 2
    
    // 端点配置寄存器
    pub const DEPCFG: usize = 0xC800;        // 端点配置（基址，每个端点 +0x20）
    pub const DEPCTL: usize = 0xC800 + 0x04; // 端点控制
    pub const DEPSTS: usize = 0xC800 + 0x08; // 端点状态
    pub const DEPCMDPAR2: usize = 0xC800 + 0x0C; // 端点命令参数 2
    pub const DEPCMDPAR0: usize = 0xC800 + 0x10; // 端点命令参数 0
    pub const DEPCMDPAR1: usize = 0xC800 + 0x14; // 端点命令参数 1
    pub const DEPXFERCFG: usize = 0xC800 + 0x18; // 端点传输配置
    pub const DEPCFGFIFO: usize = 0xC800 + 0x1C; // 端点 FIFO 配置
    
    // 主机模式寄存器（简化）
    pub const GHWPARAMS0: usize = 0xC100;    // 硬件参数 0
    pub const GHWPARAMS1: usize = 0xC104;    // 硬件参数 1
    pub const GHWPARAMS2: usize = 0xC108;    // 硬件参数 2
    pub const GHWPARAMS3: usize = 0xC10C;    // 硬件参数 3
    pub const GHWPARAMS4: usize = 0xC110;    // 硬件参数 4
    pub const GHWPARAMS5: usize = 0xC114;    // 硬件参数 5
    pub const GHWPARAMS6: usize = 0xC118;    // 硬件参数 6
    pub const GHWPARAMS7: usize = 0xC11C;    // 硬件参数 7
    
    // USB 事件寄存器
    pub const GEVNTCOUNT: usize = 0xC214;    // 事件计数
    pub const GEVNTADDR: usize = 0xC204;     // 事件地址
    
    // FIFO 地址和大小
    pub const FIFOSIZE0: usize = 0x0100;     // FIFO 大小 0（基址）
    
    // 主机模式寄存器（需要补充）
    pub const HCFG: usize = 0xC400;         // 主机配置寄存器
    pub const HFRMINTRVL: usize = 0xC404;   // 主机帧间隔寄存器
    pub const HPTXFSIZ: usize = 0xC408;    // 主机周期性传输 FIFO 大小
    pub const HPRT0: usize = 0xC440;         // 主机端口控制和状态寄存器 0
    
    // 全局复位控制
    pub const GRSTCTL: usize = 0xC10C;     // 全局复位控制
}

/// GCTL 寄存器位定义
pub mod gctl {
    pub const CORESOFTRESET: u32 = 1 << 11;   // 核心软复位
    pub const DSBLCLKGTNG: u32 = 1 << 0;      // 禁用时钟门控
    pub const PRTCAPDIR_SHIFT: u32 = 12;      // 端口能力方向位偏移
    pub const PRTCAPDIR_MASK: u32 = 0x3 << 12; // 端口能力方向掩码
    pub const PRTCAPDIR_HOST: u32 = 0x1 << 12; // 主机模式
    pub const PRTCAPDIR_DEVICE: u32 = 0x2 << 12; // 设备模式
    pub const PRTCAPDIR_OTG: u32 = 0x3 << 12;  // OTG 模式
}

/// DCTL 寄存器位定义
pub mod dctl {
    pub const RUN_STOP: u32 = 1 << 0;         // 运行/停止
    pub const SOFTDISCONNECT: u32 = 1 << 1;  // 软断开
    pub const GNPINNAKSTS: u32 = 1 << 11;    // GNPINNAK 状态
    pub const GNPINNAKSTS_IID: u32 = 1 << 16; // GNPINNAK IID
}

/// DEPCTL 寄存器位定义
pub mod depctl {
    pub const EPENA: u32 = 1 << 31;           // 端点使能
    pub const EPDIS: u32 = 1 << 30;           // 端点禁用
    pub const SETD1PID: u32 = 1 << 29;        // 设置 D1 PID
    pub const SETD0PID: u32 = 1 << 28;        // 设置 D0 PID
    pub const SNAK: u32 = 1 << 27;            // 发送 NAK
    pub const CNAK: u32 = 1 << 26;            // 清除 NAK
    pub const TXFNUM_SHIFT: u32 = 22;         // TX FIFO 编号位偏移
    pub const TXFNUM_MASK: u32 = 0xF << 22;   // TX FIFO 编号掩码
    pub const STALL: u32 = 1 << 21;           // 停止端点
    pub const EP_TYPE_SHIFT: u32 = 18;        // 端点类型位偏移
    pub const EP_TYPE_MASK: u32 = 0x3 << 18;   // 端点类型掩码
    pub const EP_TYPE_BULK: u32 = 0x2 << 18;  // 批量传输
    pub const EP_TYPE_INTR: u32 = 0x3 << 18;  // 中断传输
    pub const EP_TYPE_ISOC: u32 = 0x1 << 18;  // 等时传输
    pub const EP_TYPE_CTRL: u32 = 0x0 << 18;   // 控制传输
    pub const USBACTEP: u32 = 1 << 7;         // USB 激活端点
    pub const HWO: u32 = 1 << 0;             // 硬件拥有位
}

/// HPRT0 寄存器位定义（主机端口控制和状态）
pub mod hprt0 {
    pub const PRST: u32 = 1 << 0;             // 端口复位
    pub const PRT_CONNECT_STATUS: u32 = 1 << 1; // 端口连接状态
    pub const PRT_ENABLED: u32 = 1 << 2;      // 端口使能
    pub const PRT_OVER_CURRENT: u32 = 1 << 4; // 过流
    pub const PRT_RESUME: u32 = 1 << 6;       // 恢复
    pub const PRT_SUSPEND: u32 = 1 << 7;      // 挂起
    pub const PRT_SPEED_SHIFT: u32 = 9;       // 速度位偏移
    pub const PRT_SPEED_MASK: u32 = 0x7 << 9; // 速度掩码
    pub const PRT_TEST: u32 = 1 << 12;        // 测试
    pub const PRT_POWER: u32 = 1 << 14;       // 电源
}

/// TRB 控制字段位定义
pub mod trb_ctrl {
    pub const HWO: u32 = 1 << 0;              // 硬件拥有位
    pub const CHN: u32 = 1 << 4;              // 链标志
    pub const IOC: u32 = 1 << 5;              // 中断完成
    pub const TYPE_SHIFT: u32 = 1;           // 类型位偏移
    pub const TYPE_MASK: u32 = 0xF << 1;      // 类型掩码
    pub const CSP: u32 = 1 << 16;             // 短数据包
    pub const ISP_IMI: u32 = 1 << 17;         // ISP/IMI
}

/// GUSB2PHYCFG0 寄存器位定义
pub mod gusb2phycfg0 {
    pub const PHYSEL: u32 = 1 << 0;          // PHY 选择
    pub const SUSPENDUSB20: u32 = 1 << 6;    // USB2.0 挂起
    pub const ENBLSLPM: u32 = 1 << 8;        // 使能 LSLPM
    pub const USB2PHY_RESUME: u32 = 1 << 11; // USB2 PHY 恢复
    pub const TOUTCAL_SHIFT: u32 = 20;       // 超时校准位偏移
    pub const TOUTCAL_MASK: u32 = 0x7 << 20; // 超时校准掩码
}

/// USB 传输类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsbTransferType {
    Control = 0,    // 控制传输
    Isochronous,   // 等时传输
    Bulk,          // 批量传输
    Interrupt,     // 中断传输
}

/// USB 设备速度
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsbSpeed {
    Unknown = 0,
    LowSpeed,      // USB 1.0 Low Speed (1.5 Mbps)
    FullSpeed,     // USB 1.0 Full Speed (12 Mbps)
    HighSpeed,     // USB 2.0 High Speed (480 Mbps)
    SuperSpeed,    // USB 3.0 Super Speed (5 Gbps)
}

/// USB 操作结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsbResult {
    Ok,
    Timeout,
    Error,
    NotSupported,
    NoDevice,
}

