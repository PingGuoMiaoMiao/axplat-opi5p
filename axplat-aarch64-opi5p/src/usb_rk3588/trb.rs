//! DWC3 传输请求块（TRB）定义和实现

/// TRB（Transfer Request Block）结构（16 字节）
/// DWC3 使用 TRB 来描述传输请求
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct Trb {
    pub buffer_ptr_low: u32,   // 缓冲区地址低 32 位
    pub buffer_ptr_high: u32,   // 缓冲区地址高 32 位
    pub size: u32,              // 传输大小和标志
    pub ctrl: u32,              // 控制和状态
}

impl Trb {
    /// 创建新的 TRB
    pub const fn new() -> Self {
        Self {
            buffer_ptr_low: 0,
            buffer_ptr_high: 0,
            size: 0,
            ctrl: 0,
        }
    }

    /// 设置缓冲区地址
    pub fn set_buffer(&mut self, addr: usize) {
        self.buffer_ptr_low = addr as u32;
        self.buffer_ptr_high = ((addr >> 32) & 0xFFFFFFFF) as u32;
    }

    /// 设置传输大小
    pub fn set_size(&mut self, size: u32, chain: bool) {
        // TRB_SIZE 位 0-16: 传输大小
        // TRB_SIZE_CHN_BIT (17): 链标志
        self.size = (size & 0x1FFFF) | (if chain { 1 << 17 } else { 0 });
    }

    /// 设置控制字段（用于控制传输）
    pub fn set_ctrl(&mut self, ctrl_type: TrbType, interrupt: bool) {
        // TRB_CTRL_TYPE: 位 1-5
        // TRB_CTRL_IOC: 位 5 (中断完成)
        // TRB_CTRL_CSP: 位 16 (短数据包)
        // TRB_CTRL_ISP_IMI: 位 17
        // TRB_CTRL_CHN: 位 4 (链)
        let mut ctrl = ((ctrl_type as u32) & 0x1F) << 1;
        if interrupt {
            ctrl |= 1 << 5; // IOC (中断完成)
        }
        self.ctrl = ctrl;
    }

    /// 标记为最后一个 TRB
    pub fn set_last(&mut self) {
        self.ctrl |= 1 << 4; // TRB_CTRL_CHN
    }
}

/// TRB 类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum TrbType {
    Normal = 1,              // 普通传输
    SetupStage = 2,           // 设置阶段（控制传输）
    DataStage = 3,            // 数据阶段（控制传输）
    StatusStage = 4,          // 状态阶段（控制传输）
    Isoch = 5,                // 等时传输
    Link = 6,                 // 链接 TRB
    EventData = 7,            // 事件数据
    NoOp = 8,                 // 空操作
}

/// 端点事件类型（从事件 TRB 中解析）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointEventType {
    TransferComplete,         // 传输完成
    SetupPhaseDone,           // 设置阶段完成
    DataPhaseDone,            // 数据阶段完成
    StatusPhaseDone,          // 状态阶段完成
    Unknown,
}

/// 解析端点事件 TRB
pub fn parse_endpoint_event(trb: &Trb) -> (usize, EndpointEventType) {
    let endpoint = (trb.ctrl >> 16) & 0x1F;
    let event_type = (trb.ctrl >> 1) & 0xF;
    
    let evt_type = match event_type {
        1 => EndpointEventType::TransferComplete,
        2 => EndpointEventType::SetupPhaseDone,
        3 => EndpointEventType::DataPhaseDone,
        4 => EndpointEventType::StatusPhaseDone,
        _ => EndpointEventType::Unknown,
    };
    
    (endpoint as usize, evt_type)
}

/// 检查 TRB 是否已完成
pub fn is_trb_complete(trb: &Trb) -> bool {
    (trb.ctrl & (1 << 0)) != 0 // TRB_CTRL_HWO (硬件拥有位)
}

