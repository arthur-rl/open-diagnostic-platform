pub const STATUS_NOERROR: i32 = 0;

pub const PROTOCOL_ISO15765: u32 = 0x00000006;

pub const CONNECT_FLAGS_NONE: u32 = 0;

pub const FLOW_CONTROL_FILTER: u32 = 0x03;

pub const PASS_FILTER: u32 = 0x01;

pub const ERR_BUFFER_EMPTY: i32 = 0x10;

pub const READ_VBATT: u32 = 0x00000003;

pub const RX_TX_MSG_TYPE: u32 = 0x01;

pub const RX_START_OF_MESSAGE: u32 = 0x02;

/// RxStatus bit: indication that an ISO 15765 transmit completed (no payload).
pub const ISO15765_TX_DONE: u32 = 0x08;

/// UDS / OBD negative response service ID.
pub const NEGATIVE_RESPONSE: u8 = 0x7F;

/// NRC 0x78: request received, response pending — keep waiting.
pub const NRC_RESPONSE_PENDING: u8 = 0x78;

/// Below this the adapter is probably powered by USB only, not the vehicle.
pub const MIN_VEHICLE_VOLTAGE: f32 = 8.0;
