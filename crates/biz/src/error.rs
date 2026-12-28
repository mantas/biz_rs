use std::fmt;

/// The error type for everything that can go wrong while configuring or
/// using a schedule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A schedule could not be built from the provided configuration, or the
    /// global schedule has not been configured yet.
    Configuration(String),
    /// A value is outside the range its type allows.
    Argument(String),
}

impl Error {
    pub(crate) fn configuration(message: impl Into<String>) -> Self {
        Error::Configuration(message.into())
    }

    pub(crate) fn argument(message: impl Into<String>) -> Self {
        Error::Argument(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Configuration(message) => write!(f, "configuration error: {message}"),
            Error::Argument(message) => write!(f, "argument error: {message}"),
        }
    }
}

impl std::error::Error for Error {}
