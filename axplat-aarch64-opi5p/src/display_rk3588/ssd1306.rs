//! SSD1306 OLED 显示驱动（支持 I2C 和 SPI 接口）

use super::{DisplayDriver, DisplayError, DisplaySize};
use crate::i2c_rk3588::{RK3588I2c, SpeedMode, I2cResult};

/// SSD1306 I2C 地址
pub const SSD1306_I2C_ADDR: u8 = 0x3C; // 通常为 0x3C 或 0x3D

/// SSD1306 命令
mod command {
    pub const SET_CONTRAST: u8 = 0x81;
    pub const DISPLAY_ALL_ON_RESUME: u8 = 0xA4;
    pub const DISPLAY_ALL_ON: u8 = 0xA5;
    pub const NORMAL_DISPLAY: u8 = 0xA6;
    pub const INVERT_DISPLAY: u8 = 0xA7;
    pub const DISPLAY_OFF: u8 = 0xAE;
    pub const DISPLAY_ON: u8 = 0xAF;
    pub const SET_DISPLAY_OFFSET: u8 = 0xD3;
    pub const SET_COMPINS: u8 = 0xDA;
    pub const SET_VCOM_DETECT: u8 = 0xDB;
    pub const SET_DISPLAY_CLOCK_DIV: u8 = 0xD5;
    pub const SET_PRECHARGE: u8 = 0xD9;
    pub const SET_MULTIPLEX: u8 = 0xA8;
    pub const SET_LOW_COLUMN: u8 = 0x00;
    pub const SET_HIGH_COLUMN: u8 = 0x10;
    pub const SET_START_LINE: u8 = 0x40;
    pub const MEMORY_MODE: u8 = 0x20;
    pub const COLUMN_ADDR: u8 = 0x21;
    pub const PAGE_ADDR: u8 = 0x22;
    pub const COM_SCAN_INC: u8 = 0xC0;
    pub const COM_SCAN_DEC: u8 = 0xC8;
    pub const SEG_REMAP: u8 = 0xA0;
    pub const CHARGE_PUMP: u8 = 0x8D;
    pub const EXTERNAL_VCC: u8 = 0x01;
    pub const SWITCH_CAP_VCC: u8 = 0x02;
    pub const ACTIVATE_SCROLL: u8 = 0x2F;
    pub const DEACTIVATE_SCROLL: u8 = 0x2E;
    pub const SET_VERTICAL_SCROLL_AREA: u8 = 0xA3;
}

/// SSD1306 控制字节
const COMMAND_MODE: u8 = 0x00;
const DATA_MODE: u8 = 0x40;

/// SSD1306 OLED 显示驱动（I2C 接口）
pub struct Ssd1306I2c {
    i2c: RK3588I2c,
    buffer: [u8; 1024], // 128x64 / 8 = 1024 字节
    width: u8,
    height: u8,
    initialized: bool,
}

impl Ssd1306I2c {
    /// 创建新的 SSD1306 驱动实例
    ///
    /// # 参数
    /// - `i2c`: I2C 控制器实例
    /// - `size`: 显示尺寸
    ///
    /// # 示例
    /// ```
    /// let i2c = RK3588I2c::new(0xffff_0000_feaa_0000); // I2C2
    /// let display = Ssd1306I2c::new(i2c, DisplaySize::Size128x64);
    /// ```
    pub fn new(i2c: RK3588I2c, size: DisplaySize) -> Self {
        let (width, height) = match size {
            DisplaySize::Size128x64 => (128, 64),
            DisplaySize::Size128x32 => (128, 32),
        };
        
        Self {
            i2c,
            buffer: [0; 1024],
            width,
            height,
            initialized: false,
        }
    }

    /// 发送命令
    fn send_command(&self, cmd: u8) -> Result<(), DisplayError> {
        let cmd_data = [COMMAND_MODE, cmd];
        match self.i2c.write(&cmd_data) {
            I2cResult::Ok => Ok(()),
            e => {
                log::warn!("[SSD1306] 发送命令失败: {:?}", e);
                Err(DisplayError::CommunicationError)
            }
        }
    }

    /// 发送数据
    fn send_data(&self, data: &[u8]) -> Result<(), DisplayError> {
        // I2C 写入格式：控制字节 + 数据
        // 对于大数据包，需要分块发送
        const MAX_CHUNK: usize = 32; // I2C 通常限制为 32 字节
        
        for chunk in data.chunks(MAX_CHUNK) {
            let mut buffer = [0u8; 33];
            buffer[0] = DATA_MODE;
            buffer[1..chunk.len() + 1].copy_from_slice(chunk);
            
            match self.i2c.write(&buffer[..chunk.len() + 1]) {
                I2cResult::Ok => {},
                _ => return Err(DisplayError::CommunicationError),
            }
        }
        
        Ok(())
    }

    /// 初始化 SSD1306
    fn init_ssd1306(&mut self) -> Result<(), DisplayError> {
        // 初始化 I2C（如果未初始化）
        self.i2c.init(SpeedMode::Fast, SSD1306_I2C_ADDR);

        // 初始化序列（基于 SSD1306 标准初始化流程）
        self.send_command(command::DISPLAY_OFF)?;
        
        // 设置显示时钟分频和振荡器频率
        self.send_command(command::SET_DISPLAY_CLOCK_DIV)?;
        self.send_command(0x80)?; // 建议值
        
        // 设置多路复用
        self.send_command(command::SET_MULTIPLEX)?;
        self.send_command(self.height - 1)?;
        
        // 设置显示偏移
        self.send_command(command::SET_DISPLAY_OFFSET)?;
        self.send_command(0x00)?;
        
        // 设置起始行
        self.send_command(command::SET_START_LINE | 0x0)?;
        
        // 启用电荷泵
        self.send_command(command::CHARGE_PUMP)?;
        self.send_command(0x14)?; // 启用电荷泵
        
        // 内存地址模式（水平地址模式）
        self.send_command(command::MEMORY_MODE)?;
        self.send_command(0x00)?; // 水平地址模式
        
        // 段重映射（0xA0 或 0xA1）
        self.send_command(command::SEG_REMAP | 0x1)?; // 反转
        
        // COM 扫描方向
        self.send_command(command::COM_SCAN_DEC)?;
        
        // 设置 COM 引脚配置
        self.send_command(command::SET_COMPINS)?;
        if self.height == 64 {
            self.send_command(0x12)?; // 128x64
        } else {
            self.send_command(0x02)?; // 128x32
        }
        
        // 设置对比度
        self.send_command(command::SET_CONTRAST)?;
        self.send_command(0xCF)?; // 默认对比度
        
        // 设置预充电周期
        self.send_command(command::SET_PRECHARGE)?;
        self.send_command(0xF1)?;
        
        // 设置 VCOMH 反压电平
        self.send_command(command::SET_VCOM_DETECT)?;
        self.send_command(0x40)?;
        
        // 显示正常（非反色）
        self.send_command(command::NORMAL_DISPLAY)?;
        
        // 激活滚动
        self.send_command(command::DEACTIVATE_SCROLL)?;
        
        // 显示开启
        self.send_command(command::DISPLAY_ON)?;

        self.initialized = true;
        Ok(())
    }

    /// 设置列地址范围
    fn set_column_range(&self, start: u8, end: u8) -> Result<(), DisplayError> {
        self.send_command(command::COLUMN_ADDR)?;
        self.send_command(start)?;
        self.send_command(end)?;
        Ok(())
    }

    /// 设置页地址范围
    fn set_page_range(&self, start: u8, end: u8) -> Result<(), DisplayError> {
        self.send_command(command::PAGE_ADDR)?;
        self.send_command(start)?;
        self.send_command(end)?;
        Ok(())
    }
}

impl DisplayDriver for Ssd1306I2c {
    fn init(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            self.init_ssd1306()?;
        }
        Ok(())
    }

    fn clear(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }
        
        // 清空缓冲区
        self.buffer.fill(0);
        
        // 更新显示
        self.update()
    }

    fn update(&mut self) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        let pages = (self.height / 8) as u8;
        
        for page in 0..pages {
            // 设置列和页地址
            self.set_column_range(0, self.width - 1)?;
            self.set_page_range(page, page)?;
            
            // 发送该页的数据（128 字节）
            let start = (page as usize) * (self.width as usize);
            let end = start + (self.width as usize);
            self.send_data(&self.buffer[start..end])?;
        }
        
        Ok(())
    }

    fn set_pixel(&mut self, x: u8, y: u8, color: bool) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }
        
        if x >= self.width || y >= self.height {
            return Err(DisplayError::InvalidParameter);
        }

        let page = y / 8;
        let bit = y % 8;
        let index = (page as usize) * (self.width as usize) + (x as usize);

        if color {
            self.buffer[index] |= 1 << bit;
        } else {
            self.buffer[index] &= !(1 << bit);
        }

        Ok(())
    }

    fn draw_string(&mut self, x: u8, y: u8, text: &str) -> Result<(), DisplayError> {
        if !self.initialized {
            return Err(DisplayError::NotInitialized);
        }

        let mut current_x = x;
        
        for ch in text.bytes() {
            if current_x + 8 > self.width {
                break; // 超出屏幕宽度
            }
            
            // 绘制字符（使用简化的 6x8 字体）
            self.draw_char_impl(current_x, y, ch)?;
            current_x += 7; // 字符间距（6 像素字符 + 1 像素间距）
        }

        Ok(())
    }
}

impl Ssd1306I2c {
    /// 绘制单个字符（简化版 6x8 字体）
    fn draw_char_impl(&mut self, x: u8, y: u8, ch: u8) -> Result<(), DisplayError> {
        if ch == b' ' {
            return Ok(()); // 空格不绘制
        }
        
        // 简化的 6x8 字体数据（只包含常见字符）
        let font_data = get_char_font(ch);
        
        for row in 0..8u8 {
            let row_data = font_data[row as usize];
            for col in 0..6u8 {
                let bit = (row_data >> (5 - col)) & 0x01;
                if bit != 0 {
                    self.set_pixel(x + col, y + row, true)?;
                }
            }
        }
        
        Ok(())
    }
}

/// 获取字符的字体数据（6x8 简化字体）
fn get_char_font(ch: u8) -> [u8; 8] {
    match ch {
        b'0'..=b'9' => {
            let digit = (ch - b'0') as usize;
            SIMPLE_FONT_6X8_DIGITS[digit]
        }
        b'A'..=b'Z' => {
            let letter = (ch - b'A') as usize;
            if letter < SIMPLE_FONT_6X8_LETTERS.len() {
                SIMPLE_FONT_6X8_LETTERS[letter]
            } else {
                [0; 8]
            }
        }
        b'a'..=b'z' => {
            let letter = (ch - b'a') as usize;
            if letter < SIMPLE_FONT_6X8_LETTERS.len() {
                SIMPLE_FONT_6X8_LETTERS[letter]
            } else {
                [0; 8]
            }
        }
        b':' => [0x00, 0x24, 0x24, 0x00, 0x00, 0x24, 0x24, 0x00],
        b'!' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x00, 0x10, 0x00],
        b'?' => [0x38, 0x44, 0x04, 0x08, 0x10, 0x00, 0x10, 0x00],
        b'.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x00],
        _ => [0; 8], // 未知字符不显示
    }
}

/// 简化的 6x8 数字字体数据（每个字符 8 行，每行 6 位）
const SIMPLE_FONT_6X8_DIGITS: [[u8; 8]; 10] = [
    [0x3E, 0x51, 0x49, 0x45, 0x3E, 0x00, 0x00, 0x00], // 0
    [0x00, 0x42, 0x7F, 0x40, 0x00, 0x00, 0x00, 0x00], // 1
    [0x42, 0x61, 0x51, 0x49, 0x46, 0x00, 0x00, 0x00], // 2
    [0x21, 0x41, 0x45, 0x4B, 0x31, 0x00, 0x00, 0x00], // 3
    [0x18, 0x14, 0x12, 0x7F, 0x10, 0x00, 0x00, 0x00], // 4
    [0x27, 0x45, 0x45, 0x45, 0x39, 0x00, 0x00, 0x00], // 5
    [0x3C, 0x4A, 0x49, 0x49, 0x30, 0x00, 0x00, 0x00], // 6
    [0x01, 0x71, 0x09, 0x05, 0x03, 0x00, 0x00, 0x00], // 7
    [0x36, 0x49, 0x49, 0x49, 0x36, 0x00, 0x00, 0x00], // 8
    [0x06, 0x49, 0x49, 0x29, 0x1E, 0x00, 0x00, 0x00], // 9
];

/// 简化的 6x8 字母字体数据（A-Z，每个字符 8 行）
const SIMPLE_FONT_6X8_LETTERS: [[u8; 8]; 26] = [
    [0x7C, 0x12, 0x11, 0x12, 0x7C, 0x00, 0x00, 0x00], // A
    [0x7F, 0x49, 0x49, 0x49, 0x36, 0x00, 0x00, 0x00], // B
    [0x3E, 0x41, 0x41, 0x41, 0x22, 0x00, 0x00, 0x00], // C
    [0x7F, 0x41, 0x41, 0x22, 0x1C, 0x00, 0x00, 0x00], // D
    [0x7F, 0x49, 0x49, 0x49, 0x41, 0x00, 0x00, 0x00], // E
    [0x7F, 0x09, 0x09, 0x09, 0x01, 0x00, 0x00, 0x00], // F
    [0x3E, 0x41, 0x49, 0x49, 0x7A, 0x00, 0x00, 0x00], // G
    [0x7F, 0x08, 0x08, 0x08, 0x7F, 0x00, 0x00, 0x00], // H
    [0x00, 0x41, 0x7F, 0x41, 0x00, 0x00, 0x00, 0x00], // I
    [0x20, 0x40, 0x41, 0x3F, 0x01, 0x00, 0x00, 0x00], // J
    [0x7F, 0x08, 0x14, 0x22, 0x41, 0x00, 0x00, 0x00], // K
    [0x7F, 0x40, 0x40, 0x40, 0x40, 0x00, 0x00, 0x00], // L
    [0x7F, 0x02, 0x0C, 0x02, 0x7F, 0x00, 0x00, 0x00], // M
    [0x7F, 0x04, 0x08, 0x10, 0x7F, 0x00, 0x00, 0x00], // N
    [0x3E, 0x41, 0x41, 0x41, 0x3E, 0x00, 0x00, 0x00], // O
    [0x7F, 0x09, 0x09, 0x09, 0x06, 0x00, 0x00, 0x00], // P
    [0x3E, 0x41, 0x51, 0x21, 0x5E, 0x00, 0x00, 0x00], // Q
    [0x7F, 0x09, 0x19, 0x29, 0x46, 0x00, 0x00, 0x00], // R
    [0x46, 0x49, 0x49, 0x49, 0x31, 0x00, 0x00, 0x00], // S
    [0x01, 0x01, 0x7F, 0x01, 0x01, 0x00, 0x00, 0x00], // T
    [0x3F, 0x40, 0x40, 0x40, 0x3F, 0x00, 0x00, 0x00], // U
    [0x1F, 0x20, 0x40, 0x20, 0x1F, 0x00, 0x00, 0x00], // V
    [0x3F, 0x40, 0x38, 0x40, 0x3F, 0x00, 0x00, 0x00], // W
    [0x63, 0x14, 0x08, 0x14, 0x63, 0x00, 0x00, 0x00], // X
    [0x07, 0x08, 0x70, 0x08, 0x07, 0x00, 0x00, 0x00], // Y
    [0x61, 0x51, 0x49, 0x45, 0x43, 0x00, 0x00, 0x00], // Z
];

