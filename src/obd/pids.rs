use super::types::ObdPid;

impl ObdPid {
    pub fn request_bytes(&self) -> [u8; 2] {
        match self {
            ObdPid::EngineRpm => [0x01, 0x0C],
            ObdPid::CoolantTemperature => [0x01, 0x05],
            ObdPid::VehicleSpeed => [0x01, 0x0D],
            ObdPid::BatteryVoltage => [0x01, 0x42],
            ObdPid::ChassisNumber => [0x09, 0x02],
        }
    }

    /// Returns a human-readable name.
    pub fn name(&self) -> &'static str {
        match self {
            ObdPid::EngineRpm => "Engine RPM",
            ObdPid::CoolantTemperature => "Coolant Temperature",
            ObdPid::VehicleSpeed => "Vehicle Speed",
            ObdPid::BatteryVoltage => "Battery Voltage",
            ObdPid::ChassisNumber => "VIN",
        }
    }
}
