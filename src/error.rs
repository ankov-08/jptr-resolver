use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum PointerError {
    UnexpectedEnd,
    UnexpectedCharacter(char),
    TrailingCharacters,
    InvalidLiteral(String),
    InvalidNumber(String),
    InvalidEscape(String),
    InvalidPointer(String),
    MissingKey(String),
    InvalidIndex(String),
    IndexOutOfBounds(usize),
    TypeMismatch(&'static str),
    ReadFailed(String),
}

impl fmt::Display for PointerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PointerError::UnexpectedEnd => write!(f, "unexpected end of input"),
            PointerError::UnexpectedCharacter(c) => write!(f, "unexpected character {:?}", c),
            PointerError::TrailingCharacters => write!(f, "trailing characters after the document"),
            PointerError::InvalidLiteral(word) => write!(f, "expected the literal {}", word),
            PointerError::InvalidNumber(text) => write!(f, "invalid number {:?}", text),
            PointerError::InvalidEscape(text) => write!(f, "invalid escape sequence {:?}", text),
            PointerError::InvalidPointer(text) => {
                write!(f, "pointer must be empty or start with a slash: {:?}", text)
            }
            PointerError::MissingKey(key) => write!(f, "no member named {:?}", key),
            PointerError::InvalidIndex(text) => write!(f, "array index {:?} is not a number", text),
            PointerError::IndexOutOfBounds(index) => write!(f, "index {} is out of bounds", index),
            PointerError::TypeMismatch(kind) => write!(f, "cannot descend into {}", kind),
            PointerError::ReadFailed(message) => write!(f, "cannot read document: {}", message),
        }
    }
}

impl std::error::Error for PointerError {}
