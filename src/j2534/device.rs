use libloading::Library;
use std::ffi::{CStr, c_char, c_void};
use std::time::Duration;
use std::time::Instant;

use super::functions::{
    PassThruClose, PassThruConnect, PassThruDisconnect, PassThruOpen, PassThruReadMsgs,
    PassThruReadVersion, PassThruStartMsgFilter, PassThruStopMsgFilter, PassThruWriteMsgs,
};

use super::constants::{
    CONNECT_FLAGS_NONE, ERR_BUFFER_EMPTY, FLOW_CONTROL_FILTER, ISO15765_TX_DONE,
    NEGATIVE_RESPONSE, NRC_RESPONSE_PENDING, PROTOCOL_ISO15765, READ_VBATT, RX_START_OF_MESSAGE,
    RX_TX_MSG_TYPE, STATUS_NOERROR,
};

use super::types::PassThruIoctl;
use super::types::PassThruMsg;

use crate::obd::decoder::decode_pid;
use crate::obd::dtc::{Dtc, DtcKind, parse_dtc_response, parse_uds_dtc_response};
use crate::obd::types::ObdPid;

/// Physical 11-bit CAN addressing for one ECU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EcuAddress {
    /// ID the tester sends requests on (e.g. 0x7E0).
    pub request: u32,
    /// ID the ECU replies on (e.g. 0x7E8).
    pub response: u32,
}

impl EcuAddress {
    pub const fn new(request: u32, response: u32) -> Self {
        Self { request, response }
    }

    /// SAE J1979 engine / powertrain ECU.
    pub const OBD_ENGINE: EcuAddress = EcuAddress::new(0x7E0, 0x7E8);
    /// SAE J1979 transmission ECU.
    pub const OBD_TRANSMISSION: EcuAddress = EcuAddress::new(0x7E1, 0x7E9);
}

impl std::fmt::Display for EcuAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:03X} → 0x{:03X}", self.request, self.response)
    }
}

/// Version strings reported by the adapter via PassThruReadVersion.
#[derive(Debug, Clone, Default)]
pub struct DeviceInfo {
    pub firmware_version: String,
    pub dll_version: String,
    pub api_version: String,
}

/// Why a diagnostic request didn't produce a positive response.
#[derive(Debug, Clone, PartialEq)]
pub enum RequestError {
    /// The ECU answered with `7F <sid> <nrc>`.
    Negative { sid: u8, nrc: u8 },
    /// No matching response before the deadline.
    Timeout { sid: u8 },
    /// Adapter/driver failure or a malformed response.
    Other(String),
}

impl RequestError {
    /// NRC 0x11 serviceNotSupported / 0x12 subFunctionNotSupported.
    pub fn is_not_supported(&self) -> bool {
        matches!(self, RequestError::Negative { nrc: 0x11 | 0x12, .. })
    }
}

impl std::fmt::Display for RequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RequestError::Negative { sid, nrc } => write!(
                f,
                "ECU rejected service {:02X}: NRC {:02X} ({})",
                sid,
                nrc,
                nrc_description(*nrc)
            ),
            RequestError::Timeout { sid } => {
                write!(f, "Timed out waiting for response to service {:02X}", sid)
            }
            RequestError::Other(message) => f.write_str(message),
        }
    }
}

impl From<String> for RequestError {
    fn from(message: String) -> Self {
        RequestError::Other(message)
    }
}

impl From<RequestError> for String {
    fn from(error: RequestError) -> Self {
        error.to_string()
    }
}

/// Common ISO 14229 negative response codes.
pub fn nrc_description(nrc: u8) -> &'static str {
    match nrc {
        0x10 => "general reject",
        0x11 => "service not supported",
        0x12 => "sub-function not supported",
        0x13 => "incorrect message length or format",
        0x14 => "response too long",
        0x21 => "busy, repeat request",
        0x22 => "conditions not correct",
        0x31 => "request out of range",
        0x33 => "security access denied",
        0x78 => "response pending",
        0x7E => "sub-function not supported in active session",
        0x7F => "service not supported in active session",
        _ => "unknown",
    }
}

pub struct J2534Device {
    // Keep DLL loaded for the lifetime of the device.
    _library: Library,

    device_id: u32,

    ioctl: PassThruIoctl,

    connect: PassThruConnect,
    disconnect: PassThruDisconnect,
    close: PassThruClose,

    write_msgs: PassThruWriteMsgs,
    read_msgs: PassThruReadMsgs,

    start_msg_filter: PassThruStartMsgFilter,
    stop_msg_filter: PassThruStopMsgFilter,
    filter_id: Option<u32>,

    channel_id: Option<u32>,

    info: DeviceInfo,

    /// ECU that requests are sent to and the flow-control filter matches.
    target: EcuAddress,
}

impl J2534Device {
    pub fn open(dll_path: String) -> Result<Self, Box<dyn std::error::Error>> {
        println!("Loading J2534 driver...");

        let library = unsafe { Library::new(dll_path)? };

        let open: PassThruOpen = unsafe { *library.get(b"PassThruOpen\0")? };

        let close: PassThruClose = unsafe { *library.get(b"PassThruClose\0")? };

        let read_version: PassThruReadVersion = unsafe { *library.get(b"PassThruReadVersion\0")? };

        let connect: PassThruConnect = unsafe { *library.get(b"PassThruConnect\0")? };

        let disconnect: PassThruDisconnect = unsafe { *library.get(b"PassThruDisconnect\0")? };

        let write_msgs: PassThruWriteMsgs = unsafe { *library.get(b"PassThruWriteMsgs\0")? };

        let read_msgs: PassThruReadMsgs = unsafe { *library.get(b"PassThruReadMsgs\0")? };

        let ioctl: PassThruIoctl = unsafe { *library.get(b"PassThruIoctl\0")? };

        let start_msg_filter: PassThruStartMsgFilter =
            unsafe { *library.get(b"PassThruStartMsgFilter\0")? };

        let stop_msg_filter: PassThruStopMsgFilter =
            unsafe { *library.get(b"PassThruStopMsgFilter\0")? };

        let mut device_id = 0;

        let result = unsafe { open(std::ptr::null_mut(), &mut device_id) };

        if result != STATUS_NOERROR {
            return Err(format!("PassThruOpen failed: {}", result).into());
        }

        println!("J2534 connected! Device ID: {}", device_id);

        // Read adapter versions.
        let mut firmware = [0 as c_char; 80];
        let mut dll = [0 as c_char; 80];
        let mut api = [0 as c_char; 80];
        let mut info = DeviceInfo::default();

        let result = unsafe {
            read_version(
                device_id,
                firmware.as_mut_ptr(),
                dll.as_mut_ptr(),
                api.as_mut_ptr(),
            )
        };

        if result == STATUS_NOERROR {
            let firmware = unsafe { CStr::from_ptr(firmware.as_ptr() as *const c_char) };

            let dll = unsafe { CStr::from_ptr(dll.as_ptr() as *const c_char) };

            let api = unsafe { CStr::from_ptr(api.as_ptr() as *const c_char) };

            println!(
                "PassThruMsg size: {} bytes",
                std::mem::size_of::<PassThruMsg>()
            );
            info = DeviceInfo {
                firmware_version: firmware.to_string_lossy().into_owned(),
                dll_version: dll.to_string_lossy().into_owned(),
                api_version: api.to_string_lossy().into_owned(),
            };
            println!("Adapter info: {:?}", info);
        } else {
            println!("PassThruReadVersion failed: {}", result);
        }

        println!("J2534 device ready!");

        Ok(Self {
            _library: library,
            device_id,
            connect,
            disconnect,
            close,
            channel_id: None,
            write_msgs,
            read_msgs,
            start_msg_filter,
            stop_msg_filter,
            filter_id: None,
            ioctl,
            info,
            target: EcuAddress::OBD_ENGINE,
        })
    }

    pub fn info(&self) -> &DeviceInfo {
        &self.info
    }

    pub fn target(&self) -> EcuAddress {
        self.target
    }

    /// Points requests at a different ECU, replacing the flow-control filter
    /// if a channel is open.
    pub fn set_target(&mut self, target: EcuAddress) -> Result<(), String> {
        if target == self.target {
            return Ok(());
        }
        if let (Some(channel_id), Some(filter_id)) = (self.channel_id, self.filter_id.take()) {
            unsafe { (self.stop_msg_filter)(channel_id, filter_id) };
        }
        self.target = target;
        if self.channel_id.is_some() {
            self.start_obd_filter()?;
        }
        Ok(())
    }

    pub fn open_can_channel(&mut self, baud_rate: u32) -> Result<u32, Box<dyn std::error::Error>> {
        // Calling PassThruConnect twice fails on most adapters; reuse the open channel.
        if let Some(channel_id) = self.channel_id {
            return Ok(channel_id);
        }

        let mut channel_id = 0;

        let result = unsafe {
            (self.connect)(
                self.device_id,
                PROTOCOL_ISO15765,
                CONNECT_FLAGS_NONE,
                baud_rate,
                &mut channel_id,
            )
        };

        if result != STATUS_NOERROR {
            return Err(format!("PassThruConnect failed: {}", result).into());
        }

        self.channel_id = Some(channel_id);

        println!("CAN channel opened: {}", channel_id);

        Ok(channel_id)
    }

    pub fn close_channel(&mut self) {
        if let Some(channel_id) = self.channel_id.take() {
            if let Some(filter_id) = self.filter_id.take() {
                unsafe { (self.stop_msg_filter)(channel_id, filter_id) };
            }

            let result = unsafe { (self.disconnect)(channel_id) };

            println!("PassThruDisconnect returned: {}", result);
        }
    }

    pub fn device_id(&self) -> u32 {
        self.device_id
    }

    pub fn write_message(&self, msg: &mut PassThruMsg) -> Result<(), String> {
        let channel_id = self.channel_id.ok_or("No active J2534 channel")?;

        let mut num_msgs = 1;

        let result = unsafe { (self.write_msgs)(channel_id, msg, &mut num_msgs, 1000) };

        if result != 0 {
            return Err(format!("PassThruWriteMsgs failed: {}", result));
        }

        if num_msgs != 1 {
            return Err("J2534 did not send the requested message".to_string());
        }

        Ok(())
    }

    pub fn read_message(&self) -> Result<Option<PassThruMsg>, String> {
        let channel_id = self.channel_id.ok_or("No active J2534 channel")?;

        let mut msg = PassThruMsg {
            protocol_id: 0x06,
            rx_status: 0,
            tx_flags: 0,
            timestamp: 0,
            data_size: 0,
            extra_data_index: 0,
            data: [0; 4128],
        };

        let mut num_msgs = 1;

        let result = unsafe { (self.read_msgs)(channel_id, &mut msg, &mut num_msgs, 1000) };

        if result == ERR_BUFFER_EMPTY {
            println!("buffer empty");
            return Ok(None);
        }

        if result != STATUS_NOERROR {
            return Err(format!("PassThruReadMsgs failed: {}", result));
        }

        if result != STATUS_NOERROR {
            return Err(format!("PassThruReadMsgs failed: {}", result));
        }

        if num_msgs == 0 {
            println!("num msgs zero");
            return Ok(None);
        }

        if msg.data_size as usize > msg.data.len() {
            return Err("J2534 returned an invalid message length".to_string());
        }

        println!(
            "J2534 RX: ID {:02X?}, DATA SIZE: {}, DATA: {:02X?}",
            &msg.data[0..4],
            msg.data_size,
            &msg.data[4..msg.data_size as usize]
        );

        Ok(Some(msg))
    }

    pub fn start_obd_filter(&mut self) -> Result<(), String> {
        let channel_id = self.channel_id.ok_or("No active J2534 channel")?;

        if self.filter_id.is_some() {
            return Ok(());
        }

        let mut mask = PassThruMsg {
            protocol_id: PROTOCOL_ISO15765,
            rx_status: 0,
            tx_flags: 0,
            timestamp: 0,
            data_size: 4,
            extra_data_index: 0,
            data: [0; 4128],
        };

        // Match the 11-bit CAN identifier.
        mask.data[0..4].copy_from_slice(&[0x00, 0x00, 0x07, 0xFF]);

        let mut pattern = PassThruMsg {
            protocol_id: PROTOCOL_ISO15765,
            rx_status: 0,
            tx_flags: 0,
            timestamp: 0,
            data_size: 4,
            extra_data_index: 0,
            data: [0; 4128],
        };

        // Accept frames from the ECU's response ID.
        pattern.data[0..4].copy_from_slice(&self.target.response.to_be_bytes());

        let mut flow_control = PassThruMsg {
            protocol_id: PROTOCOL_ISO15765,
            rx_status: 0,
            tx_flags: 0,
            timestamp: 0,
            data_size: 4,
            extra_data_index: 0,
            data: [0; 4128],
        };

        // Send flow control (and requests) on the ECU's request ID.
        flow_control.data[0..4].copy_from_slice(&self.target.request.to_be_bytes());

        let mut filter_id = 0;

        let result = unsafe {
            (self.start_msg_filter)(
                channel_id,
                FLOW_CONTROL_FILTER,
                &mut mask,
                &mut pattern,
                &mut flow_control,
                &mut filter_id,
            )
        };

        if result != STATUS_NOERROR {
            return Err(format!("PassThruStartMsgFilter failed: {}", result));
        }

        self.filter_id = Some(filter_id);

        println!("ISO15765 flow-control filter started: {}", filter_id);

        Ok(())
    }

    pub fn read_message_timeout(&self, timeout_ms: u32) -> Result<Option<PassThruMsg>, String> {
        let channel_id = self.channel_id.ok_or("No active J2534 channel")?;

        let mut msg = PassThruMsg {
            protocol_id: PROTOCOL_ISO15765,
            rx_status: 0,
            tx_flags: 0,
            timestamp: 0,
            data_size: 0,
            extra_data_index: 0,
            data: [0; 4128],
        };
        let mut num_msgs = 1;

        let result = unsafe { (self.read_msgs)(channel_id, &mut msg, &mut num_msgs, timeout_ms) };

        if result == ERR_BUFFER_EMPTY || num_msgs == 0 {
            return Ok(None);
        }
        if result != STATUS_NOERROR {
            return Err(format!("PassThruReadMsgs failed: {}", result));
        }
        if msg.data_size as usize > msg.data.len() {
            return Err("J2534 returned an invalid message length".to_string());
        }
        Ok(Some(msg))
    }

    pub fn read_battery_voltage(&self) -> Result<f32, String> {
        let mut voltage: u32 = 0;

        let result = unsafe {
            (self.ioctl)(
                self.device_id,
                READ_VBATT,
                std::ptr::null_mut(),
                &mut voltage as *mut u32 as *mut c_void,
            )
        };

        if result != STATUS_NOERROR as u32 {
            return Err(format!("READ_VBATT failed: {}", result));
        }

        Ok(voltage as f32 / 1000.0)
    }

    /// Sends a single-frame OBD request to the engine ECU and waits for the
    /// matching positive response. Returns the payload without the CAN ID,
    /// starting with the response SID (request SID + 0x40).
    ///
    /// Skips loopback echoes and ISO-TP indications, and keeps waiting on
    /// NRC 0x78 (response pending). Other negative responses become errors.
    pub fn obd_request(&self, request: &[u8], timeout: Duration) -> Result<Vec<u8>, RequestError> {
        let sid = *request
            .first()
            .ok_or_else(|| RequestError::Other("Empty OBD request".to_string()))?;
        if request.len() > 7 {
            return Err(RequestError::Other(
                "Multi-frame requests are not supported yet".to_string(),
            ));
        }

        // Discard anything left over from earlier requests.
        while self.read_message_timeout(0)?.is_some() {}

        let mut msg = PassThruMsg {
            protocol_id: PROTOCOL_ISO15765,
            rx_status: 0,
            tx_flags: 0,
            timestamp: 0,
            data_size: (4 + request.len()) as u32,
            extra_data_index: 0,
            data: [0; 4128],
        };
        msg.data[0..4].copy_from_slice(&self.target.request.to_be_bytes());
        msg.data[4..4 + request.len()].copy_from_slice(request);

        self.write_message(&mut msg)?;

        let mut deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            let Some(response) = self.read_message_timeout(200)? else {
                continue;
            };

            // Skip our own echo and ISO-TP "started" / "tx done" indications.
            if response.rx_status & (RX_TX_MSG_TYPE | RX_START_OF_MESSAGE | ISO15765_TX_DONE) != 0
            {
                continue;
            }

            let size = response.data_size as usize;
            if size <= 4 {
                continue; // CAN ID only, no payload
            }
            let payload = &response.data[4..size];

            if payload[0] == NEGATIVE_RESPONSE && payload.get(1) == Some(&sid) {
                let nrc = payload.get(2).copied().unwrap_or(0);
                if nrc == NRC_RESPONSE_PENDING {
                    // ECU needs more time; give it a fresh window.
                    deadline = Instant::now() + timeout;
                    continue;
                }
                return Err(RequestError::Negative { sid, nrc });
            }

            if payload[0] != sid + 0x40 {
                continue; // unrelated message, keep waiting
            }

            return Ok(payload.to_vec());
        }

        Err(RequestError::Timeout { sid })
    }

    pub fn request_pid(&self, pid: ObdPid) -> Result<f32, String> {
        let request = pid.request_bytes();
        let payload = self.obd_request(&request, Duration::from_millis(1000))?;

        if payload.get(1) != Some(&request[1]) {
            return Err(format!("Unexpected OBD response: {:02X?}", payload));
        }

        decode_pid(&pid, &payload)
    }

    /// Reads the VIN with OBD 09 02, falling back to UDS 22 F190 when the ECU
    /// doesn't support service 09.
    pub fn request_vin(&self) -> Result<String, String> {
        let request = ObdPid::ChassisNumber.request_bytes();
        // The VIN reply is multi-frame, so allow more time than a normal PID.
        let (payload, data_start) = match self.obd_request(&request, Duration::from_millis(3000)) {
            Ok(payload) if payload.get(1) == Some(&0x02) => (payload, 2),
            Ok(payload) => return Err(format!("Unexpected VIN response: {:02X?}", payload)),
            Err(e) if e.is_not_supported() => {
                let payload = self.obd_request(&[0x22, 0xF1, 0x90], Duration::from_millis(3000))?;
                if payload.get(1..3) != Some(&[0xF1, 0x90]) {
                    return Err(format!("Unexpected VIN response: {:02X?}", payload));
                }
                (payload, 3)
            }
            Err(e) => return Err(e.into()),
        };

        parse_vin(&payload[data_start..])
            .ok_or_else(|| format!("Could not parse VIN from response: {:02X?}", payload))
    }

    /// Clears DTCs with OBD service 04, falling back to UDS 14 FF FF FF
    /// (all groups) when service 04 isn't supported.
    ///
    /// Destructive: also wipes freeze frames and readiness monitors.
    pub fn clear_dtcs(&self) -> Result<(), RequestError> {
        match self.obd_request(&[0x04], Duration::from_millis(3000)) {
            Ok(_) => Ok(()),
            Err(e) if e.is_not_supported() => self
                .obd_request(&[0x14, 0xFF, 0xFF, 0xFF], Duration::from_millis(3000))
                .map(|_| ()),
            Err(e) => Err(e),
        }
    }

    /// Reads one class of DTCs (service 03, 07 or 0A) from the engine ECU.
    pub fn read_dtcs(&self, kind: DtcKind) -> Result<Vec<Dtc>, RequestError> {
        let payload = self.obd_request(&[kind.service_id()], Duration::from_millis(2000))?;
        Ok(parse_dtc_response(kind, &payload)?)
    }

    /// Reads DTCs with UDS ReadDTCInformation (`19 02 FF`, reportDTCByStatusMask).
    /// Used when the ECU rejects the legacy OBD services.
    pub fn read_uds_dtcs(&self) -> Result<Vec<Dtc>, RequestError> {
        let payload = self.obd_request(&[0x19, 0x02, 0xFF], Duration::from_millis(3000))?;
        Ok(parse_uds_dtc_response(&payload)?)
    }

    /// Mode 01 PID 00 (supported PIDs 01-20). A positive reply confirms the
    /// ECU speaks standard SAE J1979 OBD on this address.
    pub fn probe_obd_support(&self) -> Result<u32, RequestError> {
        let payload = self.obd_request(&[0x01, 0x00], Duration::from_millis(1000))?;
        match payload.as_slice() {
            [0x41, 0x00, a, b, c, d, ..] => Ok(u32::from_be_bytes([*a, *b, *c, *d])),
            _ => Err(RequestError::Other(format!(
                "Unexpected PID 00 response: {:02X?}",
                payload
            ))),
        }
    }
}

fn parse_vin(data: &[u8]) -> Option<String> {
    let vin: Vec<u8> = data
        .iter()
        .copied()
        .filter(|b| b.is_ascii_alphanumeric())
        .take(17)
        .collect();
    (vin.len() == 17).then(|| String::from_utf8_lossy(&vin).into_owned())
}

impl Drop for J2534Device {
    fn drop(&mut self) {
        self.close_channel();

        let result = unsafe { (self.close)(self.device_id) };

        println!("PassThruClose returned: {}", result);
    }
}

/// End-to-end check against a real adapter or simulator. Ignored by default:
///
/// ```text
/// set J2534_DLL=C:\path\to\driver.dll
/// cargo test live_ -- --ignored --nocapture
/// ```
#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    #[ignore]
    fn live_read_fault_codes() {
        let dll = std::env::var("J2534_DLL").expect("set J2534_DLL to the driver path");
        let mut device = J2534Device::open(dll).expect("PassThruOpen");
        println!("info: {:?}", device.info());
        println!("vbatt: {:?}", device.read_battery_voltage());

        device.open_can_channel(500_000).expect("PassThruConnect");
        device.start_obd_filter().expect("filter");

        println!("mode 01 probe: {:?}", device.probe_obd_support());
        println!("VIN: {:?}", device.request_vin());
        for kind in DtcKind::ALL {
            println!("{:?}: {:?}", kind, device.read_dtcs(kind));
        }

        let codes = device.read_uds_dtcs().expect("UDS 19 02");
        for dtc in &codes {
            println!("UDS: {} {:?} status={:02X?}", dtc, dtc.kind, dtc.status);
        }
        assert!(!codes.is_empty(), "expected the simulator's seeded DTCs");
    }
}
