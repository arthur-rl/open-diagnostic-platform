use crate::j2534::connection_status::ConnectionStatus;
use crate::j2534::constants::MIN_VEHICLE_VOLTAGE;
use crate::j2534::device::{DeviceInfo, EcuAddress, J2534Device};
use crate::j2534::manager::{J2534DriverInfo, J2534Manager};
use crate::obd::dtc::{Dtc, DtcKind};

use gpui_kit::{Context, Task};

use std::time::Duration;

/// Standard OBD-II CAN bit rate.
const OBD_CAN_BAUD: u32 = 500_000;

/// How often the battery voltage is refreshed while connected.
const VOLTAGE_POLL_INTERVAL: Duration = Duration::from_secs(1);

/// Result of the most recent fault-code read.
#[derive(Debug, Clone)]
pub struct DtcReport {
    /// ECU the codes were read from.
    pub target: EcuAddress,
    pub codes: Vec<Dtc>,
    /// Services that failed (e.g. older ECUs reject service 0A), with the reason.
    pub errors: Vec<(DtcKind, String)>,
    /// True when the codes came from UDS service 19 instead of OBD 03/07/0A.
    pub uds_fallback: bool,
}

/// Result of the most recent clear request.
#[derive(Debug, Clone)]
pub struct ClearResult {
    pub target: EcuAddress,
    pub result: Result<(), String>,
}

pub struct OpenDiagnosticPlatform {
    pub j2534_device: Option<J2534Device>,
    pub j2534_manager: J2534Manager,
    pub connection_status: ConnectionStatus,
    pub selected_driver: Option<J2534DriverInfo>,
    pub device_info: Option<DeviceInfo>,
    pub battery_voltage: Option<f32>,
    pub vin: Option<Result<String, String>>,
    pub dtc_report: Option<DtcReport>,
    pub clear_result: Option<ClearResult>,
    /// Dropping this task stops the voltage poll.
    voltage_task: Option<Task<()>>,
}

impl OpenDiagnosticPlatform {
    pub fn new() -> Self {
        let mut j2534_manager = J2534Manager::new();
        if let Err(error) = j2534_manager.discover_drivers() {
            eprintln!("J2534 discovery failed: {}", error);
        }
        Self {
            j2534_device: None,
            connection_status: ConnectionStatus::Disconnected,
            j2534_manager,
            selected_driver: None,
            device_info: None,
            battery_voltage: None,
            vin: None,
            dtc_report: None,
            clear_result: None,
            voltage_task: None,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.j2534_device.is_some()
    }

    /// Opens the selected adapter, checks it is powered by a vehicle, and
    /// prepares an ISO 15765 channel for OBD requests.
    pub fn connect(&mut self, cx: &mut Context<Self>) {
        self.disconnect(cx);

        let Some(driver) = self.selected_driver.clone() else {
            self.connection_status =
                ConnectionStatus::ConnectionFailed("No device selected".to_string());
            cx.notify();
            return;
        };

        self.connection_status = ConnectionStatus::Connecting;
        match Self::open_device(&driver) {
            Ok((device, voltage)) => {
                println!(
                    "Connected to {} ({:?}), vehicle voltage: {:?}",
                    driver.name,
                    device.info(),
                    voltage
                );
                self.device_info = Some(device.info().clone());
                self.j2534_device = Some(device);
                self.set_voltage(voltage);
                self.start_voltage_polling(cx);
            }
            Err(error) => {
                eprintln!("Connection failed: {error}");
                self.connection_status = ConnectionStatus::ConnectionFailed(error);
            }
        }
        cx.notify();
    }

    fn open_device(driver: &J2534DriverInfo) -> Result<(J2534Device, Option<f32>), String> {
        let mut device = J2534Device::open(driver.dll_path.clone())
            .map_err(|e| format!("Could not open {}: {e}", driver.name))?;

        // Not every adapter supports READ_VBATT, so a failure here isn't fatal.
        let voltage = device.read_battery_voltage().ok();

        device
            .open_can_channel(OBD_CAN_BAUD)
            .map_err(|e| format!("Could not open CAN channel: {e}"))?;
        device.start_obd_filter()?;

        Ok((device, voltage))
    }

    pub fn disconnect(&mut self, cx: &mut Context<Self>) {
        // Dropping the task stops polling; dropping the device closes the adapter.
        self.voltage_task = None;
        self.j2534_device = None;
        self.device_info = None;
        self.battery_voltage = None;
        self.vin = None;
        self.dtc_report = None;
        self.clear_result = None;
        self.connection_status = ConnectionStatus::Disconnected;
        cx.notify();
    }

    /// Records a voltage reading and derives whether a vehicle is attached.
    fn set_voltage(&mut self, voltage: Option<f32>) {
        self.battery_voltage = voltage;
        let vehicle_detected = voltage.is_some_and(|v| v >= MIN_VEHICLE_VOLTAGE);
        self.connection_status = ConnectionStatus::Connected { vehicle_detected };
    }

    fn start_voltage_polling(&mut self, cx: &mut Context<Self>) {
        self.voltage_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(VOLTAGE_POLL_INTERVAL).await;
                let keep_going = this.update(cx, |app, cx| app.poll_voltage(cx));
                if !matches!(keep_going, Ok(true)) {
                    break;
                }
            }
        }));
    }

    /// Returns false once there is no device left to poll.
    fn poll_voltage(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(device) = self.j2534_device.as_ref() else {
            return false;
        };
        let voltage = device.read_battery_voltage().ok();

        // Only re-render when the displayed value (one decimal place) changes.
        let shown = |v: Option<f32>| v.map(|v| (v * 10.0).round() as i32);
        if shown(voltage) != shown(self.battery_voltage) {
            self.set_voltage(voltage);
            cx.notify();
        }
        true
    }

    /// Selects the ECU subsequent requests go to.
    fn device_for(&mut self, target: EcuAddress) -> Result<&mut J2534Device, String> {
        let device = self
            .j2534_device
            .as_mut()
            .ok_or("No device connected")?;
        device.set_target(target)?;
        Ok(device)
    }

    pub fn read_vin(&mut self, cx: &mut Context<Self>) {
        let result = self
            .device_for(EcuAddress::OBD_ENGINE)
            .and_then(|device| device.request_vin());
        if let Err(e) = &result {
            eprintln!("VIN read failed: {e}");
        }
        self.vin = Some(result);
        cx.notify();
    }

    /// Reads stored, pending and permanent DTCs from `target`, falling back
    /// to UDS when the ECU rejects all three OBD services.
    ///
    /// Blocks the UI thread for up to a few seconds; move to a background
    /// task once there is a worker for J2534 I/O.
    pub fn read_fault_codes(&mut self, target: EcuAddress, cx: &mut Context<Self>) {
        let device = match self.device_for(target) {
            Ok(device) => device,
            Err(e) => {
                eprintln!("Cannot read fault codes: {e}");
                return;
            }
        };

        let mut report = DtcReport {
            target,
            codes: Vec::new(),
            errors: Vec::new(),
            uds_fallback: false,
        };
        let mut all_unsupported = true;
        for kind in DtcKind::ALL {
            match device.read_dtcs(kind) {
                Ok(codes) => {
                    all_unsupported = false;
                    report.codes.extend(codes);
                }
                Err(e) => {
                    all_unsupported &= e.is_not_supported();
                    report.errors.push((kind, e.to_string()));
                }
            }
        }

        // Some ECUs only answer UDS diagnostics.
        if all_unsupported {
            match device.read_uds_dtcs() {
                Ok(codes) => {
                    report.errors.clear();
                    report.uds_fallback = true;
                    report.codes.extend(codes);
                }
                Err(e) => eprintln!("UDS DTC read failed: {e}"),
            }
        }

        self.dtc_report = Some(report);
        cx.notify();
    }

    /// Clears DTCs on `target`. Callers must confirm with the user first.
    pub fn clear_fault_codes(&mut self, target: EcuAddress, cx: &mut Context<Self>) {
        let result = self
            .device_for(target)
            .and_then(|device| device.clear_dtcs().map_err(String::from));
        if result.is_ok() {
            // Any previous report for this ECU is now stale.
            if self.dtc_report.as_ref().is_some_and(|r| r.target == target) {
                self.dtc_report = None;
            }
        }
        self.clear_result = Some(ClearResult { target, result });
        cx.notify();
    }

    /// Forgets the last clear result, so the confirm prompt shows again.
    pub fn reset_clear_result(&mut self, cx: &mut Context<Self>) {
        self.clear_result = None;
        cx.notify();
    }
}
