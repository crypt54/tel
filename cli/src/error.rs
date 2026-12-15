use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("key error")]
    KeyError(#[from] aws_lc_rs::error::Unspecified),

    #[error("wincode read error")]
    WincodeReadError(#[from] wincode::error::ReadError),

    #[error("wincode write error")]
    WincodeWriteError(#[from] wincode::error::WriteError),
}
