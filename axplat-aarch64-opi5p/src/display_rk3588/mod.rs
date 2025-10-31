#![doc = "Display driver for small pin screens (SSD1306 OLED, etc.) on RK3588"]

pub mod ssd1306;

/// 显示驱动接口
pub trait DisplayDriver {
    /// 初始化屏幕
    fn init(&mut self) -> Result<(), DisplayError>;
    
    /// 清屏
    fn clear(&mut self) -> Result<(), DisplayError>;
    
    /// 更新显示（将缓冲区内容发送到屏幕）
    fn update(&mut self) -> Result<(), DisplayError>;
    
    /// 设置像素
    fn set_pixel(&mut self, x: u8, y: u8, color: bool) -> Result<(), DisplayError>;
    
    /// 显示字符串
    fn draw_string(&mut self, x: u8, y: u8, text: &str) -> Result<(), DisplayError>;
}

/// 显示错误
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayError {
    CommunicationError,
    Timeout,
    InvalidParameter,
    NotInitialized,
}

/// 显示模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    I2C,
    SPI,
}

/// 显示尺寸
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplaySize {
    Size128x64,  // 128x64 像素
    Size128x32,  // 128x32 像素
}

impl DisplayError {
    pub fn as_str(&self) -> &'static str {
        match self {
            DisplayError::CommunicationError => "通信错误",
            DisplayError::Timeout => "超时",
            DisplayError::InvalidParameter => "无效参数",
            DisplayError::NotInitialized => "未初始化",
        }
    }
}

