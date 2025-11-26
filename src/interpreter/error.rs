use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Undefined variable: {0}")]
    UndefinedVariable(String),
    #[error("Type mismatch: expected {expected}, found {found}")]
    TypeMismatch { expected: String, found: String },
    #[error("Unknown property of CurCell: {0}")]
    UnknownProperty(String),
}
