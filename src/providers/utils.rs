use crate::repositories::repository_error::RepositoryError;

pub fn parse_insert_error(error: sqlx::Error, identifier: String) -> RepositoryError {
    if let Some(db_error) = error.as_database_error()
        && db_error.is_unique_violation()
    {
        return RepositoryError::AlreadyExists(identifier);
    }

    map_to_failed_query(error)
}

pub fn map_to_failed_query(error: sqlx::Error) -> RepositoryError {
    RepositoryError::FailedQuery(error.into())
}
