#[cfg(windows)]
use winreg::RegKey;
#[cfg(windows)]
use winreg::enums::*;

#[derive(Clone)]
pub struct J2534DriverInfo {
    pub name: String,
    pub vendor: String,
    pub dll_path: String,
}

pub struct J2534Manager {
    drivers: Vec<J2534DriverInfo>,
}

impl J2534Manager {
    pub fn new() -> Self {
        let drivers = vec![];

        Self { drivers }
    }
    pub fn get_drivers(&self) -> &[J2534DriverInfo] {
        &self.drivers
    }
    #[cfg(windows)]
    pub fn discover_drivers(&mut self) -> Result<(), String> {
        self.drivers.clear();

        let registry = RegKey::predef(HKEY_LOCAL_MACHINE);
        let registry_subkey = registry
            .open_subkey("SOFTWARE\\PassThruSupport.04.04".to_string())
            .map_err(|e| e.to_string())?;

        let j2534_drivers = registry_subkey.enum_keys();

        for j2534_driver in j2534_drivers {
            let driver_name = j2534_driver.map_err(|e| e.to_string())?;
            let driver_key = registry_subkey
                .open_subkey(&driver_name)
                .map_err(|e| e.to_string())?;
            let dll_path: String = driver_key
                .get_value("FunctionLibrary")
                .map_err(|e| e.to_string())?;
            let name: String = driver_key.get_value("Name").map_err(|e| e.to_string())?;
            let vendor: String = driver_key.get_value("Vendor").map_err(|e| e.to_string())?;

            let driver = J2534DriverInfo {
                name,
                vendor,
                dll_path,
            };

            self.drivers.push(driver);
        }

        Ok(())
    }
}
