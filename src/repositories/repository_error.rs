use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("data store is in an unknown state: {0}")]
    UnknownState(String),
    #[error("provided entity {0} already exists in the data store")]
    AlreadyExists(String),
    #[error("entity with given id {0} does not exist")]
    NotFound(String),
    #[error("query failed with an error")]
    FailedQuery(#[source] Box<dyn Error + Send + Sync>),
    #[error("corrupted data")]
    CorruptedData(#[source] Box<dyn Error + Send + Sync>),
}
