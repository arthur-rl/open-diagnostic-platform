//! UI navigation state shared by the sidebar, function panel and results panel.
//!
//! Lives in its own entity so every view can observe it without the views
//! holding references to each other.

use crate::j2534::device::EcuAddress;
use crate::vehicles::{Engine, Make, Manufacturer, Model, MANUFACTURERS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    GenericObd,
    /// Index into [`MANUFACTURERS`].
    Manufacturer(usize),
    Settings,
}

/// A diagnostic function the user can run against an ECU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    ReadFaultCodes,
    ClearFaultCodes,
    LiveData,
}

impl Function {
    pub const ALL: [Function; 3] = [
        Function::ReadFaultCodes,
        Function::ClearFaultCodes,
        Function::LiveData,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Function::ReadFaultCodes => "Read fault codes",
            Function::ClearFaultCodes => "Clear fault codes",
            Function::LiveData => "Live data",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Function::ReadFaultCodes => "Stored, pending and permanent DTCs",
            Function::ClearFaultCodes => "Erase DTCs and freeze-frame data",
            Function::LiveData => "Coming soon",
        }
    }

    pub fn is_available(self) -> bool {
        !matches!(self, Function::LiveData)
    }
}

/// The ECU that functions currently run against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub name: &'static str,
    pub address: EcuAddress,
}

/// Progress through the manufacturer drill-down. Each level is an index into
/// the level above; clearing a level clears everything below it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VehiclePath {
    pub make: Option<usize>,
    pub model: Option<usize>,
    pub engine: Option<usize>,
    pub ecu: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Navigation {
    pub section: Section,
    pub vehicle: VehiclePath,
    pub function: Option<Function>,
}

impl Navigation {
    pub fn new() -> Self {
        Self {
            section: Section::GenericObd,
            vehicle: VehiclePath::default(),
            function: None,
        }
    }

    pub fn select_section(&mut self, section: Section) {
        if self.section != section {
            self.section = section;
            self.vehicle = VehiclePath::default();
            self.function = None;
        }
    }

    pub fn select_make(&mut self, ix: usize) {
        self.vehicle = VehiclePath {
            make: Some(ix),
            ..Default::default()
        };
        self.function = None;
    }

    pub fn select_model(&mut self, ix: usize) {
        self.vehicle.model = Some(ix);
        self.vehicle.engine = None;
        self.vehicle.ecu = None;
        self.function = None;
    }

    pub fn select_engine(&mut self, ix: usize) {
        self.vehicle.engine = Some(ix);
        self.vehicle.ecu = None;
        self.function = None;
    }

    pub fn select_ecu(&mut self, ix: usize) {
        self.vehicle.ecu = Some(ix);
        self.function = None;
    }

    /// Steps back one level in the drill-down.
    pub fn back(&mut self) {
        self.function = None;
        let v = &mut self.vehicle;
        if v.ecu.take().is_none() && v.engine.take().is_none() && v.model.take().is_none() {
            v.make = None;
        }
    }

    pub fn manufacturer(&self) -> Option<&'static Manufacturer> {
        match self.section {
            Section::Manufacturer(ix) => MANUFACTURERS.get(ix),
            _ => None,
        }
    }

    pub fn make(&self) -> Option<&'static Make> {
        self.manufacturer()?.makes.get(self.vehicle.make?)
    }

    pub fn model(&self) -> Option<&'static Model> {
        self.make()?.models.get(self.vehicle.model?)
    }

    pub fn engine(&self) -> Option<&'static Engine> {
        self.model()?.engines.get(self.vehicle.engine?)
    }

    /// The ECU functions should run against, if one is selected.
    pub fn target(&self) -> Option<Target> {
        match self.section {
            Section::GenericObd => Some(Target {
                name: "Engine (generic OBD)",
                address: EcuAddress::OBD_ENGINE,
            }),
            Section::Manufacturer(_) => {
                let ecu = self.engine()?.ecus.get(self.vehicle.ecu?)?;
                Some(Target {
                    name: ecu.name,
                    address: ecu.address,
                })
            }
            Section::Settings => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_walks_up_one_level_at_a_time() {
        let mut nav = Navigation::new();
        nav.select_section(Section::Manufacturer(0));
        nav.select_make(0);
        nav.select_model(0);
        nav.select_engine(0);
        nav.select_ecu(0);
        assert!(nav.target().is_some());

        nav.back();
        assert_eq!(nav.vehicle.ecu, None);
        assert!(nav.vehicle.engine.is_some());
        nav.back();
        nav.back();
        nav.back();
        assert_eq!(nav.vehicle, VehiclePath::default());
    }

    #[test]
    fn changing_section_resets_path() {
        let mut nav = Navigation::new();
        nav.select_section(Section::Manufacturer(0));
        nav.select_make(0);
        nav.select_section(Section::Manufacturer(1));
        assert_eq!(nav.vehicle, VehiclePath::default());
    }
}
