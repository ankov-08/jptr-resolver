use crate::error::PointerError;
use crate::json::Json;

pub fn tokenize(pointer: &str) -> Result<Vec<String>, PointerError> {
    if pointer.is_empty() {
        return Ok(Vec::new());
    }
    if !pointer.starts_with('/') {
        return Err(PointerError::InvalidPointer(pointer.to_string()));
    }
    pointer[1..].split('/').map(unescape).collect()
}

fn unescape(token: &str) -> Result<String, PointerError> {
    let mut out = String::with_capacity(token.len());
    let mut chars = token.chars();
    while let Some(c) = chars.next() {
        if c != '~' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('0') => out.push('~'),
            Some('1') => out.push('/'),
            other => {
                let text = other.map(String::from).unwrap_or_else(|| "~".to_string());
                return Err(PointerError::InvalidEscape(text));
            }
        }
    }
    Ok(out)
}

pub fn resolve<'a>(document: &'a Json, tokens: &[String]) -> Result<&'a Json, PointerError> {
    let mut current = document;
    for token in tokens {
        current = step(current, token)?;
    }
    Ok(current)
}

fn step<'a>(current: &'a Json, token: &str) -> Result<&'a Json, PointerError> {
    match current {
        Json::Object(_) => current.get(token).ok_or_else(|| PointerError::MissingKey(token.to_string())),
        Json::Array(items) => {
            if token == "-" {
                return Err(PointerError::IndexOutOfBounds(items.len()));
            }
            let index: usize = token.parse().map_err(|_| PointerError::InvalidIndex(token.to_string()))?;
            current.at(index).ok_or(PointerError::IndexOutOfBounds(index))
        }
        other => Err(PointerError::TypeMismatch(other.kind())),
    }
}
