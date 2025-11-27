#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Other Error: {0}")]
    OtherError(String),

    #[error("Unknown Error")]
    UnknownError,

    #[error("Slint Error: {0}")]
    SlintError(#[from] slint::PlatformError),

    #[error("Slint Event Loop Error: {0}")]
    EventLoopError(#[from] slint::EventLoopError),

    #[error("Channel Error")]
    ChannelError(String),

    #[error("UI Upgrade Failed")]
    UiUpgradeFailed,

    #[error("IO Error: {0}")]
    IOError(#[from] std::io::Error),

    #[error("Request Error: {0}")]
    RequestError(String),
}

impl From<flume::RecvError> for Error {
    fn from(err: flume::RecvError) -> Self {
        Error::ChannelError(format!("Flume Recv Error: {}", err))
    }
}

impl<T> From<flume::SendError<T>> for Error {
    fn from(err: flume::SendError<T>) -> Self {
        Error::ChannelError(format!("Flume Send Error: {}", err))
    }
}

impl From<String> for Error {
    fn from(err: String) -> Self {
        Error::OtherError(err)
    }
}

impl From<tokio::task::JoinError> for Error {
    fn from(err: tokio::task::JoinError) -> Self {
        Error::OtherError(format!("Task join error: {}", err))
    }
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        Error::RequestError(format!("Request error: {}", err))
    }
}
