//! Vehicle catalogue: manufacturer → make → model → engine → ECUs.
//!
//! The entries below are SAMPLE DATA to drive the UI. ECU addresses are
//! limited to the SAE J1979 powertrain pair (0x7E0/0x7E8, 0x7E1/0x7E9) until
//! real per-platform address tables are added. Longer term this should load
//! from a data file rather than be compiled in.

use crate::j2534::device::EcuAddress;

pub struct Manufacturer {
    pub name: &'static str,
    /// Two-letter badge shown in the sidebar.
    pub badge: &'static str,
    pub makes: &'static [Make],
}

pub struct Make {
    pub name: &'static str,
    pub models: &'static [Model],
}

pub struct Model {
    pub name: &'static str,
    pub years: &'static str,
    pub engines: &'static [Engine],
}

pub struct Engine {
    pub name: &'static str,
    /// Engine family / code, e.g. "EA288".
    pub code: &'static str,
    pub ecus: &'static [EcuDef],
}

pub struct EcuDef {
    pub name: &'static str,
    pub address: EcuAddress,
}

const ENGINE_ECU: EcuDef = EcuDef {
    name: "Engine control module",
    address: EcuAddress::OBD_ENGINE,
};
const TRANSMISSION_ECU: EcuDef = EcuDef {
    name: "Transmission control module",
    address: EcuAddress::OBD_TRANSMISSION,
};

const POWERTRAIN: &[EcuDef] = &[ENGINE_ECU, TRANSMISSION_ECU];
const ENGINE_ONLY: &[EcuDef] = &[ENGINE_ECU];

const fn engine(name: &'static str, code: &'static str, ecus: &'static [EcuDef]) -> Engine {
    Engine { name, code, ecus }
}

pub static MANUFACTURERS: &[Manufacturer] = &[
    Manufacturer {
        name: "Volkswagen Group",
        badge: "VW",
        makes: &[
            Make {
                name: "Volkswagen",
                models: &[Model {
                    name: "Golf Mk7",
                    years: "2013–2020",
                    engines: &[
                        engine("1.4 TSI", "EA211", POWERTRAIN),
                        engine("2.0 TDI", "EA288", POWERTRAIN),
                    ],
                }],
            },
            Make {
                name: "Audi",
                models: &[Model {
                    name: "A3 (8V)",
                    years: "2012–2020",
                    engines: &[
                        engine("1.4 TFSI", "EA211", POWERTRAIN),
                        engine("2.0 TDI", "EA288", POWERTRAIN),
                    ],
                }],
            },
            Make {
                name: "Škoda",
                models: &[Model {
                    name: "Octavia Mk3",
                    years: "2013–2020",
                    engines: &[engine("2.0 TDI", "EA288", POWERTRAIN)],
                }],
            },
        ],
    },
    Manufacturer {
        name: "BMW",
        badge: "BM",
        makes: &[
            Make {
                name: "BMW",
                models: &[Model {
                    name: "3 Series (F30)",
                    years: "2012–2019",
                    engines: &[
                        engine("320d", "B47", POWERTRAIN),
                        engine("330i", "B48", POWERTRAIN),
                    ],
                }],
            },
            Make {
                name: "MINI",
                models: &[Model {
                    name: "Cooper (F56)",
                    years: "2014–2023",
                    engines: &[engine("1.5", "B38", POWERTRAIN)],
                }],
            },
        ],
    },
    Manufacturer {
        name: "Ford",
        badge: "Fd",
        makes: &[Make {
            name: "Ford",
            models: &[
                Model {
                    name: "Fiesta Mk8",
                    years: "2017–2023",
                    engines: &[engine("1.0 EcoBoost", "Fox", POWERTRAIN)],
                },
                Model {
                    name: "Focus Mk4",
                    years: "2018–2025",
                    engines: &[engine("1.5 EcoBlue", "Panther", POWERTRAIN)],
                },
            ],
        }],
    },
    Manufacturer {
        name: "Stellantis",
        badge: "St",
        makes: &[
            Make {
                name: "Peugeot",
                models: &[Model {
                    name: "208 (P21)",
                    years: "2019–",
                    engines: &[engine("1.2 PureTech", "EB2", POWERTRAIN)],
                }],
            },
            Make {
                name: "Vauxhall",
                models: &[Model {
                    name: "Corsa F",
                    years: "2019–",
                    engines: &[engine("1.2 Turbo", "EB2", POWERTRAIN)],
                }],
            },
        ],
    },
    Manufacturer {
        name: "Mercedes-Benz",
        badge: "MB",
        makes: &[Make {
            name: "Mercedes-Benz",
            models: &[Model {
                name: "C-Class (W205)",
                years: "2014–2021",
                engines: &[engine("C220d", "OM654", POWERTRAIN)],
            }],
        }],
    },
    Manufacturer {
        name: "Toyota",
        badge: "To",
        makes: &[Make {
            name: "Toyota",
            models: &[Model {
                name: "Yaris (XP210)",
                years: "2020–",
                engines: &[engine("1.5 Hybrid", "M15A", ENGINE_ONLY)],
            }],
        }],
    },
];
