use std::fmt::Display;

use crate::domain::models::InputError;

#[derive(Debug)]
pub enum PosixError {
    UserError(String),
}

impl PosixError {
    pub fn exit_code(&self) -> i32 {
        match self {
            PosixError::UserError(_) => 5,
        }
    }

    pub fn error_message(&self) -> String {
        self.to_string()
    }
}

impl Display for PosixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PosixError::UserError(message) => write!(f, "user error: {message}"),
        }
    }
}

impl std::error::Error for PosixError {}

impl From<InputError> for PosixError {
    fn from(value: InputError) -> Self {
        PosixError::UserError(value.to_string())
    }
}
