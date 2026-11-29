use super::RunError;

pub type AppError<T> = Result<T, RunError>;
