//! SSD1306 OLED 显示屏寄存器定义

/// SSD1306 I2C 地址
pub const SSD1306_I2C_ADDR: u8 = 0x3C;  // 标准地址（SA0=0）
pub const SSD1306_I2C_ADDR_ALT: u8 = 0x3D;  // 备用地址（SA0=1）

/// SSD1306 命令类型
pub const CMD_SINGLE: u8 = 0x80;      // 单字节命令
pub const CMD_STREAM: u8 = 0x00;      // 命令流开始
pub const DATA_SINGLE: u8 = 0xC0;     // 单字节数据
pub const DATA_STREAM: u8 = 0x40;     // 数据流开始

/// SSD1306 基础命令
pub mod cmd {
    // 基础命令
    pub const SET_CONTRAST: u8 = 0x81;          // 设置对比度（后跟 1 字节）
    pub const DISPLAY_ALL_ON_RESUME: u8 = 0xA4; // 恢复显示内容
    pub const DISPLAY_ALL_ON: u8 = 0xA5;       // 全屏点亮（用于测试）
    pub const NORMAL_DISPLAY: u8 = 0xA6;       // 正常显示（0=黑，1=白）
    pub const INVERT_DISPLAY: u8 = 0xA7;       // 反色显示
    pub const DISPLAY_OFF: u8 = 0xAE;          // 关闭显示
    pub const DISPLAY_ON: u8 = 0xAF;            // 开启显示
    
    // 滚动命令
    pub const DEACTIVATE_SCROLL: u8 = 0x2E;     // 停止滚动
    pub const ACTIVATE_SCROLL: u8 = 0x2F;       // 开始滚动
    
    // 地址设置
    pub const SET_MEMORY_ADDR_MODE: u8 = 0x20;  // 设置内存地址模式（后跟 1 字节）
    pub const HORIZONTAL_ADDR_MODE: u8 = 0x00;  // 水平地址模式
    pub const VERTICAL_ADDR_MODE: u8 = 0x01;    // 垂直地址模式
    pub const PAGE_ADDR_MODE: u8 = 0x02;        // 页地址模式
    
    // 列地址
    pub const SET_COLUMN_ADDR: u8 = 0x21;       // 设置列地址（后跟 2 字节：起始，结束）
    
    // 页地址
    pub const SET_PAGE_ADDR: u8 = 0x22;         // 设置页地址（后跟 2 字节：起始，结束）
    
    // 页面起始地址
    pub const SET_PAGE_START: u8 = 0xB0;        // 设置页面起始地址（0xB0-0xB7）
    
    // 显示起始行
    pub const SET_DISPLAY_START_LINE: u8 = 0x40; // 设置显示起始行（0x40-0x7F）
    
    // 段重映射
    pub const SET_SEGMENT_REMAP_0: u8 = 0xA0;   // 列地址 0 映射到 SEG0
    pub const SET_SEGMENT_REMAP_127: u8 = 0xA1; // 列地址 127 映射到 SEG0
    
    // 多路复用率
    pub const SET_MULTIPLEX: u8 = 0xA8;         // 设置多路复用率（后跟 1 字节，0-63）
    pub const MUX_64: u8 = 0x3F;                // 64 行（128x64）
    pub const MUX_32: u8 = 0x1F;                // 32 行（128x32）
    
    // COM 扫描方向
    pub const COM_SCAN_NORMAL: u8 = 0xC0;       // 正常扫描（COM0 到 COM63）
    pub const COM_SCAN_REMAP: u8 = 0xC8;        // 重映射扫描（COM63 到 COM0）
    
    // 显示偏移
    pub const SET_DISPLAY_OFFSET: u8 = 0xD3;    // 设置显示偏移（后跟 1 字节，0-63）
    
    // 时钟分频和振荡器频率
    pub const SET_CLOCK_DIV: u8 = 0xD5;         // 设置时钟分频（后跟 1 字节）
    pub const SET_PRECHARGE: u8 = 0xD9;         // 设置预充电周期（后跟 1 字节）
    
    // COM 引脚配置
    pub const SET_COM_PINS: u8 = 0xDA;          // 设置 COM 引脚配置（后跟 1 字节）
    pub const COM_PINS_SEQ: u8 = 0x02;          // 顺序 COM 引脚
    pub const COM_PINS_ALT: u8 = 0x12;          // 交替 COM 引脚
    pub const COM_PINS_DISABLE_LEFT_REMAP: u8 = 0x02;
    pub const COM_PINS_ENABLE_LEFT_REMAP: u8 = 0x22;
    
    // VCOMH 设置
    pub const SET_VCOMH: u8 = 0xDB;             // 设置 VCOMH 电压（后跟 1 字节）
    pub const VCOMH_065: u8 = 0x00;             // 0.65 * VCC
    pub const VCOMH_077: u8 = 0x20;             // 0.77 * VCC
    pub const VCOMH_083: u8 = 0x30;             // 0.83 * VCC（默认）
    
    // 电荷泵
    pub const CHARGE_PUMP: u8 = 0x8D;           // 电荷泵设置（后跟 1 字节）
    pub const CHARGE_PUMP_ENABLE: u8 = 0x14;    // 使能电荷泵
    pub const CHARGE_PUMP_DISABLE: u8 = 0x10;   // 禁用电荷泵
}

/// 显示屏尺寸
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplaySize {
    Size128x64,  // 128x64 像素
    Size128x32,  // 128x32 像素
}

impl DisplaySize {
    pub fn width(&self) -> u8 {
        match self {
            DisplaySize::Size128x64 => 128,
            DisplaySize::Size128x32 => 128,
        }
    }

    pub fn height(&self) -> u8 {
        match self {
            DisplaySize::Size128x64 => 64,
            DisplaySize::Size128x32 => 32,
        }
    }

    pub fn pages(&self) -> u8 {
        match self {
            DisplaySize::Size128x64 => 8,
            DisplaySize::Size128x32 => 4,
        }
    }
}
