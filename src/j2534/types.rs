use std::ffi::c_void;

#[repr(C)]
pub struct PassThruMsg {
    pub protocol_id: u32,
    pub rx_status: u32,
    pub tx_flags: u32,
    pub timestamp: u32,
    pub data_size: u32,
    pub extra_data_index: u32,
    pub data: [u8; 4128],
}

pub type PassThruIoctl = unsafe extern "system" fn(
    device_id: u32,
    ioctl_id: u32,
    input: *mut c_void,
    output: *mut c_void,
) -> u32;
