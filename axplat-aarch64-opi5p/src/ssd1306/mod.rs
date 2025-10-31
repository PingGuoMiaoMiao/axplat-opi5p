#![doc = "SSD1306 OLED 显示屏驱动（I2C 接口）"]

use crate::i2c_rk3588::{RK3588I2c, SpeedMode, I2cResult};

pub mod regs;
pub use regs::{DisplaySize, SSD1306_I2C_ADDR};
use regs::cmd;

/// SSD1306 OLED 显示屏驱动
pub struct Ssd1306 {
    i2c: RK3588I2c,
    i2c_addr: u8,
    size: DisplaySize,
    buffer: [u8; 1024], // 128x64 = 1024 字节，128x32 = 512 字节（使用最大缓冲区）
}

impl Ssd1306 {
    /// 创建新的 SSD1306 实例
    ///
    /// # 参数
    /// - `i2c`: I2C 控制器实例
    /// - `i2c_addr`: I2C 设备地址（通常是 0x3C 或 0x3D）
    /// - `size`: 显示屏尺寸
    ///
    /// # 示例
    /// ```
    /// let i2c = RK3588I2c::new(0xffff_0000_feaa_0000); // I2C2
    /// let mut oled = Ssd1306::new(i2c, 0x3C, DisplaySize::Size128x64);
    /// ```
    pub fn new(i2c: RK3588I2c, i2c_addr: u8, size: DisplaySize) -> Self {
        Self {
            i2c,
            i2c_addr,
            size,
            buffer: [0; 1024],
        }
    }

    /// 初始化 SSD1306 显示屏
    ///
    /// # 返回值
    /// - `Ok(())`: 初始化成功
    /// - `Err(I2cResult)`: I2C 通信错误
    pub fn init(&mut self) -> Result<(), I2cResult> {
        // 初始化 I2C 控制器
        self.i2c.init(SpeedMode::Fast, self.i2c_addr);

        // 发送初始化命令序列
        self.send_command(cmd::DISPLAY_OFF)?;

        // 设置时钟分频和振荡器频率
        self.send_command(cmd::SET_CLOCK_DIV)?;
        self.send_command(0x80)?; // 推荐值

        // 设置多路复用率
        self.send_command(cmd::SET_MULTIPLEX)?;
        let mux = match self.size {
            DisplaySize::Size128x64 => cmd::MUX_64,
            DisplaySize::Size128x32 => cmd::MUX_32,
        };
        self.send_command(mux)?;

        // 设置显示偏移
        self.send_command(cmd::SET_DISPLAY_OFFSET)?;
        self.send_command(0x00)?; // 无偏移

        // 设置显示起始行
        self.send_command(cmd::SET_DISPLAY_START_LINE | 0x00)?;

        // 使能电荷泵
        self.send_command(cmd::CHARGE_PUMP)?;
        self.send_command(cmd::CHARGE_PUMP_ENABLE)?;

        // 设置内存地址模式（水平模式）
        self.send_command(cmd::SET_MEMORY_ADDR_MODE)?;
        self.send_command(cmd::HORIZONTAL_ADDR_MODE)?;

        // 设置段重映射
        self.send_command(cmd::SET_SEGMENT_REMAP_127)?;

        // 设置 COM 扫描方向
        self.send_command(cmd::COM_SCAN_REMAP)?;

        // 设置 COM 引脚配置
        self.send_command(cmd::SET_COM_PINS)?;
        let com_pins = match self.size {
            DisplaySize::Size128x64 => cmd::COM_PINS_ALT,
            DisplaySize::Size128x32 => cmd::COM_PINS_SEQ,
        };
        self.send_command(com_pins)?;

        // 设置对比度
        self.send_command(cmd::SET_CONTRAST)?;
        self.send_command(0x8F)?; // 中等对比度

        // 设置预充电周期
        self.send_command(cmd::SET_PRECHARGE)?;
        self.send_command(0xF1)?; // 推荐值

        // 设置 VCOMH 电压
        self.send_command(cmd::SET_VCOMH)?;
        self.send_command(cmd::VCOMH_083)?;

        // 正常显示（非反色）
        self.send_command(cmd::NORMAL_DISPLAY)?;

        // 显示全屏点亮（用于测试）
        // self.send_command(cmd::DISPLAY_ALL_ON)?;

        // 清除显示缓冲区
        self.clear();

        // 更新显示
        self.update()?;

        // 开启显示
        self.send_command(cmd::DISPLAY_ON)?;

        log::info!("[OLED] SSD1306 初始化完成（尺寸: {}x{}）", 
                   self.size.width(), self.size.height());

        Ok(())
    }

    /// 发送命令
    fn send_command(&self, cmd: u8) -> Result<(), I2cResult> {
        let cmd_bytes = [0x00, cmd]; // 0x00 = 命令模式
        let result = self.i2c.write(&cmd_bytes);
        if result == I2cResult::Ok {
            Ok(())
        } else {
            Err(result)
        }
    }

    /// 发送多个命令
    fn send_commands(&self, cmds: &[u8]) -> Result<(), I2cResult> {
        for &cmd in cmds {
            self.send_command(cmd)?;
        }
        Ok(())
    }

    /// 发送数据
    fn send_data(&self, data: &[u8]) -> Result<(), I2cResult> {
        let mut buffer = [0u8; 129]; // 最大 128 字节数据 + 1 字节控制
        buffer[0] = 0x40; // 0x40 = 数据模式
        
        let len = data.len().min(128);
        buffer[1..=len].copy_from_slice(&data[..len]);
        
        let result = self.i2c.write(&buffer[..=len]);
        if result == I2cResult::Ok {
            Ok(())
        } else {
            Err(result)
        }
    }

    /// 清除显示缓冲区
    pub fn clear(&mut self) {
        let buffer_size = (self.size.width() as usize) * (self.size.height() as usize / 8);
        for i in 0..buffer_size {
            self.buffer[i] = 0;
        }
    }

    /// 设置像素（不立即更新显示）
    ///
    /// # 参数
    /// - `x`: X 坐标（0-127）
    /// - `y`: Y 坐标（0-63 或 0-31）
    /// - `on`: true = 点亮，false = 熄灭
    pub fn set_pixel(&mut self, x: u8, y: u8, on: bool) {
        if x >= self.size.width() || y >= self.size.height() {
            return;
        }

        let page = y / 8;
        let bit = y % 8;
        let index = (page as usize * self.size.width() as usize) + (x as usize);

        if on {
            self.buffer[index] |= 1 << bit;
        } else {
            self.buffer[index] &= !(1 << bit);
        }
    }

    /// 绘制矩形（不立即更新显示）
    ///
    /// # 参数
    /// - `x`: 起始 X 坐标
    /// - `y`: 起始 Y 坐标
    /// - `w`: 宽度
    /// - `h`: 高度
    /// - `on`: true = 填充，false = 清除
    pub fn draw_rect(&mut self, x: u8, y: u8, w: u8, h: u8, on: bool) {
        for dy in 0..h {
            for dx in 0..w {
                if x + dx < self.size.width() && y + dy < self.size.height() {
                    self.set_pixel(x + dx, y + dy, on);
                }
            }
        }
    }

    /// 绘制水平线（不立即更新显示）
    pub fn draw_hline(&mut self, x: u8, y: u8, len: u8, on: bool) {
        for i in 0..len {
            if x + i < self.size.width() {
                self.set_pixel(x + i, y, on);
            }
        }
    }

    /// 绘制垂直线（不立即更新显示）
    pub fn draw_vline(&mut self, x: u8, y: u8, len: u8, on: bool) {
        for i in 0..len {
            if y + i < self.size.height() {
                self.set_pixel(x, y + i, on);
            }
        }
    }

    /// 更新显示（将缓冲区内容发送到显示屏）
    ///
    /// # 返回值
    /// - `Ok(())`: 更新成功
    /// - `Err(I2cResult)`: I2C 通信错误
    pub fn update(&self) -> Result<(), I2cResult> {
        // 设置列地址范围（0-127）
        self.send_command(cmd::SET_COLUMN_ADDR)?;
        self.send_command(0)?;
        self.send_command(self.size.width() - 1)?;

        // 设置页地址范围
        self.send_command(cmd::SET_PAGE_ADDR)?;
        self.send_command(0)?;
        self.send_command(self.size.pages() - 1)?;

        // 发送整个缓冲区
        let buffer_size = (self.size.width() as usize) * (self.size.height() as usize / 8);
        self.send_data(&self.buffer[..buffer_size])
    }

    /// 测试显示（全屏点亮）
    ///
    /// # 返回值
    /// - `Ok(())`: 测试成功
    /// - `Err(I2cResult)`: I2C 通信错误
    pub fn test(&self) -> Result<(), I2cResult> {
        self.send_command(cmd::DISPLAY_ALL_ON)?;
        Ok(())
    }

    /// 关闭显示
    ///
    /// # 返回值
    /// - `Ok(())`: 关闭成功
    /// - `Err(I2cResult)`: I2C 通信错误
    pub fn off(&self) -> Result<(), I2cResult> {
        self.send_command(cmd::DISPLAY_OFF)
    }

    /// 开启显示
    ///
    /// # 返回值
    /// - `Ok(())`: 开启成功
    /// - `Err(I2cResult)`: I2C 通信错误
    pub fn on(&self) -> Result<(), I2cResult> {
        self.send_command(cmd::DISPLAY_ON)
    }

    /// 设置对比度
    ///
    /// # 参数
    /// - `contrast`: 对比度值（0-255）
    ///
    /// # 返回值
    /// - `Ok(())`: 设置成功
    /// - `Err(I2cResult)`: I2C 通信错误
    pub fn set_contrast(&self, contrast: u8) -> Result<(), I2cResult> {
        self.send_command(cmd::SET_CONTRAST)?;
        self.send_command(contrast)
    }
}
