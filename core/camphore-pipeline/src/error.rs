use std::fmt;

/// Why the pipeline gave no image. `Display` gives the detail for developers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipelineError {
    /// The stages or their settings do not fit together.
    Setup(String),
    /// The input is not what the first stage takes.
    Input(String),
    Stage {
        stage: &'static str,
        message: String,
    },
}

impl PipelineError {
    /// A message that can be shown to the user.
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::Setup(_) => "Camphore cannot process photos with these settings.",
            Self::Input(_) | Self::Stage { .. } => "This photo could not be processed.",
        }
    }
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Setup(message) => write!(f, "pipeline setup: {message}"),
            Self::Input(message) => write!(f, "pipeline input: {message}"),
            Self::Stage { stage, message } => write!(f, "stage {stage}: {message}"),
        }
    }
}

impl std::error::Error for PipelineError {}
