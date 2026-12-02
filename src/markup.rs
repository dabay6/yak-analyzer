//! Vue template markup, read for duplication: a template's text split into its markup lists, each node
//! with the digests of its form, its size and its place (duplication in Vue templates and CSS spec
//! READ-4, READ-6, MARK-1 to MARK-4, BIG-1, TELL-2, TELL-3).
//!
//! A copy is a run of markup of one markup list: a template's top-level nodes, or an element's start tag
//! followed by its child nodes. A node is an element, a text or an interpolation (`{{ … }}`); a comment,
//! and a text of white space only, are none. The reader is the analyzer's own and small, and reads what
//! Vue's template compiler reads: a void element with or without `/>`, and any element closed by its end
//! tag or by `/>`. An element never closed, an end tag that closes none, a tag or a comment never ended,
//! and elements nested past the limit make a template unreadable. It keeps the elements it is inside on a
//! stack of its own, and never recurses.
//!
//! A node's form is written as the reader meets it, as a stylesheet's rules are (`forms::Form`). The value
//! of a free attribute, `class`, `id` or one whose name begins with `data-`, is free: the digest holds a
//! mark in its place, and the exact form holds it collapsed (spec MARK-3, TELL-2, TELL-3).

use crate::forms::{self, Form, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::styles::Unreadable;

/// How deep elements may nest before a template can't be read (spec READ-6).
const DEPTH: usize = 256;

/// The elements that have no end tag, as Vue's compiler knows them.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr",
];

/// The elements whose content is one text, with no element, interpolation or directive in it (spec
/// MARK-4).
const RAW: [&str; 4] = ["textarea", "title", "script", "style"];

/// The elements inside which a text's white space is kept (spec MARK-4).
const KEPT: [&str; 2] = ["pre", "textarea"];

/// JavaScript's punctuators of more than one character, the longest first, as its lexer reads them (spec
/// BIG-1).
const PUNCTUATORS: [&str; 33] = [
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "&&=", "||=", "??=", "=>", "==", "!=", "<=", ">=", "&&",
    "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "**", "<<", ">>",
];

/// Why an element can't be read.
const UNCLOSED: &str = "an element is opened and never closed";

/// Why an end tag can't be read.
const STRAY: &str = "an end tag closes no element";

/// Why a tag can't be read.
const UNENDED: &str = "a tag is opened and never ended";

/// Why a comment can't be read.
const COMMENT: &str = "a comment is opened and never closed";

/// Why elements nest too deep.
const DEEP: &str = "elements nest more than 256 deep";

/// The markup lists of a template's text, each element's list before the list that holds it and the top
/// level last, each node with its digests, its size and its place; or why the text can't be read (spec
/// READ-4, READ-6, MARK-1 to MARK-4, BIG-1).
pub fn lists(text: &str) -> Result<Vec<List>, Unreadable> {
    let mut reader = Reader {
        text,
        at: 0,
        lines: Lines::of(text),
        tokens: Vec::new(),
        lists: Vec::new(),
        open: vec![Open::default()],
    };

    while reader.at < text.len() {
        reader.next()?;
    }

    if let [_, .., innermost] = reader.open.as_slice() {
        return Err(Unreadable {
            line: innermost.line,
            why: UNCLOSED,
        });
    }

    let top = reader.open.pop().unwrap_or_default();

    reader.lists.push(List {
        kind: ListKind::Markup,
        items: top.items,
    });

    Ok(reader.lists)
}

/// An element the reader is inside, with what it has read of it; the template's top level is the first.
#[derive(Debug, Default)]
struct Open {
    /// Its tag's name, as written.
    name: String,
    /// The line its start tag begins on.
    line: usize,
    /// The place of its first token, its start tag's `<`.
    first: usize,
    /// Its start tag's form.
    tag: Form,
    /// Its child nodes' forms, end to end.
    children: Form,
    /// Its list: its start tag, then its child nodes.
    items: Vec<Item>,
    /// Whether its texts' white space is kept: inside a `<pre>` or a `<textarea>`.
    kept: bool,
}

/// A start tag as the reader read it.
struct Tag {
    /// Its name, as written.
    name: String,
    /// Its form.
    form: Form,
    /// Whether it ends with `/>`.
    closed: bool,
    /// Whether it holds `v-pre`.
    verbatim: bool,
}

/// What the nodes of one template are read from.
struct Reader<'t> {
    /// The template's text.
    text: &'t str,
    /// The place it has read to.
    at: usize,
    /// Where its lines begin.
    lines: Lines<'t>,
    /// The first byte, and the byte after the last, of each token read so far (spec BIG-1).
    tokens: Vec<(usize, usize)>,
    /// The lists of the elements ended so far.
    lists: Vec<List>,
    /// The elements it is inside, the template's top level first.
    open: Vec<Open>,
}

impl Reader<'_> {
    /// Reads the comment, the tag or the text at the place.
    fn next(&mut self) -> Result<(), Unreadable> {
        let rest = &self.text.as_bytes()[self.at..];

        if rest.starts_with(b"<!--") {
            return self.comment();
        }

        if !self.tag_begins(self.at) {
            self.texts();

            return Ok(());
        }

        match rest.get(1) {
            Some(b'/') if rest.get(2).is_some_and(u8::is_ascii_alphabetic) => self.end_tag(),
            Some(byte) if byte.is_ascii_alphabetic() => self.start_tag(),
            // Any other `<!…>`, `<?…>` or `</…>` is passed over, as HTML passes one over.
            _ => {
                self.at = self.find(self.at, b">").map_or(self.text.len(), |end| end + 1);

                Ok(())
            }
        }
    }

    /// Whether a tag or a comment begins at a place: a `<` before a letter, `/`, `!` or `?`.
    fn tag_begins(&self, at: usize) -> bool {
        let bytes = self.text.as_bytes();

        bytes.get(at) == Some(&b'<')
            && bytes
                .get(at + 1)
                .is_some_and(|byte| byte.is_ascii_alphabetic() || b"/!?".contains(byte))
    }

    /// Where the bytes given next occur, at or after a place.
    fn find(&self, from: usize, needle: &[u8]) -> Option<usize> {
        self.text.as_bytes()[from.min(self.text.len())..]
            .windows(needle.len())
            .position(|window| window == needle)
            .map(|found| from + found)
    }

    /// The line a byte lies on, counted from one.
    fn line(&self, offset: usize) -> usize {
        self.lines.at(u32::try_from(offset).unwrap_or(u32::MAX))
    }

    /// Why the text can't be read, from the line of a byte.
    fn unreadable(&self, offset: usize, why: &'static str) -> Unreadable {
        Unreadable {
            line: self.line(offset),
            why,
        }
    }

    /// Passes over a comment, which is no node (spec MARK-1).
    fn comment(&mut self) -> Result<(), Unreadable> {
        let end = self
            .find(self.at + 4, b"-->")
            .ok_or_else(|| self.unreadable(self.at, COMMENT))?;

        self.at = end + 3;

        Ok(())
    }

    /// Reads the text up to the next tag or comment: its texts and its interpolations, each a node. An
    /// interpolation runs to the next `}}`, as Vue's compiler reads one; a `{{` with none after it is text
    /// (spec MARK-4).
    fn texts(&mut self) {
        let bytes = self.text.as_bytes();
        let mut from = self.at;
        let mut at = self.at;

        while at < bytes.len() && !self.tag_begins(at) {
            if bytes[at..].starts_with(b"{{")
                && let Some(close) = self.find(at + 2, b"}}")
            {
                self.text(from, at);
                self.interpolation(at, close);
                at = close + 2;
                from = at;
            } else {
                at += 1;
            }
        }

        self.text(from, at);
        self.at = at;
    }

    /// Reads the text from `from` up to `to` as a node, where it holds more than white space: compared
    /// collapsed, or as written inside a `<pre>` or a `<textarea>`, with a token for each word (spec
    /// MARK-4, BIG-1).
    fn text(&mut self, from: usize, to: usize) {
        let source = self.text;
        let text = source.get(from..to).unwrap_or_default();

        if text.trim_ascii().is_empty() {
            return;
        }

        let kept = self.open.last().is_some_and(|open| open.kept);
        let first = self.tokens.len();
        let mut form = Form::default();

        self.words(from, to);
        form.sign(b't');
        form.part(&if kept { forms::fed(text) } else { collapsed(text) });
        self.node(&form, first);
    }

    /// Reads the interpolation whose `{{` is at `open` and whose `}}` is at `close`: its expression,
    /// compared collapsed, with its tokens as a lexer splits them (spec MARK-4, BIG-1).
    fn interpolation(&mut self, open: usize, close: usize) {
        let source = self.text;
        let first = self.tokens.len();
        let mut form = Form::default();

        self.tokens.push((open, open + 2));
        self.lexed(open + 2, close);
        self.tokens.push((close, close + 2));
        form.sign(b'i');
        form.part(&collapsed(source.get(open + 2..close).unwrap_or_default()));
        self.node(&form, first);
    }

    /// Reads the start tag at the place, and the element it begins: one with no end tag is ended there,
    /// one whose content is one text is read to its end tag, and the reader goes inside any other (spec
    /// MARK-2 to MARK-4, READ-6).
    fn start_tag(&mut self) -> Result<(), Unreadable> {
        let start = self.at;
        let first = self.tokens.len();
        let tag = self.tag()?;
        let kept = self.open.last().is_some_and(|open| open.kept) || KEPT.contains(&tag.name.as_str());
        let mut open = Open {
            name: tag.name,
            line: self.line(start),
            first,
            tag: tag.form,
            kept,
            ..Open::default()
        };

        // The elements already open, and the template's top level.
        if self.open.len() > DEPTH {
            return Err(self.unreadable(start, DEEP));
        }

        // Its start tag is the first item of its list.
        open.items.push(self.item(&open.tag, first, self.tokens.len() - 1));

        if tag.closed || VOID.contains(&open.name.as_str()) {
            self.close(open);

            return Ok(());
        }

        if tag.verbatim || RAW.contains(&open.name.as_str()) {
            return self.raw(open, tag.verbatim);
        }

        self.open.push(open);

        Ok(())
    }

    /// Reads a start tag from its `<` to its `>` or `/>`, a token for each part, and writes its form.
    fn tag(&mut self) -> Result<Tag, Unreadable> {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;
        let mut form = Form::default();
        let mut verbatim = false;

        self.tokens.push((start, start + 1));
        self.at += 1;

        let name = self.name();

        form.sign(b'<');
        form.part(&name);

        loop {
            while bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
                self.at += 1;
            }

            match bytes.get(self.at) {
                None => return Err(self.unreadable(start, UNENDED)),
                Some(b'>') => {
                    self.tokens.push((self.at, self.at + 1));
                    self.at += 1;
                    form.sign(b'>');

                    return Ok(Tag {
                        name,
                        form,
                        closed: false,
                        verbatim,
                    });
                }
                Some(b'/') if bytes.get(self.at + 1) == Some(&b'>') => {
                    self.tokens.push((self.at, self.at + 2));
                    self.at += 2;
                    form.sign(b'>');

                    return Ok(Tag {
                        name,
                        form,
                        closed: true,
                        verbatim,
                    });
                }
                Some(b'/') => self.at += 1,
                Some(_) => {
                    verbatim |= self
                        .attribute(&mut form)
                        .ok_or_else(|| self.unreadable(start, UNENDED))?;
                }
            }
        }
    }

    /// Reads a tag's name, up to white space, `/` or `>`, with its token, and gives it as written.
    fn name(&mut self) -> String {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;

        while bytes
            .get(self.at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && !b"/>".contains(byte))
        {
            self.at += 1;
        }

        self.tokens.push((start, self.at));

        source.get(start..self.at).unwrap_or_default().to_owned()
    }

    /// Reads one attribute of a start tag, with its tokens, and writes it to the tag's form: a free
    /// attribute with its value free, a directive with its expression collapsed, and any other attribute
    /// as written. Gives whether it is `v-pre`; none where a quoted value is never closed (spec MARK-2,
    /// MARK-3, BIG-1).
    fn attribute(&mut self, form: &mut Form) -> Option<bool> {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;

        // The name's first byte is its own, even an `=`, as HTML reads one.
        self.at += 1;

        while bytes
            .get(self.at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && !b"/>=".contains(byte))
        {
            self.at += 1;
        }

        let name = source.get(start..self.at).unwrap_or_default();
        let mut after = self.at;

        self.tokens.push((start, self.at));

        while bytes.get(after).is_some_and(u8::is_ascii_whitespace) {
            after += 1;
        }

        let value = if bytes.get(after) == Some(&b'=') {
            self.tokens.push((after, after + 1));
            self.at = after + 1;

            while bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
                self.at += 1;
            }

            Some(self.value()?)
        } else {
            None
        };
        let written = value.map(|(from, to)| source.get(from..to).unwrap_or_default());

        if name.starts_with("v-") || name.starts_with([':', '@', '#']) {
            if let Some((from, to)) = value {
                self.lexed(from, to);
            }

            form.sign(b'd');
            form.part(name);

            match written {
                Some(expression) => {
                    form.sign(b'=');
                    form.part(&collapsed(expression));
                }
                None => form.sign(b'.'),
            }
        } else if name == "class" || name == "id" || name.starts_with("data-") {
            self.tokens.extend(value);
            form.sign(b'f');
            form.part(name);
            form.free(&collapsed(written.unwrap_or_default()));
        } else {
            self.tokens.extend(value);
            form.sign(b'a');
            form.part(name);

            match written {
                Some(value) => {
                    form.sign(b'=');
                    form.part(&forms::fed(value));
                }
                None => form.sign(b'.'),
            }
        }

        Some(name == "v-pre")
    }

    /// Reads an attribute's value, quoted or not, and gives where it lies, its quotes left out; none where
    /// a quote is never closed.
    fn value(&mut self) -> Option<(usize, usize)> {
        let bytes = self.text.as_bytes();

        if let Some(&quote @ (b'"' | b'\'')) = bytes.get(self.at) {
            let close = self.find(self.at + 1, &[quote])?;
            let span = (self.at + 1, close);

            self.at = close + 1;

            return Some(span);
        }

        let start = self.at;

        while bytes
            .get(self.at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && *byte != b'>')
        {
            self.at += 1;
        }

        Some((start, self.at))
    }

    /// Reads the content of an element that is one text, up to its end tag, and ends the element: a
    /// `<textarea>`, `<title>`, `<script>` or `<style>` element, or one with `v-pre`, in which elements of
    /// its own name are counted (spec MARK-4).
    fn raw(&mut self, open: Open, verbatim: bool) -> Result<(), Unreadable> {
        let end = self.end_of(&open.name, verbatim).ok_or(Unreadable {
            line: open.line,
            why: UNCLOSED,
        })?;
        let from = self.at;

        self.open.push(open);
        self.text(from, end);
        self.at = end;

        self.end_tag()
    }

    /// Where the end tag of the element of the name given begins, from the place on; with `nested`, past
    /// as many end tags of its name as start tags of its name not ended with `/>` come first.
    fn end_of(&self, name: &str, nested: bool) -> Option<usize> {
        let bytes = self.text.as_bytes();
        let named = |at: usize| {
            bytes
                .get(at..at + name.len())
                .is_some_and(|found| found.eq_ignore_ascii_case(name.as_bytes()))
                && bytes
                    .get(at + name.len())
                    .is_none_or(|byte| byte.is_ascii_whitespace() || b"/>".contains(byte))
        };
        let mut depth = 0_usize;
        let mut at = self.at;

        while let Some(found) = self.find(at, b"<") {
            if bytes.get(found + 1) == Some(&b'/') && named(found + 2) {
                if depth == 0 {
                    return Some(found);
                }

                depth -= 1;
            } else if nested && named(found + 1) && self.find(found, b">").is_some_and(|end| bytes[end - 1] != b'/') {
                depth += 1;
            }

            at = found + 1;
        }

        None
    }

    /// Reads the end tag at the place, which ends the innermost element where the names match in any case,
    /// as Vue's compiler matches them. A void element's end tag is passed over; one that ends an element
    /// outside the innermost, or none, makes the template unreadable (spec READ-4).
    fn end_tag(&mut self) -> Result<(), Unreadable> {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;
        let mut at = start + 2;

        while bytes
            .get(at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && !b"/>".contains(byte))
        {
            at += 1;
        }

        let name = source.get(start + 2..at).unwrap_or_default();
        let close = self.find(at, b">").ok_or_else(|| self.unreadable(start, UNENDED))?;

        self.at = close + 1;

        if VOID.contains(&name) {
            return Ok(());
        }

        let innermost = self.open.len() - 1;

        match self
            .open
            .iter()
            .skip(1)
            .rposition(|open| open.name.eq_ignore_ascii_case(name))
        {
            Some(found) if found + 1 == innermost => {
                self.tokens.push((start, start + 2));
                self.tokens.push((start + 2, at));
                self.tokens.push((close, close + 1));

                if let Some(open) = self.open.pop() {
                    self.close(open);
                }

                Ok(())
            }
            Some(_) => Err(Unreadable {
                line: self.open[innermost].line,
                why: UNCLOSED,
            }),
            None => Err(self.unreadable(start, STRAY)),
        }
    }

    /// Ends an element whose tokens run from its first to the last read: its list is added, and it is a
    /// node of the element it is in (spec MARK-4).
    fn close(&mut self, open: Open) {
        let mut form = Form::default();

        form.sign(b'E');
        form.append(&open.tag);
        form.append(&open.children);
        form.sign(b'/');
        self.lists.push(List {
            kind: ListKind::Markup,
            items: open.items,
        });
        self.node(&form, open.first);
    }

    /// Adds the node whose tokens run from `first` to the last read to the list of the element it is in.
    fn node(&mut self, form: &Form, first: usize) {
        let item = self.item(form, first, self.tokens.len() - 1);

        if let Some(open) = self.open.last_mut() {
            open.items.push(item);
            open.children.append(form);
        }
    }

    /// Adds a token for each word of the text from `from` up to `to`, a word being what lies between runs
    /// of white space (spec BIG-1).
    fn words(&mut self, from: usize, to: usize) {
        let bytes = self.text.as_bytes();
        let mut at = from;

        while at < to {
            let start = at;

            while at < to && !bytes[at].is_ascii_whitespace() {
                at += 1;
            }

            if at > start {
                self.tokens.push((start, at));
            }

            while at < to && bytes[at].is_ascii_whitespace() {
                at += 1;
            }
        }
    }

    /// Adds the tokens of a directive's or an interpolation's expression, from `from` up to `to`, as
    /// JavaScript's lexer splits them: names, numbers, strings, a template literal whole, and punctuators,
    /// white space and comments left out. It only splits the text, so it never fails (spec BIG-1).
    fn lexed(&mut self, from: usize, to: usize) {
        let source = self.text;
        let bytes = &source.as_bytes()[..to];
        let mut at = from;

        while at < to {
            let start = at;
            let byte = bytes[at];

            if byte.is_ascii_whitespace() {
                at += 1;

                continue;
            }

            if bytes[at..].starts_with(b"/*") {
                at = self
                    .find(at + 2, b"*/")
                    .filter(|&end| end + 2 <= to)
                    .map_or(to, |end| end + 2);

                continue;
            }

            if bytes[at..].starts_with(b"//") {
                at = self.find(at, b"\n").filter(|&end| end < to).map_or(to, |end| end + 1);

                continue;
            }

            at = match byte {
                b'"' | b'\'' => quoted(bytes, at, byte),
                b'`' => templated(bytes, at),
                b'0'..=b'9' => number(bytes, at),
                b'.' if bytes.get(at + 1).is_some_and(u8::is_ascii_digit) => number(bytes, at),
                _ if begins_name(byte) => named(bytes, at),
                _ => punctuator(bytes, at),
            };
            self.tokens.push((start, at));
        }
    }

    /// One node, or a start tag, whose tokens run from `first` to `last`, with its digests, its size and
    /// its place (spec BIG-1, TELL-2, TELL-3).
    fn item(&self, form: &Form, first: usize, last: usize) -> Item {
        let mut count = 0;
        let mut previous = None;

        for &(start, end) in &self.tokens[first..=last] {
            let on = self.line(start);
            let off = self.line(end.saturating_sub(1).max(start));

            count += u64::try_from(off - on).unwrap_or(u64::MAX) + u64::from(previous != Some(on));
            previous = Some(off);
        }

        let (start, _) = self.tokens[first];
        let (_, end) = self.tokens[last];
        let line = self.line(start);
        let end_line = self.line(end.saturating_sub(1).max(start));

        Item {
            digest: forms::digest(&form.loose),
            exact: forms::digest(&form.exact),
            joins: true,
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

/// A text collapsed: each run of white space one space, and none at its ends (spec MARK-3, MARK-4).
fn collapsed(text: &str) -> String {
    text.split_ascii_whitespace().collect::<Vec<&str>>().join(" ")
}

/// Whether a byte can begin a name in JavaScript: a letter, `_`, `$`, `\` or a byte of a character past
/// ASCII.
const fn begins_name(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$' | b'\\') || byte >= 0x80
}

/// The place after the name that begins at a place.
fn named(bytes: &[u8], mut at: usize) -> usize {
    while let Some(&byte) = bytes.get(at) {
        if byte == b'\\' {
            at += 2;
        } else if begins_name(byte) || byte.is_ascii_digit() {
            at += 1;
        } else {
            break;
        }
    }

    at.min(bytes.len())
}

/// The place after the number that begins at a place: its digits, letters, `_` and `.`, and the sign
/// after its exponent's `e` where it is not hexadecimal.
fn number(bytes: &[u8], mut at: usize) -> usize {
    let start = at;
    let hex = bytes[at] == b'0' && matches!(bytes.get(at + 1), Some(b'x' | b'X'));

    while let Some(&byte) = bytes.get(at) {
        let signed = matches!(byte, b'+' | b'-') && !hex && at > start && matches!(bytes[at - 1], b'e' | b'E');

        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.') || signed {
            at += 1;
        } else {
            break;
        }
    }

    at
}

/// The place after the string that begins at a place with the quote given: past its closing quote, or
/// at the end of its line or of the text where it has none.
fn quoted(bytes: &[u8], mut at: usize, quote: u8) -> usize {
    at += 1;

    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'\\' => at += 2,
            b'\n' => return at,
            _ if byte == quote => return at + 1,
            _ => at += 1,
        }
    }

    bytes.len()
}

/// The place after the template literal that begins at a place, whole, its substitutions with it: past
/// the next backtick no `\` escapes, or at the end of the text.
fn templated(bytes: &[u8], mut at: usize) -> usize {
    at += 1;

    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'\\' => at += 2,
            b'`' => return at + 1,
            _ => at += 1,
        }
    }

    bytes.len()
}

/// The place after the punctuator that begins at a place: the longest of JavaScript's there, or one
/// character.
fn punctuator(bytes: &[u8], at: usize) -> usize {
    PUNCTUATORS
        .iter()
        .find(|punctuator| bytes[at..].starts_with(punctuator.as_bytes()))
        .map_or(at + 1, |punctuator| at + punctuator.len())
}

#[cfg(test)]
mod tests;
