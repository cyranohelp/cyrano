use std::fmt;

/// A storage that could not be read or written, with a message for the
/// operator. The client gets a `serverError`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageFailure(pub String);

impl fmt::Display for StorageFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for StorageFailure {}
