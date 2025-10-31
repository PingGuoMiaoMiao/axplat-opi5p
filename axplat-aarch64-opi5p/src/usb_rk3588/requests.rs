//! USB 标准请求定义

/// USB 标准请求类型（bmRequestType）
pub mod request_type {
    /// 请求类型方向位
    pub const DIRECTION_MASK: u8 = 0x80;
    pub const HOST_TO_DEVICE: u8 = 0x00;  // 主机到设备
    pub const DEVICE_TO_HOST: u8 = 0x80;  // 设备到主机
    
    /// 请求类型位
    pub const TYPE_MASK: u8 = 0x60;
    pub const TYPE_STANDARD: u8 = 0x00;   // 标准请求
    pub const TYPE_CLASS: u8 = 0x20;      // 类别请求
    pub const TYPE_VENDOR: u8 = 0x40;     // 厂商请求
    
    /// 接收者位
    pub const RECIPIENT_MASK: u8 = 0x1F;
    pub const RECIPIENT_DEVICE: u8 = 0x00;      // 设备
    pub const RECIPIENT_INTERFACE: u8 = 0x01;   // 接口
    pub const RECIPIENT_ENDPOINT: u8 = 0x02;    // 端点
    pub const RECIPIENT_OTHER: u8 = 0x03;       // 其他
}

/// USB 标准请求代码（bRequest）
pub mod request_code {
    pub const GET_STATUS: u8 = 0x00;
    pub const CLEAR_FEATURE: u8 = 0x01;
    pub const SET_FEATURE: u8 = 0x03;
    pub const SET_ADDRESS: u8 = 0x05;
    pub const GET_DESCRIPTOR: u8 = 0x06;
    pub const SET_DESCRIPTOR: u8 = 0x07;
    pub const GET_CONFIGURATION: u8 = 0x08;
    pub const SET_CONFIGURATION: u8 = 0x09;
    pub const GET_INTERFACE: u8 = 0x0A;
    pub const SET_INTERFACE: u8 = 0x0B;
    pub const SYNCH_FRAME: u8 = 0x0C;
}

/// USB 请求数据包（8 字节）
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct UsbRequest {
    pub bm_request_type: u8,  // 请求类型
    pub b_request: u8,        // 请求代码
    pub w_value: u16,        // 请求值
    pub w_index: u16,        // 请求索引
    pub w_length: u16,       // 数据长度
}

impl UsbRequest {
    /// 创建 GET_DESCRIPTOR 请求
    pub fn get_descriptor(descriptor_type: u8, descriptor_index: u8, length: u16) -> Self {
        Self {
            bm_request_type: request_type::DEVICE_TO_HOST 
                | request_type::TYPE_STANDARD 
                | request_type::RECIPIENT_DEVICE,
            b_request: request_code::GET_DESCRIPTOR,
            w_value: ((descriptor_type as u16) << 8) | (descriptor_index as u16),
            w_index: 0,
            w_length: length,
        }
    }

    /// 创建 SET_ADDRESS 请求
    pub fn set_address(address: u8) -> Self {
        Self {
            bm_request_type: request_type::HOST_TO_DEVICE 
                | request_type::TYPE_STANDARD 
                | request_type::RECIPIENT_DEVICE,
            b_request: request_code::SET_ADDRESS,
            w_value: address as u16,
            w_index: 0,
            w_length: 0,
        }
    }

    /// 创建 SET_CONFIGURATION 请求
    pub fn set_configuration(config_value: u8) -> Self {
        Self {
            bm_request_type: request_type::HOST_TO_DEVICE 
                | request_type::TYPE_STANDARD 
                | request_type::RECIPIENT_DEVICE,
            b_request: request_code::SET_CONFIGURATION,
            w_value: config_value as u16,
            w_index: 0,
            w_length: 0,
        }
    }

    /// 转换为字节数组（用于传输）
    pub fn to_bytes(&self) -> [u8; 8] {
        [
            self.bm_request_type,
            self.b_request,
            (self.w_value & 0xFF) as u8,
            ((self.w_value >> 8) & 0xFF) as u8,
            (self.w_index & 0xFF) as u8,
            ((self.w_index >> 8) & 0xFF) as u8,
            (self.w_length & 0xFF) as u8,
            ((self.w_length >> 8) & 0xFF) as u8,
        ]
    }
}

use super::regs::UsbSpeed;

/// USB 设备信息（枚举后获得）
#[derive(Debug, Clone)]
pub struct UsbDeviceInfo {
    pub address: u8,              // 设备地址
    pub speed: UsbSpeed,          // 设备速度
    pub vid: u16,                 // 厂商 ID
    pub pid: u16,                 // 产品 ID
    pub device_class: u8,         // 设备类别码
    pub device_sub_class: u8,     // 设备子类别码
    pub device_protocol: u8,      // 设备协议码
    pub is_uvc: bool,             // 是否为 UVC 设备
}

