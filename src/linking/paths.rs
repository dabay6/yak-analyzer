//! The one form both sides of an HTTP link are brought to before they are compared (yak-graph spec
//! LINK-2).
//!
//! The scheme, the host, the query and the fragment are dropped; the path is split on `/`, and empty
//! segments are dropped; a segment that holds a placeholder, in any style, or a template's hole is one
//! parameter; and every other segment compares without regard to letter case. A template whose hole
//! comes before the first constant `/`, as `${base}/items`, is a base URL and a path: the hole and what
//! comes before it are dropped. A template with a hole and no constant `/` after it could be any path,
//! so it has no form, and its end is unknown. Every other hole stands within its segment.
//!
//! Flask's placeholders, `<id>` and `<int:id>`, are one parameter each; Flask's `<path:p>` and
//! `FastAPI`'s `{p:path}` span segments, and a route's path with one reaches a call's path with one or
//! more segments in its place (yak-graph Python spec LNK-1).

#[cfg(test)]
mod tests;

use crate::facts::{Piece, Value};

/// A constant `/`.
const SLASH: Token = Token::Character('/');

/// A path in the form both sides are compared in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Path(pub Vec<Segment>);

/// One segment of a path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Segment {
    /// Constant text, in lower case.
    Constant(String),
    /// A placeholder or a template's hole.
    Parameter,
    /// A placeholder that spans one or more segments, as `<path:p>` or `{p:path}`.
    Spanning,
}

/// A constant character of a string's value, or one of a template's holes.
#[derive(Clone, Copy, PartialEq)]
enum Token {
    /// A constant character.
    Character(char),
    /// A part known only at run time.
    Hole,
}

/// The form of a string's value, or nothing when it has none: a value from run time, or a template
/// that could be any path.
pub fn form(value: &Value) -> Option<Path> {
    path(&tokens(value)?)
}

/// Whether a value has no host: it is a constant or a template with no scheme, no `//` host and no hole
/// before its first constant `/`, as `/api/items` or `api/items` (yak-graph Python spec LNK-2).
pub fn hostless(value: &Value) -> bool {
    tokens(value).is_some_and(|tokens| {
        let slash = tokens.iter().position(|token| *token == SLASH);

        scheme(&tokens).is_none()
            && !tokens.starts_with(&[SLASH, SLASH])
            && !tokens[..slash.unwrap_or(tokens.len())].contains(&Token::Hole)
    })
}

/// A value's constant characters and holes, or nothing for a value from run time.
fn tokens(value: &Value) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();

    match value {
        Value::Constant(text) => tokens.extend(text.chars().map(Token::Character)),
        Value::Template(pieces) => {
            for piece in pieces {
                match piece {
                    Piece::Literal(text) => tokens.extend(text.chars().map(Token::Character)),
                    Piece::Hole => tokens.push(Token::Hole),
                }
            }
        }
        Value::Unknown => return None,
    }

    Some(tokens)
}

/// Whether a call's path reaches a route's: each segment the same, the route's spanning parameter taking
/// one or more of the call's segments.
pub fn reaches(call: &Path, route: &Path) -> bool {
    spans(&call.0, &route.0)
}

/// Whether the call's segments reach the route's.
fn spans(call: &[Segment], route: &[Segment]) -> bool {
    match route.split_first() {
        None => call.is_empty(),
        Some((Segment::Spanning, rest)) => (1..=call.len()).any(|taken| spans(&call[taken..], rest)),
        Some((segment, rest)) => call
            .split_first()
            .is_some_and(|(first, others)| first == segment && spans(others, rest)),
    }
}

/// The form of several values joined, outermost first, as a route's prefixes and its template; nothing
/// when one of them has none.
pub fn joined<'v>(values: impl IntoIterator<Item = &'v Value>) -> Option<Path> {
    let mut segments = Vec::new();

    for value in values {
        segments.extend(form(value)?.0);
    }

    Some(Path(segments))
}

/// The form of a value's characters and holes.
fn path(tokens: &[Token]) -> Option<Path> {
    // The query and the fragment are dropped.
    let end = tokens
        .iter()
        .position(|token| matches!(token, Token::Character('?' | '#')))
        .unwrap_or(tokens.len());
    let mut tokens = &tokens[..end];
    let mut host = false;

    // The scheme is dropped, and the host after it, which runs to the next `/`.
    if let Some(length) = scheme(tokens) {
        tokens = &tokens[length..];
        host = true;
    } else if tokens.starts_with(&[SLASH, SLASH]) {
        tokens = &tokens[2..];
        host = true;
    }

    let slash = tokens.iter().position(|token| *token == SLASH);
    let based = tokens[..slash.unwrap_or(tokens.len())].contains(&Token::Hole);

    if host || based {
        match slash {
            Some(at) => tokens = &tokens[at..],
            // A hole no constant `/` bounds could be any path.
            None if based => return None,
            None => tokens = &[],
        }
    }

    Some(Path(
        tokens
            .split(|token| *token == SLASH)
            .filter(|segment| !segment.is_empty())
            .map(segment)
            .collect(),
    ))
}

/// The length of a scheme and the `://` after it at the start of a value, as `https://`.
fn scheme(tokens: &[Token]) -> Option<usize> {
    let colon = tokens.iter().position(|token| {
        !matches!(token, Token::Character(character) if character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.'))
    })?;
    let letter = matches!(tokens.first(), Some(Token::Character(first)) if first.is_ascii_alphabetic());

    (letter && tokens[colon..].starts_with(&[Token::Character(':'), SLASH, SLASH])).then_some(colon + 3)
}

/// A segment's form: a spanning parameter when it is a placeholder that spans segments, a parameter when
/// it holds a hole or another placeholder, else its text in lower case.
fn segment(tokens: &[Token]) -> Segment {
    let text: Option<String> = tokens
        .iter()
        .map(|token| match token {
            Token::Character(character) => Some(*character),
            Token::Hole => None,
        })
        .collect();

    match text {
        Some(text) if is_spanning(&text) => Segment::Spanning,
        Some(text) if !is_placeholder(&text) => Segment::Constant(text.to_lowercase()),
        _ => Segment::Parameter,
    }
}

/// Whether a segment's text is a placeholder: a `{` with a `}` after it, as `{id}` or `{id:int}`, a `<`
/// with a `>` after it, as `<id>` or `<int:id>`, or a `:` at its start, as `:id`.
fn is_placeholder(text: &str) -> bool {
    text.starts_with(':')
        || text.find('{').is_some_and(|open| text[open..].contains('}'))
        || text.find('<').is_some_and(|open| text[open..].contains('>'))
}

/// Whether a segment's text is a placeholder that spans segments: Flask's `<path:p>` or `FastAPI`'s
/// `{p:path}`.
fn is_spanning(text: &str) -> bool {
    (text.starts_with("<path:") && text.ends_with('>')) || (text.starts_with('{') && text.ends_with(":path}"))
}
