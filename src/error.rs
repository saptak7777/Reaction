#[derive(Debug)]
pub enum ReactionError {
    InvalidConfiguration(String),
    RawInputNotAvailable,
    PlatformNotSupported,
    GamepadNotFound(crate::types::GamepadId),
    ConfigLoadError(String),
}

impl std::fmt::Display for ReactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::InvalidConfiguration(msg) => write!(f, "Invalid config: {msg}"),
            Self::RawInputNotAvailable => write!(f, "Raw input not available"),
            Self::PlatformNotSupported => write!(f, "Platform not supported"),
            Self::GamepadNotFound(id) => write!(f, "Gamepad {id:?} not found"),
            Self::ConfigLoadError(msg) => write!(f, "Config load error: {msg}"),
        }
    }
}

impl std::error::Error for ReactionError {}

pub type Result<T> = std::result::Result<T, ReactionError>;
