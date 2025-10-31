//! DWC3 主机模式寄存器定义和实现

use super::regs;

/// DWC3 主机模式寄存器偏移量
pub mod host_offset {
    pub const HCFG: usize = 0xC400;      // 主机配置寄存器
    pub const HFRMINTRVL: usize = 0xC404; // 主机帧间隔寄存器
    pub const HPTXFSIZ: usize = 0xC408;  // 主机周期性传输 FIFO 大小
    pub const HPRT0: usize = 0xC440;      // 主机端口控制和状态寄存器 0
}

/// HPRT0 寄存器位定义
pub mod hprt0 {
    pub const PRST: u32 = 1 << 0;         // 端口复位
    pub const PRT_CONNECT_STATUS: u32 = 1 << 1; // 端口连接状态
    pub const PRT_ENABLED: u32 = 1 << 2;  // 端口使能
    pub const PRT_OVER_CURRENT: u32 = 1 << 4; // 过流
    pub const PRT_RESUME: u32 = 1 << 6;   // 恢复
    pub const PRT_SUSPEND: u32 = 1 << 7;  // 挂起
    pub const PRT_SPEED_SHIFT: u32 = 9;    // 速度位偏移
    pub const PRT_SPEED_MASK: u32 = 0x7 << 9; // 速度掩码
    pub const PRT_TEST: u32 = 1 << 12;    // 测试
    pub const PRT_POWER: u32 = 1 << 14;   // 电源
}

/// 端口速度值
pub mod port_speed {
    pub const HIGH_SPEED: u32 = 0x0 << 9; // USB 2.0 高速
    pub const FULL_SPEED: u32 = 0x1 << 9;  // USB 2.0 全速
    pub const LOW_SPEED: u32 = 0x2 << 9;   // USB 1.0 低速
    pub const SUPER_SPEED: u32 = 0x3 << 9; // USB 3.0 超速
}

/// 读取主机端口状态
pub fn read_port_status(base_addr: usize) -> u32 {
    unsafe { core::ptr::read_volatile((base_addr + host_offset::HPRT0) as *const u32) }
}

/// 检查端口是否连接
pub fn is_port_connected(base_addr: usize) -> bool {
    let hprt0 = read_port_status(base_addr);
    (hprt0 & hprt0::PRT_CONNECT_STATUS) != 0
}

/// 获取端口速度
pub fn get_port_speed(base_addr: usize) -> super::regs::UsbSpeed {
    let hprt0 = read_port_status(base_addr);
    let speed_val = (hprt0 & hprt0::PRT_SPEED_MASK) >> hprt0::PRT_SPEED_SHIFT;
    
    match speed_val {
        0x0 => super::regs::UsbSpeed::HighSpeed,   // USB 2.0 High Speed
        0x1 => super::regs::UsbSpeed::FullSpeed,   // USB 2.0 Full Speed
        0x2 => super::regs::UsbSpeed::LowSpeed,    // USB 1.0 Low Speed
        0x3 => super::regs::UsbSpeed::SuperSpeed, // USB 3.0 Super Speed
        _ => super::regs::UsbSpeed::Unknown,
    }
}

/// 端口复位
pub fn port_reset(base_addr: usize) {
    let mut hprt0 = read_port_status(base_addr);
    hprt0 |= hprt0::PRST;
    unsafe { core::ptr::write_volatile((base_addr + host_offset::HPRT0) as *mut u32, hprt0) };
    
    // 等待复位完成（最多 50ms）
    let mut timeout = 50000;
    while timeout > 0 {
        hprt0 = read_port_status(base_addr);
        if (hprt0 & hprt0::PRST) == 0 {
            return;
        }
        core::hint::spin_loop();
        timeout -= 1;
    }
}

