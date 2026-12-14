#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionStatus {
    Disconnected,
    Discovering,
    Connecting,
    /// Adapter opened and CAN channel ready. `vehicle_detected` is false when
    /// the adapter reports a voltage too low to be plugged into a vehicle.
    Connected { vehicle_detected: bool },
    ConnectionFailed(String),
}

impl ConnectionStatus {
    pub fn is_connected(&self) -> bool {
        matches!(self, ConnectionStatus::Connected { .. })
    }

    pub fn display_text(&self) -> &str {
        match self {
            ConnectionStatus::Disconnected => "Not connected",
            ConnectionStatus::Discovering => "Searching for diagnostic interfaces...",
            ConnectionStatus::Connecting => "Connecting to diagnostic interface...",
            ConnectionStatus::Connected {
                vehicle_detected: true,
            } => "Connected to vehicle",
            ConnectionStatus::Connected {
                vehicle_detected: false,
            } => "Interface connected, no vehicle detected",
            ConnectionStatus::ConnectionFailed(_) => "Unable to connect to diagnostic interface",
        }
    }

    pub fn error_message(&self) -> Option<&str> {
        match self {
            ConnectionStatus::ConnectionFailed(error) => Some(error),
            _ => None,
        }
    }
}
