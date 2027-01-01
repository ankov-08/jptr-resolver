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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    fn document() -> Json {
        parse(r#"{"items":[{"name":"web-01"}],"ssh":{"port":22}}"#).unwrap()
    }

    #[test]
    fn empty_pointer_returns_root() {
        let doc = document();
        let tokens = tokenize("").unwrap();
        assert_eq!(resolve(&doc, &tokens).unwrap(), &doc);
    }

    #[test]
    fn walks_objects_and_arrays() {
        let doc = document();
        let tokens = tokenize("/items/0/name").unwrap();
        assert_eq!(resolve(&doc, &tokens).unwrap(), &Json::String("web-01".to_string()));
    }

    #[test]
    fn reports_out_of_bounds_indexes() {
        let doc = document();
        let tokens = tokenize("/items/3").unwrap();
        assert_eq!(resolve(&doc, &tokens), Err(PointerError::IndexOutOfBounds(3)));
    }

    #[test]
    fn unescapes_tilde_tokens() {
        let tokens = tokenize("/ssh~1port/name~0tag").unwrap();
        assert_eq!(tokens, vec!["ssh/port".to_string(), "name~tag".to_string()]);
    }

    #[test]
    fn rejects_pointers_without_slash() {
        assert_eq!(tokenize("items"), Err(PointerError::InvalidPointer("items".to_string())));
    }
}
