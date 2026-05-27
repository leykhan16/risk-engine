// crates/storage/src/error.rs

use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Decimal parse error: {0}")]
    DecimalParse(String),

    #[error("UUID parse error: {0}")]
    UuidParse(String),
}
