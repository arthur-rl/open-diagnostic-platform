use std::ffi::{c_char, c_void};

use super::types::PassThruMsg;

pub type PassThruOpen = unsafe extern "system" fn(name: *mut c_void, device_id: *mut u32) -> i32;

pub type PassThruClose = unsafe extern "system" fn(device_id: u32) -> i32;

pub type PassThruReadVersion = unsafe extern "system" fn(
    device_id: u32,
    firmware_version: *mut c_char,
    dll_version: *mut c_char,
    api_version: *mut c_char,
) -> i32;

pub type PassThruConnect = unsafe extern "system" fn(
    device_id: u32,
    protocol_id: u32,
    flags: u32,
    baud_rate: u32,
    channel_id: *mut u32,
) -> i32;

pub type PassThruDisconnect = unsafe extern "system" fn(channel_id: u32) -> i32;

pub type PassThruWriteMsgs = unsafe extern "system" fn(
    channel_id: u32,
    msgs: *mut PassThruMsg,
    num_msgs: *mut u32,
    timeout: u32,
) -> i32;
pub type PassThruReadMsgs = unsafe extern "system" fn(
    channel_id: u32,
    msgs: *mut PassThruMsg,
    num_msgs: *mut u32,
    timeout: u32,
) -> i32;

pub type PassThruStartMsgFilter = unsafe extern "system" fn(
    channel_id: u32,
    filter_type: u32,
    mask_msg: *mut PassThruMsg,
    pattern_msg: *mut PassThruMsg,
    flow_control_msg: *mut PassThruMsg,
    filter_id: *mut u32,
) -> i32;

pub type PassThruStopMsgFilter = unsafe extern "system" fn(channel_id: u32, filter_id: u32) -> i32;
