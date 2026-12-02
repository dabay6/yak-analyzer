//! Plain CSS, read for duplication: a stylesheet's text, or a Vue component's plain-CSS style block's,
//! split into its rule lists, each rule with the digests of its form, its size and its place; and the
//! stylesheets of a reading, read by a path of their own (duplication in Vue templates and CSS spec
//! READ-1 to READ-6, RULE-1 to RULE-5, BIG-1, TELL-2, TELL-3).
//!
//! A copy is a run of rules of one rule list: a stylesheet's or style block's top level, or the block
//! of a grouping at-rule (`@media`, `@supports`, `@container`, `@layer`, `@scope` or
//! `@starting-style`). The reader is the analyzer's own and small. It splits a text into tokens as the
//! CSS Syntax Module Level 3 does, and reads rules from them, keeping what CSS's error recovery keeps.
//!
//! A rule's form is written as the reader meets it: a sign for each part of its structure, and each
//! text it compares after its length, so that no two forms run together. A rule's context, the
//! grouping at-rules around it, begins its form, so runs in different contexts never match. A style
//! rule's selectors and a `@keyframes` rule's name are free: its digest holds a mark in their place,
//! and its exact form holds them as they are (spec TELL-2, TELL-3).

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;

use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, DIGEST, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::notice::Notice;
use crate::tree::Tree;

/// The kind of the notice for a template, style block or stylesheet that can't be read (spec READ-4).
pub const UNREADABLE: &str = "duplication-block-not-read";

/// How deep blocks may nest before a text can't be read (spec READ-6).
const DEPTH: usize = 256;

/// The at-rules whose block is a rule list, which is a context for the rules in it (spec RULE-1).
const GROUPING: [&str; 6] = ["media", "supports", "container", "layer", "scope", "starting-style"];

/// The at-rules whose block holds declarations, which are compared as a style rule's are (spec RULE-4).
const DECLARING: [&str; 9] = [
    "font-face",
    "page",
    "property",
    "counter-style",
    "font-palette-values",
    "font-feature-values",
    "viewport",
    "position-try",
    "view-transition",
];

/// The at-rules that never join a run.
const ALONE: [&str; 3] = ["import", "charset", "namespace"];

/// What a form holds in place of a free part (spec TELL-3).
const MARK: u8 = b'*';

/// Why a block was never closed.
const UNCLOSED: &str = "a block is opened and never closed";

/// Why blocks nest too deep.
const DEEP: &str = "blocks nest more than 256 deep";

/// What reading the stylesheets for duplication found (spec READ-1, READ-4, READ-5).
#[derive(Debug, Default)]
pub struct Sheets {
    /// The rule lists of each stylesheet that was read, by its path.
    pub lists: BTreeMap<String, Vec<List>>,
    /// A notice for each stylesheet that could not be read.
    pub unread: Vec<Notice>,
    /// The digest of the text of each stylesheet read from its tree, by its path (spec TELL-4).
    pub texts: BTreeMap<String, [u8; DIGEST]>,
}

/// Why a text can't be read as plain CSS, with the line where reading stopped (spec READ-4, READ-6).
#[derive(Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// The line, counted from one.
    pub line: usize,
    /// Why, as words that can end a sentence.
    pub why: &'static str,
}

/// Reads every stylesheet of the list that is not data or generated, where duplication is looked for,
/// and none otherwise. A stylesheet that can't be read gets a notice and holds no copy; it never stops
/// the run, and stays in the file list (spec READ-1, READ-2, READ-4, READ-5).
pub fn read(
    tree: &Tree,
    files: &[File],
    data: &BTreeSet<String>,
    generated: &BTreeSet<String>,
    lens: Option<&Lens>,
) -> Sheets {
    let mut sheets = Sheets::default();

    if lens.is_none() {
        return sheets;
    }

    for file in files.iter().filter(|file| {
        matches!(file.kind, Kind::Style) && !data.contains(&file.path) && !generated.contains(&file.path)
    }) {
        let path = &file.path;
        let unread = |why: &str| {
            Notice::new(
                UNREADABLE,
                Some(path.clone()),
                format!("The stylesheet {why}, so it is not looked at for duplication."),
            )
        };
        let owned = match tree.read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                sheets.unread.push(unread("was gone by the time it was read"));

                continue;
            }
            Err(error) => {
                sheets.unread.push(unread(&format!("can't be read ({error})")));

                continue;
            }
        };
        // A byte-order mark at the start of a file is passed over, as a script's is.
        let bytes = owned.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&owned);

        sheets.texts.insert(path.clone(), forms::text_digest(bytes));

        let Ok(text) = std::str::from_utf8(bytes) else {
            sheets.unread.push(unread("is not valid UTF-8"));

            continue;
        };

        match lists(text) {
            Ok(lists) => {
                sheets.lists.insert(path.clone(), lists);
            }
            Err(Unreadable { line, why }) => {
                sheets.unread.push(unread(&format!(
                    "can't be read as plain CSS from line {line}, where {why}"
                )));
            }
        }
    }

    sheets
}

/// The rule lists of a text of plain CSS, the lists inside a rule before the list that holds it and the
/// top level last, each rule with its digests, its size and its place; or why the text can't be read
/// (spec READ-4, READ-6, RULE-1 to RULE-4, BIG-1).
pub fn lists(text: &str) -> Result<Vec<List>, Unreadable> {
    let tokens = tokens(text);
    let lines = Lines::of(text);
    let pairs = pairs(&tokens, &lines)?;
    let count = tokens.len();
    let mut reader = Reader {
        text,
        tokens,
        pairs,
        lines,
        lists: Vec::new(),
    };

    reader.rules(0, count, &[]);

    Ok(reader.lists)
}

/// What a token is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    /// A name, such as `color` or `--gap`.
    Ident,
    /// A name and the `(` after it, such as `rgb(`.
    Function,
    /// `@` and a name, such as `@media`.
    AtKeyword,
    /// `#` and a name, such as `#fff`.
    Hash,
    /// A quoted string, its quotes included.
    Quoted,
    /// An unquoted `url(…)`, whole.
    Url,
    /// A number, a percentage or a dimension, such as `2`, `50%` or `1.5rem`.
    Number,
    /// Any other character, such as `.`, `>` or `!`.
    Delim,
    /// `:`.
    Colon,
    /// `;`.
    Semicolon,
    /// `,`.
    Comma,
    /// `(`, `[` or `{`.
    Open(u8),
    /// `)`, `]` or `}`.
    Close(u8),
}

/// One token: what it is, and its first byte and the byte after its last in the text.
#[derive(Clone, Copy, Debug)]
struct Token {
    /// What it is.
    sort: Sort,
    /// Its first byte.
    start: usize,
    /// The byte after its last.
    end: usize,
}

/// The tokens of a text, white space and comments left out (CSS Syntax Module Level 3, section 4).
fn tokens(text: &str) -> Vec<Token> {
    let mut scanner = Scanner {
        bytes: text.as_bytes(),
        at: 0,
    };
    let mut found = Vec::new();

    while let Some(byte) = scanner.peek(0) {
        let start = scanner.at;

        if let Some(sort) = scanner.next(byte) {
            found.push(Token {
                sort,
                start,
                end: scanner.at,
            });
        }
    }

    found
}

/// A place in a text's bytes, as the tokens are read from it.
struct Scanner<'t> {
    /// The text's bytes.
    bytes: &'t [u8],
    /// The place.
    at: usize,
}

impl Scanner<'_> {
    /// The byte the number given of bytes past the place, where the text holds one.
    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.at + ahead).copied()
    }

    /// Whether the bytes from the place on begin with the text given.
    fn sees(&self, text: &str) -> bool {
        self.bytes[self.at..].starts_with(text.as_bytes())
    }

    /// Passes over the token, the white space or the comment at the place, which begins with the byte
    /// given, and gives what the token is; none for white space or a comment.
    fn next(&mut self, byte: u8) -> Option<Sort> {
        if byte.is_ascii_whitespace() {
            self.at += 1;

            return None;
        }

        if self.sees("/*") {
            // A comment never closed runs to the end of the text, as CSS reads one.
            self.at = self.bytes[self.at + 2..]
                .windows(2)
                .position(|pair| pair == b"*/")
                .map_or(self.bytes.len(), |found| self.at + 2 + found + 2);

            return None;
        }

        let sort = match byte {
            b'"' | b'\'' => {
                self.quoted(byte);

                Sort::Quoted
            }
            _ if self.starts_number() => {
                self.number();

                Sort::Number
            }
            _ if self.sees("<!--") || self.sees("-->") => {
                self.at += if byte == b'<' { 4 } else { 3 };

                Sort::Delim
            }
            _ if self.starts_name(0) => self.word(),
            b'#' if self.name_byte(1) => {
                self.at += 1;
                self.name();

                Sort::Hash
            }
            b'@' if self.starts_name(1) => {
                self.at += 1;
                self.name();

                Sort::AtKeyword
            }
            b'(' | b'[' | b'{' => {
                self.at += 1;

                Sort::Open(byte)
            }
            b')' | b']' | b'}' => {
                self.at += 1;

                Sort::Close(byte)
            }
            b':' => {
                self.at += 1;

                Sort::Colon
            }
            b';' => {
                self.at += 1;

                Sort::Semicolon
            }
            b',' => {
                self.at += 1;

                Sort::Comma
            }
            _ => {
                self.at += 1;

                Sort::Delim
            }
        };

        Some(sort)
    }

    /// Whether the byte the number given of bytes past the place begins a name's first character: a
    /// letter, `_`, a character past ASCII, or an escape.
    fn name_begins(&self, ahead: usize) -> bool {
        match self.peek(ahead) {
            Some(b'\\') => !matches!(self.peek(ahead + 1), None | Some(b'\n' | b'\r' | 0x0C)),
            Some(byte) => byte.is_ascii_alphabetic() || byte == b'_' || byte >= 0x80,
            None => false,
        }
    }

    /// Whether the byte the number given of bytes past the place can be in a name: a name's first
    /// character, a digit, or `-`.
    fn name_byte(&self, ahead: usize) -> bool {
        self.name_begins(ahead)
            || self
                .peek(ahead)
                .is_some_and(|byte| byte.is_ascii_digit() || byte == b'-')
    }

    /// Whether a name begins the number given of bytes past the place, `-` and `--` before its first
    /// character included.
    fn starts_name(&self, ahead: usize) -> bool {
        match self.peek(ahead) {
            Some(b'-') => self.peek(ahead + 1) == Some(b'-') || self.name_begins(ahead + 1),
            _ => self.name_begins(ahead),
        }
    }

    /// Whether a number begins at the place: a digit, or `.`, `+` or `-` before one.
    fn starts_number(&self) -> bool {
        let digit = |ahead: usize| self.peek(ahead).is_some_and(|byte| byte.is_ascii_digit());

        match self.peek(0) {
            Some(b'+' | b'-') => digit(1) || (self.peek(1) == Some(b'.') && digit(2)),
            Some(b'.') => digit(1),
            _ => digit(0),
        }
    }

    /// Passes over a name. A hex escape is up to six hex digits and one white-space character after
    /// them, a CRLF counted as one, all part of the name (CSS Syntax Module Level 3, section 4.3.7).
    fn name(&mut self) {
        while self.name_byte(0) {
            if self.peek(0) != Some(b'\\') {
                self.at += 1;

                continue;
            }

            let hex = (1..=6)
                .take_while(|&ahead| self.peek(ahead).is_some_and(|byte| byte.is_ascii_hexdigit()))
                .count();

            if hex == 0 {
                self.at += 2;

                continue;
            }

            self.at += 1 + hex;

            if self.sees("\r\n") {
                self.at += 2;
            } else if matches!(self.peek(0), Some(b' ' | b'\t' | b'\n' | b'\r' | 0x0C)) {
                self.at += 1;
            }
        }
    }

    /// Passes over the digits at the place.
    fn digits(&mut self) {
        while self.peek(0).is_some_and(|byte| byte.is_ascii_digit()) {
            self.at += 1;
        }
    }

    /// Passes over a number, and the unit or `%` after it.
    fn number(&mut self) {
        let digit = |scanner: &Self, ahead: usize| scanner.peek(ahead).is_some_and(|byte| byte.is_ascii_digit());

        if matches!(self.peek(0), Some(b'+' | b'-')) {
            self.at += 1;
        }

        self.digits();

        if self.peek(0) == Some(b'.') && digit(self, 1) {
            self.at += 1;
            self.digits();
        }

        if matches!(self.peek(0), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(self.peek(1), Some(b'+' | b'-')));

            if digit(self, 1 + sign) {
                self.at += 1 + sign;
                self.digits();
            }
        }

        if self.starts_name(0) {
            self.name();
        } else if self.peek(0) == Some(b'%') {
            self.at += 1;
        }
    }

    /// Passes over a quoted string, which ends at its closing quote, before a line break it does not
    /// escape, or at the end of the text.
    fn quoted(&mut self, quote: u8) {
        self.at += 1;

        while let Some(byte) = self.peek(0) {
            match byte {
                b'\n' | b'\r' | 0x0C => return,
                b'\\' if self.sees("\\\r\n") => self.at += 3,
                b'\\' => self.at = (self.at + 2).min(self.bytes.len()),
                _ if byte == quote => {
                    self.at += 1;

                    return;
                }
                _ => self.at += 1,
            }
        }
    }

    /// Passes over a name and what follows it that makes it a function or an unquoted `url(…)`.
    fn word(&mut self) -> Sort {
        let start = self.at;

        self.name();

        if self.peek(0) != Some(b'(') {
            return Sort::Ident;
        }

        let url = self.bytes[start..self.at].eq_ignore_ascii_case(b"url");

        self.at += 1;

        let mut ahead = 0;

        while self.peek(ahead).is_some_and(|byte| byte.is_ascii_whitespace()) {
            ahead += 1;
        }

        if !url || matches!(self.peek(ahead), Some(b'"' | b'\'')) {
            return Sort::Function;
        }

        // An unquoted URL runs to its `)`, or to the end of the text.
        while let Some(byte) = self.peek(0) {
            self.at += 1;

            match byte {
                b')' => break,
                b'\\' if self.peek(0).is_some() => self.at += 1,
                _ => {}
            }
        }

        Sort::Url
    }
}

/// For each token that opens a block, the place of the token that closes it; for any other, none. A
/// closing token that does not close the innermost open block is an ordinary token, as CSS reads one. A
/// block never closed, or blocks nested past the limit, make the text unreadable (spec READ-4, READ-6).
fn pairs(tokens: &[Token], lines: &Lines<'_>) -> Result<Vec<Option<usize>>, Unreadable> {
    let line = |token: &Token| lines.at(u32::try_from(token.start).unwrap_or(u32::MAX));
    let mut pairs = vec![None; tokens.len()];
    let mut open: Vec<(usize, u8)> = Vec::new();

    for (at, token) in tokens.iter().enumerate() {
        let closer = match token.sort {
            Sort::Function | Sort::Open(b'(') => Some(b')'),
            Sort::Open(b'[') => Some(b']'),
            Sort::Open(_) => Some(b'}'),
            _ => None,
        };

        if let Some(closer) = closer {
            if open.len() == DEPTH {
                return Err(Unreadable {
                    line: line(token),
                    why: DEEP,
                });
            }

            open.push((at, closer));
        } else if let Sort::Close(byte) = token.sort
            && open.last().is_some_and(|&(_, closer)| closer == byte)
            && let Some((from, _)) = open.pop()
        {
            pairs[from] = Some(at);
        }
    }

    match open.last() {
        Some(&(from, _)) => Err(Unreadable {
            line: line(&tokens[from]),
            why: UNCLOSED,
        }),
        None => Ok(pairs),
    }
}

/// A form as it is written: with each free part as the mark, and exactly.
#[derive(Debug, Default)]
struct Form {
    /// The form with each free part as the mark, which the digest is made from.
    loose: Vec<u8>,
    /// The form with nothing loosened, which the exact digest is made from.
    exact: Vec<u8>,
}

impl Form {
    /// Writes a sign of the form's structure to both.
    fn sign(&mut self, sign: u8) {
        self.loose.push(sign);
        self.exact.push(sign);
    }

    /// Writes a part that is compared as it is to both.
    fn part(&mut self, part: &str) {
        write(&mut self.loose, part);
        write(&mut self.exact, part);
    }

    /// Writes a free part: the mark to the loose form, and the part to the exact.
    fn free(&mut self, part: &str) {
        self.loose.push(MARK);
        write(&mut self.exact, part);
    }

    /// Writes another form after this one.
    fn append(&mut self, other: &Self) {
        self.loose.extend_from_slice(&other.loose);
        self.exact.extend_from_slice(&other.exact);
    }
}

/// Writes a part of a form: its length in bytes, `:`, and its text. Signs and the mark are never
/// digits, so nothing written after a part can be read as part of it.
fn write(form: &mut Vec<u8>, part: &str) {
    form.extend_from_slice(part.len().to_string().as_bytes());
    form.push(b':');
    form.extend_from_slice(part.as_bytes());
}

/// A rule as its list holds it: its form, whether it can join a run, and the place of its last token.
type Rule = (Form, bool, usize);

/// What the rules of one text are read from.
struct Reader<'t> {
    /// The text.
    text: &'t str,
    /// Its tokens.
    tokens: Vec<Token>,
    /// For each token that opens a block, the place of the token that closes it.
    pairs: Vec<Option<usize>>,
    /// Where its lines begin.
    lines: Lines<'t>,
    /// The rule lists read so far.
    lists: Vec<List>,
}

impl Reader<'_> {
    /// Reads the rule list of the tokens from `from` up to `to`, in the context given, and adds it to
    /// the lists after the lists inside its rules; gives each of its rules' forms, without the context.
    fn rules(&mut self, from: usize, to: usize, context: &[u8]) -> Vec<Form> {
        let mut items = Vec::new();
        let mut forms = Vec::new();
        let mut at = from;

        while at < to {
            let (next, rule) = if self.tokens[at].sort == Sort::AtKeyword {
                self.at_rule(at, to, context)
            } else {
                self.style_rule(at, to)
            };

            if let Some((form, joins, last)) = rule {
                items.push(self.item(at, last, context, &form, joins));
                forms.push(form);
            }

            at = next;
        }

        self.lists.push(List {
            kind: ListKind::Rules,
            items,
        });

        forms
    }

    /// Reads the style rule that begins at `from`, its selectors free; gives the place after it, and the
    /// rule, none where no block follows its selectors, which CSS drops (spec RULE-2, RULE-3).
    fn style_rule(&self, from: usize, to: usize) -> (usize, Option<Rule>) {
        let open = self.stop(from, to, false);

        if open == to {
            return (to, None);
        }

        let close = self.close(open);
        let mut form = Form::default();

        form.sign(b'R');
        form.free(&self.spaced(from, open, false));
        form.append(&self.block(open + 1, close));

        (close + 1, Some((form, true, close)))
    }

    /// Reads the at-rule that begins at `from`, in the context given: a grouping at-rule's block as a
    /// rule list of its own, in its context with the at-rule added, a `@keyframes` rule with its name
    /// free, a block of declarations as a style rule's, and any other block as its tokens. Gives the
    /// place after it, and the rule (spec RULE-1, RULE-4).
    fn at_rule(&mut self, from: usize, to: usize, context: &[u8]) -> (usize, Option<Rule>) {
        let name = self.name(from);
        let end = self.stop(from + 1, to, true);
        let prelude = self.spaced(from + 1, end, false);
        let mut form = Form::default();

        if end == to || self.tokens[end].sort == Sort::Semicolon {
            form.sign(b'S');
            form.part(&name);
            form.part(&prelude);

            let last = end.min(to - 1);

            return (last + 1, Some((form, !ALONE.contains(&name.as_str()), last)));
        }

        let close = self.close(end);

        if GROUPING.contains(&name.as_str()) {
            let mut inner = Form::default();

            inner.sign(b'G');
            inner.part(&name);
            inner.part(&prelude);

            let mut within = context.to_vec();

            within.extend_from_slice(&inner.exact);
            form.append(&inner);
            form.sign(b'[');

            for rule in self.rules(end + 1, close, &within) {
                form.append(&rule);
            }

            form.sign(b']');
        } else if keyframes(&name) {
            form.sign(b'K');
            form.part(&name);
            form.free(&prelude);
            form.append(&self.block(end + 1, close));
        } else {
            form.sign(b'A');
            form.part(&name);
            form.part(&prelude);
            form.append(&self.at_block(&name, end + 1, close));
        }

        (close + 1, Some((form, true, close)))
    }

    /// The form of an at-rule's block: its contents as a style rule's block holds them where the
    /// at-rule is one the reader knows, and otherwise each of its tokens as it is (spec RULE-4).
    fn at_block(&self, name: &str, from: usize, to: usize) -> Form {
        if GROUPING.contains(&name) || DECLARING.contains(&name) || keyframes(name) {
            return self.block(from, to);
        }

        let mut form = Form::default();

        form.sign(b'{');

        for at in from..to {
            form.part(&self.raw(at));
        }

        form.sign(b'}');

        form
    }

    /// The form of a block's contents, the tokens from `from` up to `to`: its declarations, nested
    /// rules and at-rules in order, each nested rule's selectors exactly, and what it holds that is
    /// neither kept as its text (spec RULE-2 to RULE-4, READ-4).
    fn block(&self, from: usize, to: usize) -> Form {
        let mut form = Form::default();
        let mut at = from;

        form.sign(b'{');

        while at < to {
            let declares =
                self.tokens[at].sort == Sort::Ident && at + 1 < to && self.tokens[at + 1].sort == Sort::Colon;

            at = match self.tokens[at].sort {
                Sort::Semicolon => at + 1,
                Sort::AtKeyword => self.nested_at(at, to, &mut form),
                _ if declares => self.declaration(at, to, &mut form),
                _ => self.nested(at, to, &mut form),
            };
        }

        form.sign(b'}');

        form
    }

    /// Writes the declaration that begins at `from` and gives the place after it: its property's name,
    /// in lower case unless it is a custom property, its value with `!important` taken off, and whether
    /// it had it. One whose value holds a block and that is not a custom property is a nested rule, as
    /// CSS reads one (spec RULE-2, RULE-3).
    fn declaration(&self, from: usize, to: usize, form: &mut Form) -> usize {
        let (end, blocked) = self.end(from, to);
        let name = self.raw(from);
        let custom = name.starts_with("--");

        if blocked && !custom {
            return self.nested(from, to, form);
        }

        let mut value = end;
        let important = value >= from + 4
            && self.tokens[value - 2].sort == Sort::Delim
            && self.raw(value - 2) == "!"
            && self.tokens[value - 1].sort == Sort::Ident
            && self.raw(value - 1).eq_ignore_ascii_case("important");

        if important {
            value -= 2;
        }

        form.sign(b'D');
        form.part(&if custom { name } else { name.to_ascii_lowercase() });
        form.part(&self.spaced(from + 2, value, true));
        form.sign(if important { b'!' } else { b'.' });

        if end == to { to } else { end + 1 }
    }

    /// Writes the nested rule that begins at `from`, its selectors exactly, or, where a `;` or the end
    /// of the block comes before its block, what lies before them as its text; gives the place after it
    /// (spec RULE-3, RULE-4, READ-4).
    fn nested(&self, from: usize, to: usize, form: &mut Form) -> usize {
        let stop = self.stop(from, to, true);

        if stop < to && self.tokens[stop].sort == Sort::Open(b'{') {
            let close = self.close(stop);

            form.sign(b'N');
            form.part(&self.spaced(from, stop, false));
            form.append(&self.block(stop + 1, close));

            return close + 1;
        }

        form.sign(b'T');
        form.part(&self.spaced(from, stop, false));

        if stop == to { to } else { stop + 1 }
    }

    /// Writes the at-rule nested in a block that begins at `from` and gives the place after it (spec
    /// RULE-3, RULE-4).
    fn nested_at(&self, from: usize, to: usize, form: &mut Form) -> usize {
        let name = self.name(from);
        let end = self.stop(from + 1, to, true);

        form.sign(b'A');
        form.part(&name);
        form.part(&self.spaced(from + 1, end, false));

        if end < to && self.tokens[end].sort == Sort::Open(b'{') {
            let close = self.close(end);

            form.append(&self.at_block(&name, end + 1, close));

            return close + 1;
        }

        form.sign(b';');

        if end == to { to } else { end + 1 }
    }

    /// The place of the first `{`, or with `semicolon` the first `;` too, from `from` up to `to` that no
    /// other block holds; `to` where there is none.
    fn stop(&self, from: usize, to: usize, semicolon: bool) -> usize {
        let mut at = from;

        while at < to {
            match self.tokens[at].sort {
                Sort::Open(b'{') => return at,
                Sort::Semicolon if semicolon => return at,
                Sort::Open(_) | Sort::Function => at = self.close(at) + 1,
                _ => at += 1,
            }
        }

        to
    }

    /// The place of the first `;` from `from` up to `to` that no block holds, `to` where there is none,
    /// and whether a `{` block comes before it.
    fn end(&self, from: usize, to: usize) -> (usize, bool) {
        let mut at = from;
        let mut blocked = false;

        while at < to {
            match self.tokens[at].sort {
                Sort::Semicolon => return (at, blocked),
                Sort::Open(byte) => {
                    blocked |= byte == b'{';
                    at = self.close(at) + 1;
                }
                Sort::Function => at = self.close(at) + 1,
                _ => at += 1,
            }
        }

        (to, blocked)
    }

    /// The place of the token that closes the block the token at `open` opens.
    fn close(&self, open: usize) -> usize {
        self.pairs[open].unwrap_or(open)
    }

    /// The name of the at-keyword at a place, without its `@`, in lower case as CSS reads it.
    fn name(&self, at: usize) -> String {
        self.raw(at).trim_start_matches('@').to_ascii_lowercase()
    }

    /// A token's text as it is written, with each line break in it read as LF (spec RULE-2).
    fn raw(&self, at: usize) -> String {
        let token = self.tokens[at];
        let piece = self.text.get(token.start..token.end).unwrap_or_default();

        if piece.contains('\r') {
            piece.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            piece.to_owned()
        }
    }

    /// The tokens from `from` up to `to` as one text, collapsed: each as it is written, and one space
    /// between two that white space or a comment part; with `tight`, none next to a `,`, a `(` or a `)`
    /// (spec RULE-1, RULE-2).
    fn spaced(&self, from: usize, to: usize, tight: bool) -> String {
        let mut text = String::new();

        for at in from..to {
            if at > from {
                let before = self.tokens[at - 1];
                let token = self.tokens[at];
                let parted = before.end < token.start;
                let tightened = tight
                    && (matches!(
                        before.sort,
                        Sort::Comma | Sort::Function | Sort::Open(b'(') | Sort::Close(b')')
                    ) || matches!(token.sort, Sort::Comma | Sort::Open(b'(') | Sort::Close(b')')));

                if parted && !tightened {
                    text.push(' ');
                }
            }

            text.push_str(&self.raw(at));
        }

        text
    }

    /// The line a byte lies on, counted from one.
    fn line(&self, offset: usize) -> usize {
        self.lines.at(u32::try_from(offset).unwrap_or(u32::MAX))
    }

    /// One rule of a list, the tokens from `first` to `last`, with its form after its context, its size
    /// and its place (spec BIG-1).
    fn item(&self, first: usize, last: usize, context: &[u8], form: &Form, joins: bool) -> Item {
        let digest = |part: &[u8]| forms::digest(&[context, part].concat());
        let mut count = 0;
        let mut previous = None;

        for token in &self.tokens[first..=last] {
            let on = self.line(token.start);
            let off = self.line(token.end.saturating_sub(1).max(token.start));

            count += u64::try_from(off - on).unwrap_or(u64::MAX) + u64::from(previous != Some(on));
            previous = Some(off);
        }

        let start = self.tokens[first].start;
        let end = self.tokens[last].end;
        let line = self.line(start);
        let end_line = self.line(end.saturating_sub(1));

        Item {
            digest: digest(&form.loose),
            exact: digest(&form.exact),
            joins,
            tokens: u64::try_from(last + 1 - first).unwrap_or(u64::MAX),
            lines: Some(Held {
                first: line,
                last: end_line,
                count,
            }),
            start: u32::try_from(start).unwrap_or(u32::MAX),
            end: u32::try_from(end).unwrap_or(u32::MAX),
            line,
            end_line,
            body: None,
        }
    }
}

/// Whether an at-rule is a `@keyframes` rule, under its own name or a vendor's.
fn keyframes(name: &str) -> bool {
    name == "keyframes" || (name.starts_with('-') && name.ends_with("-keyframes"))
}

#[cfg(test)]
mod tests;
