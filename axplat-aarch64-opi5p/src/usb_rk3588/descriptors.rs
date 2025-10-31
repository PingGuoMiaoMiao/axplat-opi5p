//! USB 描述符定义（用于设备枚举）

/// USB 设备描述符（标准 18 字节）
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct UsbDeviceDescriptor {
    pub b_length: u8,              // 描述符长度 (0x12)
    pub b_descriptor_type: u8,     // 描述符类型 (0x01 = Device)
    pub bcd_usb: u16,              // USB 版本号 (BCD 格式，如 0x0200 = USB 2.0)
    pub b_device_class: u8,        // 设备类别码
    pub b_device_sub_class: u8,    // 设备子类别码
    pub b_device_protocol: u8,     // 设备协议码
    pub b_max_packet_size0: u8,    // 端点 0 最大数据包大小
    pub id_vendor: u16,            // 厂商 ID (VID)
    pub id_product: u16,           // 产品 ID (PID)
    pub bcd_device: u16,           // 设备版本号 (BCD 格式)
    pub i_manufacturer: u8,        // 制造商字符串索引
    pub i_product: u8,            // 产品字符串索引
    pub i_serial_number: u8,      // 序列号字符串索引
    pub b_num_configurations: u8, // 配置数量
}

impl UsbDeviceDescriptor {
    /// 从字节数组解析设备描述符
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 18 {
            return None;
        }

        Some(UsbDeviceDescriptor {
            b_length: data[0],
            b_descriptor_type: data[1],
            bcd_usb: (data[2] as u16) | ((data[3] as u16) << 8),
            b_device_class: data[4],
            b_device_sub_class: data[5],
            b_device_protocol: data[6],
            b_max_packet_size0: data[7],
            id_vendor: (data[8] as u16) | ((data[9] as u16) << 8),
            id_product: (data[10] as u16) | ((data[11] as u16) << 8),
            bcd_device: (data[12] as u16) | ((data[13] as u16) << 8),
            i_manufacturer: data[14],
            i_product: data[15],
            i_serial_number: data[16],
            b_num_configurations: data[17],
        })
    }

    /// 检查是否为 UVC 设备（USB Video Class）
    pub fn is_uvc_device(&self) -> bool {
        // UVC 设备的设备类别码是 0x0E (Video/VideoControl)
        // 或者接口描述符中可能有 Video 接口
        self.b_device_class == 0x0E
    }
}

/// USB 配置描述符（标准 9 字节）
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct UsbConfigDescriptor {
    pub b_length: u8,              // 描述符长度 (0x09)
    pub b_descriptor_type: u8,     // 描述符类型 (0x02 = Configuration)
    pub w_total_length: u16,       // 总长度（包括所有接口和端点）
    pub b_num_interfaces: u8,      // 接口数量
    pub b_configuration_value: u8, // 配置值
    pub i_configuration: u8,       // 配置字符串索引
    pub bm_attributes: u8,         // 配置属性
    pub b_max_power: u8,           // 最大功耗（单位：2mA）
}

impl UsbConfigDescriptor {
    /// 从字节数组解析配置描述符
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 9 {
            return None;
        }

        Some(UsbConfigDescriptor {
            b_length: data[0],
            b_descriptor_type: data[1],
            w_total_length: (data[2] as u16) | ((data[3] as u16) << 8),
            b_num_interfaces: data[4],
            b_configuration_value: data[5],
            i_configuration: data[6],
            bm_attributes: data[7],
            b_max_power: data[8],
        })
    }
}

/// USB 接口描述符（标准 9 字节）
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct UsbInterfaceDescriptor {
    pub b_length: u8,              // 描述符长度 (0x09)
    pub b_descriptor_type: u8,     // 描述符类型 (0x04 = Interface)
    pub b_interface_number: u8,     // 接口编号
    pub b_alternate_setting: u8,   // 备用设置
    pub b_num_endpoints: u8,       // 端点数量
    pub b_interface_class: u8,     // 接口类别码
    pub b_interface_sub_class: u8, // 接口子类别码
    pub b_interface_protocol: u8,   // 接口协议码
    pub i_interface: u8,           // 接口字符串索引
}

impl UsbInterfaceDescriptor {
    /// 从字节数组解析接口描述符
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 9 {
            return None;
        }

        Some(UsbInterfaceDescriptor {
            b_length: data[0],
            b_descriptor_type: data[1],
            b_interface_number: data[2],
            b_alternate_setting: data[3],
            b_num_endpoints: data[4],
            b_interface_class: data[5],
            b_interface_sub_class: data[6],
            b_interface_protocol: data[7],
            i_interface: data[8],
        })
    }

    /// 检查是否为 UVC 接口
    pub fn is_uvc_interface(&self) -> bool {
        // UVC 接口的类别码是 0x0E (Video)
        self.b_interface_class == 0x0E
    }
}

/// USB 端点描述符（标准 7 字节）
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct UsbEndpointDescriptor {
    pub b_length: u8,              // 描述符长度 (0x07)
    pub b_descriptor_type: u8,     // 描述符类型 (0x05 = Endpoint)
    pub b_endpoint_address: u8,    // 端点地址（方向位 + 端点号）
    pub bm_attributes: u8,         // 端点属性（传输类型等）
    pub w_max_packet_size: u16,    // 最大数据包大小
    pub b_interval: u8,            // 轮询间隔
}

impl UsbEndpointDescriptor {
    /// 从字节数组解析端点描述符
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 7 {
            return None;
        }

        Some(UsbEndpointDescriptor {
            b_length: data[0],
            b_descriptor_type: data[1],
            b_endpoint_address: data[2],
            bm_attributes: data[3],
            w_max_packet_size: (data[4] as u16) | ((data[5] as u16) << 8),
            b_interval: data[6],
        })
    }

    /// 获取端点方向（IN = 1, OUT = 0）
    pub fn direction(&self) -> u8 {
        (self.b_endpoint_address >> 7) & 0x01
    }

    /// 获取端点号
    pub fn endpoint_number(&self) -> u8 {
        self.b_endpoint_address & 0x0F
    }

    /// 获取传输类型
    pub fn transfer_type(&self) -> u8 {
        self.bm_attributes & 0x03
    }
}

/// USB 描述符类型
pub mod descriptor_type {
    pub const DEVICE: u8 = 0x01;
    pub const CONFIGURATION: u8 = 0x02;
    pub const STRING: u8 = 0x03;
    pub const INTERFACE: u8 = 0x04;
    pub const ENDPOINT: u8 = 0x05;
    pub const DEVICE_QUALIFIER: u8 = 0x06;
    pub const OTHER_SPEED_CONFIGURATION: u8 = 0x07;
    pub const INTERFACE_POWER: u8 = 0x08;
    pub const VIDEO_CONTROL: u8 = 0x24;  // UVC Video Control
    pub const VIDEO_STREAMING: u8 = 0x25; // UVC Video Streaming
}

/// USB 设备类别码
pub mod device_class {
    pub const PER_INTERFACE: u8 = 0x00;  // 每个接口定义自己的类别
    pub const AUDIO: u8 = 0x01;
    pub const COMM: u8 = 0x02;
    pub const HID: u8 = 0x03;
    pub const PHYSICAL: u8 = 0x05;
    pub const IMAGE: u8 = 0x06;
    pub const PRINTER: u8 = 0x07;
    pub const MASS_STORAGE: u8 = 0x08;
    pub const HUB: u8 = 0x09;
    pub const VIDEO: u8 = 0x0E;  // USB Video Class (UVC)
    pub const PERSONAL_HEALTHCARE: u8 = 0x0F;
    pub const AUDIO_VIDEO: u8 = 0x10;
}

