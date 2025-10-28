use std::fmt::Display;

#[derive(Debug)]
pub enum InputError {
    NegativeValue,
}

impl Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InputError::NegativeValue => write!(f, "negative value"),
        }
    }
}

impl std::error::Error for InputError {}
