use thiserror::Error;

use crate::interpreter;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Parser error: {0}")]
    Parser(#[from] pest::error::Error<crate::dsl::parser::Rule>),
    #[error("Interpreter error: {0}")]
    Interpreter(#[from] interpreter::error::Error),
    #[error("Interpreter error: {0}")]
    Message(String),
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Message(s)
    }
}
