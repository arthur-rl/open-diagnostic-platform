use super::types::ObdPid;

pub fn decode_pid(pid: &ObdPid, data: &[u8]) -> Result<f32, String> {
    match pid {
        ObdPid::EngineRpm => {
            if data.len() < 4 {
                return Err("Data incomplete".to_string());
            }
            let high_byte = data[2] as u16;
            let low_byte = data[3] as u16;
            let combined = (high_byte << 8 | low_byte) as f32;

            let value = combined / 4.0;
            Ok(value)
        }
        ObdPid::CoolantTemperature => {
            if data.len() < 3 {
                return Err("Data incomplete".to_string());
            }
            let temperature = data[2] as f32 - 40.0;
            Ok(temperature)
        }
        ObdPid::VehicleSpeed => {
            if data.len() < 3 {
                return Err("Data incomplete".to_string());
            }
            let speed = data[2] as f32;
            Ok(speed)
        }
        ObdPid::BatteryVoltage => {
            let high_byte = data[2] as u16;
            let low_byte = data[3] as u16;

            let voltage = (high_byte * 256) + low_byte;

            Ok(voltage as f32 / 1000.0)
        }
        _ => Err("PID not implemented yet".to_string()),
    }
}
