use std::fmt;

/// Why a DNG file cannot be used. `Display` gives the detail for developers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DngError {
    NotADng(String),
    /// A valid file, but of a kind that Camphore does not read.
    NotSupported(String),
    Broken(String),
    /// The files do not belong to one burst.
    Burst(String),
}

impl DngError {
    /// A message that can be shown to the user.
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::NotADng(_) => "This is not a DNG file.",
            Self::NotSupported(_) => "Camphore cannot read this kind of DNG file.",
            Self::Broken(_) => "This DNG file is damaged.",
            Self::Burst(_) => "These photos do not belong together.",
        }
    }
}

impl fmt::Display for DngError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotADng(message) => write!(f, "not a DNG file: {message}"),
            Self::NotSupported(message) => write!(f, "not supported: {message}"),
            Self::Broken(message) => write!(f, "broken file: {message}"),
            Self::Burst(message) => write!(f, "not one burst: {message}"),
        }
    }
}

impl std::error::Error for DngError {}
