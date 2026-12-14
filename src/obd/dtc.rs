//! Diagnostic Trouble Code (DTC) decoding for OBD-II services 03 / 07 / 0A.

use std::fmt;

/// Which OBD-II service the codes were read with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DtcKind {
    /// Service 03 — confirmed codes (these normally light the MIL).
    Stored,
    /// Service 07 — pending codes detected during the current/last drive cycle.
    Pending,
    /// Service 0A — permanent codes; cannot be cleared with service 04.
    Permanent,
}

impl DtcKind {
    pub const ALL: [DtcKind; 3] = [DtcKind::Stored, DtcKind::Pending, DtcKind::Permanent];

    pub fn service_id(self) -> u8 {
        match self {
            DtcKind::Stored => 0x03,
            DtcKind::Pending => 0x07,
            DtcKind::Permanent => 0x0A,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DtcKind::Stored => "Stored",
            DtcKind::Pending => "Pending",
            DtcKind::Permanent => "Permanent",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dtc {
    /// Raw two-byte value as sent by the ECU.
    pub raw: u16,
    pub kind: DtcKind,
    /// UDS failure type byte (ISO 15031-6 / SAE J2012 FTB), shown as `-XX`.
    /// `None` for codes read with legacy OBD services.
    pub failure_type: Option<u8>,
    /// UDS DTC status byte, if read via service 19.
    pub status: Option<u8>,
}

impl Dtc {
    pub fn new(raw: u16, kind: DtcKind) -> Self {
        Self {
            raw,
            kind,
            failure_type: None,
            status: None,
        }
    }

    /// Formats the code as e.g. `P0301`, `U0100`.
    pub fn code(&self) -> String {
        let [a, b] = self.raw.to_be_bytes();
        let system = match a >> 6 {
            0 => 'P',
            1 => 'C',
            2 => 'B',
            _ => 'U',
        };
        format!("{}{}{:X}{:02X}", system, (a >> 4) & 0x03, a & 0x0F, b)
    }
}

impl fmt::Display for Dtc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.code())?;
        match self.failure_type {
            Some(ftb) if ftb != 0 => write!(f, "-{ftb:02X}"),
            _ => Ok(()),
        }
    }
}

/// Parses a positive response to service 03/07/0A received over ISO 15765 (CAN).
///
/// `payload` is the response without the CAN ID, e.g. `43 02 03 01 01 71`.
/// On CAN the byte after the SID is the number of DTCs.
pub fn parse_dtc_response(kind: DtcKind, payload: &[u8]) -> Result<Vec<Dtc>, String> {
    let expected_sid = kind.service_id() + 0x40;
    match payload.first() {
        Some(&sid) if sid == expected_sid => {}
        _ => return Err(format!("Unexpected DTC response: {:02X?}", payload)),
    }

    let Some(&count) = payload.get(1) else {
        // Some ECUs reply with just the SID when there are no codes.
        return Ok(Vec::new());
    };

    let codes: Vec<Dtc> = payload[2..]
        .chunks_exact(2)
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .filter(|&raw| raw != 0) // 00 00 is padding, not P0000
        .map(|raw| Dtc::new(raw, kind))
        .collect();

    if codes.len() != count as usize {
        eprintln!(
            "DTC count mismatch for {}: ECU reported {}, decoded {}",
            kind.label(),
            count,
            codes.len()
        );
    }

    Ok(codes)
}

/// UDS DTC status bits (ISO 14229-1 D.2).
const STATUS_TEST_FAILED: u8 = 0x01;
const STATUS_PENDING: u8 = 0x04;
const STATUS_CONFIRMED: u8 = 0x08;

/// Parses a positive response to UDS `19 02 <mask>` (reportDTCByStatusMask).
///
/// Layout: `59 02 <availability mask>` then 4-byte records
/// `<DTC high> <DTC mid> <failure type> <status>`.
pub fn parse_uds_dtc_response(payload: &[u8]) -> Result<Vec<Dtc>, String> {
    if payload.len() < 3 || payload[0] != 0x59 || payload[1] != 0x02 {
        return Err(format!("Unexpected UDS DTC response: {:02X?}", payload));
    }

    let records = payload[3..].chunks_exact(4);
    if !records.remainder().is_empty() {
        eprintln!(
            "UDS DTC response has {} trailing bytes",
            records.remainder().len()
        );
    }

    Ok(records
        .filter_map(|r| {
            let raw = u16::from_be_bytes([r[0], r[1]]);
            let status = r[3];
            let kind = if status & STATUS_CONFIRMED != 0 {
                DtcKind::Stored
            } else if status & (STATUS_PENDING | STATUS_TEST_FAILED) != 0 {
                DtcKind::Pending
            } else {
                // Only informational bits set (e.g. test not completed) — not a fault.
                return None;
            };
            Some(Dtc {
                raw,
                kind,
                failure_type: Some(r[2]),
                status: Some(status),
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_uds_response() {
        // P0301-00 confirmed, U0100-87 pending, C0035-00 only "not completed" bits.
        let payload = [
            0x59, 0x02, 0xFF, //
            0x03, 0x01, 0x00, 0x2F, //
            0xC1, 0x00, 0x87, 0x04, //
            0x40, 0x35, 0x00, 0x50,
        ];
        let codes = parse_uds_dtc_response(&payload).unwrap();
        assert_eq!(codes.len(), 2);
        assert_eq!(codes[0].to_string(), "P0301");
        assert_eq!(codes[0].kind, DtcKind::Stored);
        assert_eq!(codes[1].to_string(), "U0100-87");
        assert_eq!(codes[1].kind, DtcKind::Pending);
    }

    #[test]
    fn parses_empty_uds_response() {
        assert!(parse_uds_dtc_response(&[0x59, 0x02, 0xFF]).unwrap().is_empty());
    }

    #[test]
    fn formats_each_system_letter() {
        assert_eq!(Dtc::new(0x0301, DtcKind::Stored).code(), "P0301");
        assert_eq!(Dtc::new(0x4123, DtcKind::Stored).code(), "C0123");
        assert_eq!(Dtc::new(0x9234, DtcKind::Stored).code(), "B1234");
        assert_eq!(Dtc::new(0xC100, DtcKind::Stored).code(), "U0100");
        assert_eq!(Dtc::new(0x1A2B, DtcKind::Stored).code(), "P1A2B");
    }

    #[test]
    fn parses_can_response_with_codes() {
        let payload = [0x43, 0x02, 0x03, 0x01, 0x01, 0x71];
        let codes = parse_dtc_response(DtcKind::Stored, &payload).unwrap();
        let codes: Vec<String> = codes.iter().map(Dtc::code).collect();
        assert_eq!(codes, ["P0301", "P0171"]);
    }

    #[test]
    fn parses_empty_responses() {
        assert!(parse_dtc_response(DtcKind::Stored, &[0x43, 0x00]).unwrap().is_empty());
        assert!(parse_dtc_response(DtcKind::Pending, &[0x47]).unwrap().is_empty());
    }

    #[test]
    fn rejects_wrong_service() {
        assert!(parse_dtc_response(DtcKind::Stored, &[0x47, 0x00]).is_err());
    }
}
