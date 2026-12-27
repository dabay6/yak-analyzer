//! The statements and pieces duplication compares, read in the parse that finds a script's imports: each
//! statement list and each item list, an object literal's properties or a JSX element's children, and
//! for each of their statements or pieces the digest of its form, its size, its place, and whether it
//! can join a run (duplication spec COPY-1, COPY-2, COPY-5, SAME-1, SAME-2, SIZE-1, DUP-5; inside
//! statements spec PIECE-1 to PIECE-4, EXACT-1).
//!
//! A statement's or a piece's form is written as the walk meets its syntax tree: the name of each node,
//! and each value that makes two nodes of one kind differ. Formatting, comments and quotes are not in
//! the tree, and parentheses that change nothing are passed over, so they leave the form as it is. What
//! the lens loosens is written as a placeholder. Where it loosens anything, the exact form, with nothing
//! loosened, is written beside it (duplication spec FRESH-1). A piece is compared by its exact form
//! only: the lens loosens statements alone (inside statements spec EXACT-1).
//!
//! A run of CSS rules or of markup is a copy too: `styles` reads a stylesheet's or a style block's rule
//! lists into lists of the kind `Rules`, and `markup` a Vue template's markup lists into lists of the
//! kind `Markup`, with items of the same shape, each form written as a `Form` (duplication in Vue
//! templates and CSS spec TELL-6).

use std::collections::BTreeSet;
use std::fmt;

use oxc_allocator::Vec as ArenaVec;
use oxc_ast::ast::{
    Argument, ArrayAssignmentTargetElement, ArrayPatternElement, ArrowFunctionBody, ArrowFunctionExpression,
    BindingPattern, CallExpression, ClassElement, Expression, Function, FunctionBody, JSXAttributeValue, JSXChild,
    ObjectMethodKind, ObjectPropertyKind, Program, PropertyKey, Statement, TemplateElement,
};
use oxc_ast::{AstKind, AstType};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::{Kind, Token};
use oxc_span::{GetSpan, Span};
use sha2::{Digest, Sha256};

use crate::duplication::Lens;
use crate::functions;
use crate::imports::Lines;

/// How many bytes of the SHA-256 digest of a statement's form it keeps.
pub const DIGEST: usize = 16;

/// What ends a node in a form.
const CLOSE: u8 = b')';

/// Which list a run comes from, which is the kind of its group (inside statements spec EXACT-2, TELL-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ListKind {
    /// A statement list: a file's top level, a block's body, a `switch` case's statements or a class's
    /// body (spec COPY-1).
    #[default]
    Statements,
    /// An object literal's properties (inside statements spec PIECE-1).
    Properties,
    /// A JSX element's or fragment's children, but for a JSX text of white space only.
    Children,
    /// A rule list of plain CSS: a stylesheet's or a style block's top level, or a grouping at-rule's
    /// block (duplication in Vue templates and CSS spec RULE-1).
    Rules,
    /// A markup list of a Vue template: its top-level nodes, or an element's start tag and its child
    /// nodes (duplication in Vue templates and CSS spec MARK-1).
    Markup,
}

impl ListKind {
    /// The word the property bag and the command give it (inside statements spec TELL-2).
    pub const fn word(self) -> &'static str {
        match self {
            Self::Statements => "statements",
            Self::Properties => "properties",
            Self::Children => "children",
            Self::Rules => "rules",
            Self::Markup => "markup",
        }
    }

    /// What a message calls one of its items (inside statements spec TELL-1).
    pub const fn one(self) -> &'static str {
        match self {
            Self::Statements => "statement",
            Self::Properties => "property",
            Self::Children => "JSX child",
            Self::Rules => "CSS rule",
            Self::Markup => "markup item",
        }
    }

    /// What a message calls more than one.
    pub const fn many(self) -> &'static str {
        match self {
            Self::Statements => "statements",
            Self::Properties => "properties",
            Self::Children => "JSX children",
            Self::Rules => "CSS rules",
            Self::Markup => "markup items",
        }
    }
}

/// One statement list or one item list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    /// Which list it is.
    pub kind: ListKind,
    /// Its statements or pieces, in source order.
    pub items: Vec<Item>,
}

/// The lines of a statement that a token its size counts covers, from its start to its end (spec SIZE-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    /// The first such line, counted from one.
    pub first: usize,
    /// The last such line.
    pub last: usize,
    /// How many such lines there are.
    pub count: u64,
}

/// One statement of a list, one member of a class's body, or one piece of an item list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// The first bytes of the SHA-256 digest of its form, with what the lens loosens as placeholders
    /// (spec SAME-1, SAME-2); for a piece, its exact form's (inside statements spec EXACT-1).
    pub digest: [u8; DIGEST],
    /// The same of its exact form, with nothing loosened; its digest where the lens loosens nothing
    /// (spec FRESH-1).
    pub exact: [u8; DIGEST],
    /// Whether it can join a run: an import cannot, nor a statement or a piece that holds a test
    /// callee's call (spec COPY-2, COPY-3; inside statements spec PIECE-3).
    pub joins: bool,
    /// How many tokens it holds, as its tree written out in the fixed form counts them (spec SIZE-1).
    pub tokens: u64,
    /// The lines those tokens cover; none where it holds none.
    pub lines: Option<Held>,
    /// Its first byte in the file.
    pub start: u32,
    /// The byte after its last.
    pub end: u32,
    /// The line it starts on, counted from one.
    pub line: usize,
    /// The line it ends on.
    pub end_line: usize,
    /// Where a piece's value is a function with a body of statements, the first byte of its first
    /// statement and the byte after its last (inside statements spec NEST-3).
    pub body: Option<(u32, u32)>,
}

/// The statement lists and item lists of a parsed program, in the order the walk meets them, each
/// statement read through the lens and each piece exactly, with its size counted on the program's
/// tokens (spec COPY-5; inside statements spec PIECE-4, EXACT-1).
pub fn lists(program: &Program<'_>, tokens: &[Token], text: &str, lines: &Lines<'_>, lens: &Lens) -> Vec<List> {
    let mut former = Former {
        lens,
        stream: Vec::new(),
        exact: (lens.names || lens.strings || lens.numbers).then(Vec::new),
        lists: Vec::new(),
        open: Vec::new(),
        chained: false,
        testing: false,
        attribute: false,
        dropped: Dropped::default(),
    };

    former.visit_program(program);

    let counted = Counted::of(tokens, text, lines, &former.dropped);

    former
        .lists
        .iter()
        .map(|(kind, raws)| List {
            kind: *kind,
            items: raws
                .iter()
                .map(|raw| {
                    let item = counted.item(raw, &former.stream, former.exact.as_deref(), lines);

                    // A piece is the same as another only exactly (inside statements spec EXACT-1).
                    if *kind == ListKind::Statements {
                        item
                    } else {
                        Item {
                            digest: item.exact,
                            ..item
                        }
                    }
                })
                .collect(),
        })
        .collect()
}

/// A Vue component's block's lists added to the component's, with their lines and bytes counted in the
/// file: the lines above the block and the bytes before it are added.
pub fn append(lists: &mut Vec<List>, block: Vec<List>, above: usize, offset: u32) {
    lists.extend(block.into_iter().map(|list| {
        List {
            kind: list.kind,
            items: list
                .items
                .into_iter()
                .map(|item| Item {
                    lines: item.lines.map(|held| Held {
                        first: held.first + above,
                        last: held.last + above,
                        ..held
                    }),
                    start: item.start + offset,
                    end: item.end + offset,
                    line: item.line + above,
                    end_line: item.end_line + above,
                    body: item.body.map(|(start, end)| (start + offset, end + offset)),
                    ..item
                })
                .collect(),
        }
    }));
}

/// A JSX text as it renders, which is what is compared: each line trimmed of the white space at its
/// ends, the lines that hold nothing else left out, and the rest joined by one space (spec SAME-1,
/// DUP-5).
fn rendered(text: &str) -> String {
    text.split(['\n', '\r'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A text with every line ending a line feed, so a checkout's line endings change no form (spec DUP-5).
pub fn fed(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// A template piece's value: its cooked value, or its raw text where an invalid escape in a tagged
/// template leaves it none, with every line ending a line feed (spec SAME-1, DUP-5).
fn template(element: &TemplateElement<'_>) -> String {
    fed(&element.value.cooked.map_or_else(
        || element.value.raw.as_str().to_owned(),
        |cooked| cooked.display().to_string(),
    ))
}

/// Where a piece's value is a function with a body of statements, the first byte of its first statement
/// and the byte after its last; none for any other value, or a body with no statement (inside
/// statements spec NEST-3).
fn body(value: &Expression<'_>) -> Option<(u32, u32)> {
    match value.without_parentheses() {
        Expression::FunctionExpression(function) => function_body(function),
        Expression::ArrowFunctionExpression(arrow) => match &arrow.body {
            ArrowFunctionBody::FunctionBody(body) => within(body),
            _ => None,
        },
        _ => None,
    }
}

/// What [`body`] gives for a function: a function expression's, or a method's in an object literal.
fn function_body(function: &Function<'_>) -> Option<(u32, u32)> {
    within(function.body.as_ref()?)
}

/// The first byte of a function body's first statement and the byte after its last.
fn within(body: &FunctionBody<'_>) -> Option<(u32, u32)> {
    let statements = &body.statements;

    Some((statements.first()?.span().start, statements.last()?.span().end))
}

/// The tokens the fixed form leaves out that only the tree tells apart (spec SIZE-1).
#[derive(Default)]
struct Dropped {
    /// Where an opening parenthesis around an expression or a type starts.
    opens: BTreeSet<u32>,
    /// Where the closing one ends.
    closes: BTreeSet<u32>,
    /// Where a `new` with no arguments ends, at its empty `()` where it has one.
    empty: BTreeSet<u32>,
    /// Where an arrow function's lone, plain parameter starts, which parentheses may wrap.
    lone: BTreeSet<u32>,
}

/// Writes a piece of a form to the form given: its tag, then its bytes after their length.
fn piece(form: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
    form.push(tag);
    form.extend_from_slice(&u32::try_from(bytes.len()).unwrap_or(u32::MAX).to_le_bytes());
    form.extend_from_slice(bytes);
}

/// The first bytes of the SHA-256 digest of the bytes given: a form's, or a file's text (duplication in
/// Vue templates and CSS spec TELL-4).
pub fn digest(bytes: &[u8]) -> [u8; DIGEST] {
    kept(bytes)
}

/// The digest of a file's text with each line ending read as LF, `\r\n` and a lone `\r` alike, so that
/// line endings alone never change it (duplication in Vue templates and CSS spec TELL-4, MARK-3).
pub fn text_digest(bytes: &[u8]) -> [u8; DIGEST] {
    let mut text = Vec::with_capacity(bytes.len());
    let mut bytes = bytes.iter().copied().peekable();

    while let Some(byte) = bytes.next() {
        if byte == b'\r' {
            bytes.next_if_eq(&b'\n');
            text.push(b'\n');
        } else {
            text.push(byte);
        }
    }

    digest(&text)
}

/// What a form of markup or CSS holds in place of a free part (duplication in Vue templates and CSS spec
/// TELL-3).
const MARK: u8 = b'*';

/// A form of markup or CSS as it is written: with each free part as the mark, and exactly (duplication in
/// Vue templates and CSS spec TELL-2, TELL-3).
#[derive(Debug, Default)]
pub struct Form {
    /// The form with each free part as the mark, which the digest is made from.
    pub loose: Vec<u8>,
    /// The form with nothing loosened, which the exact digest is made from.
    pub exact: Vec<u8>,
}

impl Form {
    /// Writes a sign of the form's structure to both.
    pub fn sign(&mut self, sign: u8) {
        self.loose.push(sign);
        self.exact.push(sign);
    }

    /// Writes a part that is compared as it is to both.
    pub fn part(&mut self, part: &str) {
        write(&mut self.loose, part);
        write(&mut self.exact, part);
    }

    /// Writes a free part: the mark to the loose form, and the part to the exact.
    pub fn free(&mut self, part: &str) {
        self.loose.push(MARK);
        write(&mut self.exact, part);
    }

    /// Writes another form after this one.
    pub fn append(&mut self, other: &Self) {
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

/// The first bytes of a form's SHA-256 digest.
fn kept(form: &[u8]) -> [u8; DIGEST] {
    let digest = Sha256::digest(form);
    let mut kept = [0; DIGEST];

    kept.copy_from_slice(&digest[..DIGEST]);
    kept
}

/// One statement or piece as the walk found it.
struct Raw {
    /// Where its form starts in the stream.
    from: usize,
    /// Where it ends.
    to: usize,
    /// Where its exact form starts in the exact stream, where there is one.
    exact_from: usize,
    /// Where it ends.
    exact_to: usize,
    /// Where the statement is in the text.
    span: Span,
    /// Where its copy is said to be: its span, but for a JSX text only what it renders, without the
    /// white space around it (spec SAME-1; duplication spec DUP-2).
    place: Span,
    /// Whether it can join a run.
    joins: bool,
    /// Where a piece's function body is.
    body: Option<(u32, u32)>,
}

/// Walks a program, writing the form of everything in it to one stream and noting where each
/// statement's and each piece's form is.
struct Former<'l> {
    /// What to loosen.
    lens: &'l Lens,
    /// The forms, end to end.
    stream: Vec<u8>,
    /// The exact forms, end to end, where the lens loosens anything.
    exact: Option<Vec<u8>>,
    /// Each list, by its kind, with its statements or pieces, in the order the walk met the lists.
    lists: Vec<(ListKind, Vec<Raw>)>,
    /// The statements and pieces the walk is inside, by their list and their place in it.
    open: Vec<(usize, usize)>,
    /// Whether the walk is in the callee chain of a test callee's call, where each call is part of the
    /// test's (spec COPY-3).
    chained: bool,
    /// Whether the walk is inside a test callee's call, where no item list is looked at (inside
    /// statements spec PIECE-3).
    testing: bool,
    /// Whether the walk is at a JSX attribute's string value.
    attribute: bool,
    /// The tokens the size leaves out.
    dropped: Dropped,
}

impl Former<'_> {
    /// Starts a list of the kind given, and gives its place.
    fn list(&mut self, kind: ListKind) -> usize {
        self.lists.push((kind, Vec::new()));
        self.lists.len() - 1
    }

    /// Walks one statement or piece of a list, noting where its form starts and ends in the stream.
    fn item(&mut self, list: usize, span: Span, joins: bool, body: Option<(u32, u32)>, walk: impl FnOnce(&mut Self)) {
        let index = self.lists[list].1.len();
        let exact = self.exact.as_ref().map_or(0, Vec::len);

        self.lists[list].1.push(Raw {
            from: self.stream.len(),
            to: self.stream.len(),
            exact_from: exact,
            exact_to: exact,
            span,
            place: span,
            joins,
            body,
        });
        self.open.push((list, index));
        walk(self);
        self.open.pop();
        self.lists[list].1[index].to = self.stream.len();
        self.lists[list].1[index].exact_to = self.exact.as_ref().map_or(0, Vec::len);
    }

    /// Writes a piece of both forms: its tag, then its bytes after their length.
    fn put(&mut self, tag: u8, bytes: &[u8]) {
        piece(&mut self.stream, tag, bytes);

        if let Some(exact) = &mut self.exact {
            piece(exact, tag, bytes);
        }
    }

    /// Writes the end of a node to both forms.
    fn close(&mut self) {
        self.stream.push(CLOSE);

        if let Some(exact) = &mut self.exact {
            exact.push(CLOSE);
        }
    }

    /// Writes a value the lens may loosen: where it is loosened, its placeholder to the form and the
    /// value to the exact form; where not, the value to both (spec SAME-2, FRESH-1).
    fn loose(&mut self, loosened: bool, placeholder: u8, tag: u8, bytes: &[u8]) {
        if !loosened {
            self.put(tag, bytes);

            return;
        }

        self.stream.push(placeholder);

        if let Some(exact) = &mut self.exact {
            piece(exact, tag, bytes);
        }
    }

    /// Writes a name, or its placeholder where names are loosened (spec SAME-2).
    fn name(&mut self, name: &str) {
        self.loose(self.lens.names, b'n', b'N', name.as_bytes());
    }

    /// Writes a string's value, or its placeholder where strings are loosened (spec SAME-2).
    fn string(&mut self, value: &str) {
        self.loose(self.lens.strings, b's', b'S', value.as_bytes());
    }

    /// Writes a number's value, or its placeholder where numbers are loosened (spec SAME-2).
    fn number(&mut self, value: &[u8]) {
        self.loose(self.lens.numbers, b'd', b'D', value);
    }

    /// Writes the values of a node that are neither names, strings nor numbers.
    fn flags(&mut self, values: fmt::Arguments<'_>) {
        self.put(b'f', values.to_string().as_bytes());
    }

    /// Notes the parentheses of a parenthesized expression or type, which the size leaves out.
    fn unwrapped(&mut self, span: Span) {
        self.dropped.opens.insert(span.start);
        self.dropped.closes.insert(span.end);
    }

    /// Notes an arrow function's lone, plain parameter, whose parentheses the size leaves out: one with
    /// no type, default, decorator or `?`, in a function with no type parameters and no return type.
    fn bare(&mut self, arrow: &ArrowFunctionExpression<'_>) {
        let params = &arrow.params;

        if let [only] = &params.items[..]
            && params.rest.is_none()
            && arrow.type_parameters.is_none()
            && arrow.return_type.is_none()
            && matches!(only.pattern, BindingPattern::BindingIdentifier(_))
            && only.type_annotation.is_none()
            && only.initializer.is_none()
            && only.decorators.is_empty()
            && !only.optional
        {
            self.dropped.lone.insert(only.span.start);
        }
    }

    /// Writes the values that make two nodes of one kind differ: every field oxc's `ContentEq` compares
    /// that is not a child node, and which optional child is present where two are of one type (spec
    /// SAME-1).
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per kind of node, a table read as one; split, it would scatter the table"
    )]
    fn values(&mut self, kind: AstKind<'_>) {
        match kind {
            AstKind::IdentifierName(node) => self.name(node.name.as_str()),
            AstKind::IdentifierReference(node) => self.name(node.name.as_str()),
            AstKind::BindingIdentifier(node) => self.name(node.name.as_str()),
            AstKind::LabelIdentifier(node) => self.name(node.name.as_str()),
            AstKind::PrivateIdentifier(node) => self.name(node.name.as_str()),
            AstKind::JSXIdentifier(node) => self.name(node.name.as_str()),
            AstKind::TSIndexSignatureName(node) => self.name(node.name.as_str()),
            // A JSX attribute's value written over lines keeps its line endings, as JSX has no escapes
            // (spec DUP-5).
            AstKind::StringLiteral(node) if self.attribute => self.string(&fed(&node.value.display().to_string())),
            AstKind::StringLiteral(node) => self.string(&node.value.display().to_string()),
            AstKind::TemplateElement(node) => {
                self.string(&template(node));
                self.flags(format_args!("{}", node.tail));
            }
            AstKind::JSXText(node) => self.string(&rendered(node.value.as_str())),
            AstKind::RegExpLiteral(node) => {
                self.string(&format!("/{}/{:?}", node.regex.pattern.text.as_str(), node.regex.flags));
            }
            AstKind::Directive(node) => self.string(node.directive.as_str()),
            AstKind::NumericLiteral(node) => self.number(&node.value.to_bits().to_le_bytes()),
            AstKind::BigIntLiteral(node) => self.number(node.value.as_str().as_bytes()),
            AstKind::BooleanLiteral(node) => self.flags(format_args!("{}", node.value)),
            AstKind::AccessorProperty(node) => self.flags(format_args!(
                "{:?}",
                (
                    &node.accessibility,
                    node.key.is_computed(),
                    &node.definite,
                    &node.r#override,
                    &node.r#static,
                    &node.r#type
                )
            )),
            // Where each hole in an array's destructuring sits is written here, and the walk passes over
            // the hole's own node.
            AstKind::ArrayAssignmentTarget(node) => self.flags(format_args!(
                "{:?}",
                node.elements
                    .iter()
                    .map(|element| !matches!(element, ArrayAssignmentTargetElement::Elision(_)))
                    .collect::<Vec<_>>()
            )),
            AstKind::ArrayPattern(node) => self.flags(format_args!(
                "{:?}",
                node.elements
                    .iter()
                    .map(|element| !matches!(element, ArrayPatternElement::Elision(_)))
                    .collect::<Vec<_>>()
            )),
            AstKind::ArrowFunctionExpression(node) => {
                self.flags(format_args!("{}", node.r#async));
                self.bare(node);
            }
            AstKind::AssignmentExpression(node) => {
                self.flags(format_args!("{:?}", node.operator));
            }
            AstKind::AssignmentTargetPropertyProperty(node) => {
                self.flags(format_args!("{}", node.name.is_computed()));
            }
            AstKind::BinaryExpression(node) => self.flags(format_args!("{:?}", node.operator)),
            AstKind::BindingProperty(node) => {
                self.flags(format_args!("{:?}", (node.key.is_computed(), &node.shorthand)));
            }
            AstKind::CallExpression(node) => self.flags(format_args!("{}", node.optional)),
            AstKind::Class(node) => self.flags(format_args!("{:?}", (&node.declare, &node.r#abstract, &node.r#type))),
            AstKind::ComputedMemberExpression(node) => {
                self.flags(format_args!("{}", node.optional));
            }
            AstKind::ExportAllDeclaration(node) => {
                self.flags(format_args!("{:?}", node.export_kind));
            }
            AstKind::ExportNamedDeclaration(node) => {
                self.flags(format_args!("{:?}", node.export_kind));
            }
            AstKind::ExportSpecifier(node) => self.flags(format_args!("{:?}", node.export_kind)),
            AstKind::ForOfStatement(node) => self.flags(format_args!("{}", node.r#await)),
            AstKind::ForStatement(node) => self.flags(format_args!(
                "{:?}",
                (node.init.is_some(), node.test.is_some(), node.update.is_some())
            )),
            AstKind::FormalParameter(node) => self.flags(format_args!(
                "{:?}",
                (&node.accessibility, &node.optional, &node.r#override, &node.readonly)
            )),
            AstKind::FormalParameters(node) => self.flags(format_args!("{:?}", node.kind)),
            AstKind::Function(node) => self.flags(format_args!(
                "{:?}",
                (&node.declare, &node.generator, &node.r#async, &node.r#type)
            )),
            AstKind::ImportDeclaration(node) => {
                self.flags(format_args!("{:?}", (&node.import_kind, &node.phase)));
            }
            AstKind::ImportExpression(node) => self.flags(format_args!("{:?}", node.phase)),
            AstKind::ImportSpecifier(node) => self.flags(format_args!("{:?}", node.import_kind)),
            AstKind::JSDocNullableType(node) => self.flags(format_args!("{}", node.postfix)),
            AstKind::JSDocNonNullableType(node) => self.flags(format_args!("{}", node.postfix)),
            AstKind::LogicalExpression(node) => self.flags(format_args!("{:?}", node.operator)),
            AstKind::MethodDefinition(node) => self.flags(format_args!(
                "{:?}",
                (
                    &node.accessibility,
                    node.key.is_computed(),
                    &node.kind,
                    &node.optional,
                    &node.r#override,
                    &node.r#static,
                    &node.r#type
                )
            )),
            AstKind::NewExpression(node) if node.arguments.is_empty() => {
                self.dropped.empty.insert(node.span.end);
            }
            // A method is written with the values a property has, so that the two kinds of node make forms of
            // one shape: whether its key is computed, its kind, whether it is a method, and its shorthand.
            AstKind::ObjectProperty(node) => {
                self.flags(format_args!(
                    "({}, Init, false, {})",
                    node.key.is_computed(),
                    node.shorthand
                ));
            }
            AstKind::ObjectMethodProperty(node) => {
                let (kind, method) = match node.kind {
                    ObjectMethodKind::Method => ("Init", true),
                    ObjectMethodKind::Get => ("Get", false),
                    ObjectMethodKind::Set => ("Set", false),
                };

                self.flags(format_args!("({}, {kind}, {method}, false)", node.key.is_computed()));
            }
            AstKind::PrivateFieldExpression(node) => {
                self.flags(format_args!("{}", node.optional));
            }
            AstKind::PropertyDefinition(node) => self.flags(format_args!(
                "{:?}",
                (
                    &node.accessibility,
                    node.key.is_computed(),
                    &node.declare,
                    &node.definite,
                    &node.optional,
                    &node.r#override,
                    &node.r#static,
                    &node.r#type,
                    &node.readonly
                )
            )),
            AstKind::StaticMemberExpression(node) => {
                self.flags(format_args!("{}", node.optional));
            }
            AstKind::TSConstructorType(node) => self.flags(format_args!("{}", node.r#abstract)),
            AstKind::TSEnumDeclaration(node) => {
                self.flags(format_args!("{:?}", (&node.declare, &node.r#const)));
            }
            AstKind::TSExternalModuleDeclaration(node) => {
                self.flags(format_args!("{}", node.declare));
            }
            AstKind::TSGlobalDeclaration(node) => self.flags(format_args!("{}", node.declare)),
            AstKind::TSImportEqualsDeclaration(node) => {
                self.flags(format_args!("{:?}", node.import_kind));
            }
            AstKind::TSIndexSignature(node) => {
                self.flags(format_args!("{:?}", (&node.r#static, &node.readonly)));
            }
            AstKind::TSInterfaceDeclaration(node) => self.flags(format_args!("{}", node.declare)),
            AstKind::TSMappedType(node) => self.flags(format_args!(
                "{:?}",
                (
                    &node.optional,
                    &node.readonly,
                    node.name_type.is_some(),
                    node.type_annotation.is_some()
                )
            )),
            AstKind::TSMethodSignature(node) => {
                self.flags(format_args!(
                    "{:?}",
                    (node.key.is_computed(), &node.kind, &node.optional)
                ));
            }
            AstKind::TSNamedTupleMember(node) => self.flags(format_args!("{}", node.optional)),
            AstKind::TSNamespaceDeclaration(node) => {
                self.flags(format_args!("{:?}", (&node.declare, &node.kind)));
            }
            AstKind::TSPropertySignature(node) => {
                self.flags(format_args!(
                    "{:?}",
                    (node.key.is_computed(), &node.optional, &node.readonly)
                ));
            }
            AstKind::TSTypeAliasDeclaration(node) => self.flags(format_args!("{}", node.declare)),
            AstKind::TSTypeOperator(node) => self.flags(format_args!("{:?}", node.operator)),
            AstKind::TSTypeParameter(node) => self.flags(format_args!(
                "{:?}",
                (
                    &node.r#in,
                    &node.out,
                    &node.r#const,
                    node.constraint.is_some(),
                    node.default.is_some()
                )
            )),
            AstKind::TSTypePredicate(node) => self.flags(format_args!("{}", node.asserts)),
            AstKind::UnaryExpression(node) => self.flags(format_args!("{:?}", node.operator)),
            AstKind::UpdateExpression(node) => {
                self.flags(format_args!("{:?}", (&node.operator, &node.prefix)));
            }
            AstKind::VariableDeclaration(node) => {
                self.flags(format_args!("{:?}", (&node.declare, &node.kind)));
            }
            AstKind::VariableDeclarator(node) => self.flags(format_args!("{}", node.definite)),
            AstKind::WithClause(node) => self.flags(format_args!("{:?}", node.keyword)),
            AstKind::YieldExpression(node) => self.flags(format_args!("{}", node.delegate)),
            _ => {}
        }
    }
}

impl<'a> Visit<'a> for Former<'_> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        match kind {
            // Parentheses that change nothing are not part of the shape (spec SAME-1).
            AstKind::ParenthesizedExpression(node) => self.unwrapped(node.span),
            AstKind::TSParenthesizedType(node) => self.unwrapped(node.span),
            // A JSX text that holds only white space is not part of the shape (spec SAME-1).
            AstKind::JSXText(node) if rendered(node.value.as_str()).is_empty() => {}
            _ => {
                // The name is part of every fingerprint a person may have accepted, so a method in an object
                // literal keeps the name of the property it is.
                let named = match kind.ty() {
                    AstType::ObjectMethodProperty => AstType::ObjectProperty,
                    other => other,
                };

                self.put(b'w', format!("{named:?}").as_bytes());
                self.values(kind);
            }
        }
    }

    fn leave_node(&mut self, kind: AstKind<'a>) {
        match kind {
            AstKind::ParenthesizedExpression(_) | AstKind::TSParenthesizedType(_) => {}
            AstKind::JSXText(node) if rendered(node.value.as_str()).is_empty() => {}
            _ => self.close(),
        }
    }

    fn visit_statements(&mut self, statements: &ArenaVec<'a, Statement<'a>>) {
        let list = self.list(ListKind::Statements);

        for statement in statements {
            // An import never joins a run (spec COPY-2).
            let joins = !matches!(
                statement,
                Statement::ImportDeclaration(_)
                    | Statement::ExportAllDeclaration(_)
                    | Statement::ExportFromDeclaration(_)
                    | Statement::TSImportEqualsDeclaration(_)
            );

            self.item(list, statement.span(), joins, None, |former| {
                former.visit_statement(statement);
            });
        }
    }

    fn visit_class_elements(&mut self, elements: &ArenaVec<'a, ClassElement<'a>>) {
        let list = self.list(ListKind::Statements);

        for element in elements {
            self.item(list, element.span(), true, None, |former| {
                former.visit_class_element(element);
            });
        }
    }

    fn visit_object_property_kinds(&mut self, properties: &ArenaVec<'a, ObjectPropertyKind<'a>>) {
        // Nothing inside a test callee's call is looked at for pieces (inside statements spec PIECE-3).
        if self.testing || properties.is_empty() {
            walk::walk_object_property_kinds(self, properties);

            return;
        }

        let list = self.list(ListKind::Properties);

        for property in properties {
            let body = match property {
                ObjectPropertyKind::ObjectProperty(property) => body(&property.value),
                ObjectPropertyKind::MethodProperty(method) => function_body(&method.value),
                ObjectPropertyKind::SpreadProperty(_) => None,
            };

            self.item(list, property.span(), true, body, |former| {
                former.visit_object_property_kind(property);
            });
        }
    }

    fn visit_jsx_children(&mut self, children: &ArenaVec<'a, JSXChild<'a>>) {
        if self.testing {
            walk::walk_jsx_children(self, children);

            return;
        }

        // A JSX text of white space only is no child (spec SAME-1).
        let blank =
            |child: &JSXChild<'a>| matches!(child, JSXChild::Text(text) if rendered(text.value.as_str()).is_empty());

        if children.iter().all(blank) {
            walk::walk_jsx_children(self, children);

            return;
        }

        let list = self.list(ListKind::Children);

        for child in children {
            if blank(child) {
                self.visit_jsx_child(child);

                continue;
            }

            let body = match child {
                JSXChild::ExpressionContainer(container) => container.expression.as_expression().and_then(body),
                _ => None,
            };

            let index = self.lists[list].1.len();

            self.item(list, child.span(), true, body, |former| former.visit_jsx_child(child));

            if let JSXChild::Text(text) = child {
                let source = text.raw.as_ref().map_or(text.value.as_str(), |raw| raw.as_str());
                let before = u32::try_from(source.len() - source.trim_start().len()).unwrap_or(0);
                let after = u32::try_from(source.len() - source.trim_end().len()).unwrap_or(0);

                self.lists[list].1[index].place = Span::new(text.span.start + before, text.span.end - after);
            }
        }
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let test = self.chained
            || functions::callee(&call.callee).is_some_and(|chain| self.lens.test_callees.contains(&chain));

        if !test {
            walk::walk_call_expression(self, call);

            return;
        }

        // A statement or a piece that holds a test callee's call joins no run (spec COPY-3; inside
        // statements spec PIECE-3).
        if !self.chained {
            for &(list, index) in &self.open {
                self.lists[list].1[index].joins = false;
            }
        }

        let kind = AstKind::CallExpression(self.alloc(call));
        let chained = self.chained;
        let testing = self.testing;

        self.enter_node(kind);
        self.testing = true;
        self.chained = true;
        self.visit_expression(&call.callee);
        self.chained = false;

        if let Some(arguments) = &call.type_arguments {
            self.visit_ts_type_parameter_instantiation(arguments);
        }

        // Nothing inside a test callee's callback is looked at (spec COPY-3).
        for argument in call.arguments.iter().filter(|argument| {
            !matches!(
                argument,
                Argument::FunctionExpression(_) | Argument::ArrowFunctionExpression(_)
            )
        }) {
            self.visit_argument(argument);
        }

        self.chained = chained;
        self.testing = testing;
        self.leave_node(kind);
    }

    fn visit_jsx_attribute_value(&mut self, value: &JSXAttributeValue<'a>) {
        self.attribute = matches!(value, JSXAttributeValue::StringLiteral(_));
        walk::walk_jsx_attribute_value(self, value);
        self.attribute = false;
    }

    // A hole in an array's destructuring is written with the array's own values, not as a node.
    fn visit_array_assignment_target_element(&mut self, element: &ArrayAssignmentTargetElement<'a>) {
        if !matches!(element, ArrayAssignmentTargetElement::Elision(_)) {
            walk::walk_array_assignment_target_element(self, element);
        }
    }

    fn visit_array_pattern_element(&mut self, element: &ArrayPatternElement<'a>) {
        if !matches!(element, ArrayPatternElement::Elision(_)) {
            walk::walk_array_pattern_element(self, element);
        }
    }

    fn visit_property_key(&mut self, key: &PropertyKey<'a>) {
        // A key written in quotes is the name it spells; a computed key is not a name (spec SAME-1).
        if let PropertyKey::StaticStringLiteral(literal) = key {
            self.put(b'w', b"IdentifierName");
            self.name(&literal.value.display().to_string());
            self.close();
        } else {
            walk::walk_property_key(self, key);
        }
    }
}

/// The tokens a size counts, with the lines they cover (spec SIZE-1).
struct Counted {
    /// Where each starts, in order.
    starts: Vec<u32>,
    /// The line each starts on: for a JSX text, the first line it holds more than white space on.
    on: Vec<usize>,
    /// The line each ends on: for a JSX text, the last line it holds more than white space on.
    off: Vec<usize>,
    /// How many lines past its first each holds: every line it covers, but for a JSX text only those
    /// it holds more than white space on, as the rest add nothing to what JSX renders (spec SAME-1).
    over: Vec<usize>,
    /// How many lines the tokens before each, and before the end, cover past the first line of the
    /// first of them: a token adds the lines it covers past its first, and its first where the token
    /// before it ends on another.
    breaks: Vec<u64>,
}

impl Counted {
    /// The tokens of a program the fixed form counts: all but every `;`, a `,` just before a closing
    /// bracket, the parentheses the walk dropped, an empty `()` after `new`, the parentheses around an
    /// arrow function's lone parameter, and a JSX text of white space only.
    fn of(tokens: &[Token], text: &str, lines: &Lines<'_>, dropped: &Dropped) -> Self {
        let tokens: Vec<&Token> = tokens
            .iter()
            .filter(|token| !matches!(token.kind(), Kind::Skip | Kind::Eof))
            .collect();
        let offset = |at: u32| usize::try_from(at).unwrap_or(usize::MAX);
        let mut kept = vec![true; tokens.len()];

        for (index, token) in tokens.iter().enumerate() {
            let before = index
                .checked_sub(1)
                .and_then(|before| tokens.get(before))
                .map(|before| before.kind());
            let next = tokens.get(index + 1).map(|next| next.kind());

            match token.kind() {
                Kind::Semicolon => kept[index] = false,
                Kind::Comma if matches!(next, Some(Kind::RParen | Kind::RBrack | Kind::RCurly)) => {
                    kept[index] = false;
                }
                Kind::LParen if dropped.opens.contains(&token.start()) => kept[index] = false,
                Kind::RParen if dropped.closes.contains(&token.end()) => kept[index] = false,
                Kind::RParen if dropped.empty.contains(&token.end()) && matches!(before, Some(Kind::LParen)) => {
                    kept[index] = false;
                    kept[index - 1] = false;
                }
                Kind::JSXText => {
                    let piece = text.get(offset(token.start())..offset(token.end()));

                    if piece.is_none_or(|piece| piece.trim().is_empty()) {
                        kept[index] = false;
                    }
                }
                _ => {}
            }

            if dropped.lone.contains(&token.start())
                && matches!(before, Some(Kind::LParen))
                && matches!(next, Some(Kind::RParen))
            {
                kept[index - 1] = false;
                kept[index + 1] = false;
            }
        }

        let mut starts = Vec::new();
        let mut on = Vec::new();
        let mut off = Vec::new();
        let mut over = Vec::new();

        for (token, kept) in tokens.iter().zip(kept) {
            if kept {
                let piece = (token.kind() == Kind::JSXText)
                    .then(|| text.get(offset(token.start())..offset(token.end())))
                    .flatten();
                let (first, last, held) = if let Some(piece) = piece {
                    let blank = u32::try_from(piece.len() - piece.trim_start().len()).unwrap_or(0);
                    let content = u32::try_from(piece.trim_end().len()).unwrap_or(u32::MAX);
                    let held = piece
                        .trim_start()
                        .split('\n')
                        .skip(1)
                        .filter(|line| !line.trim().is_empty())
                        .count();

                    (
                        lines.at(token.start() + blank),
                        lines.at(token.start() + content.saturating_sub(1)),
                        held,
                    )
                } else {
                    let first = lines.at(token.start());
                    let last = lines.at(token.end().saturating_sub(1).max(token.start()));

                    (first, last, last - first)
                };

                starts.push(token.start());
                on.push(first);
                off.push(last);
                over.push(held);
            }
        }

        let mut breaks = Vec::with_capacity(on.len() + 1);

        breaks.push(0);

        for (index, line) in on.iter().enumerate() {
            let new = index > 0 && off[index - 1] != *line;
            let held = u64::try_from(over[index]).unwrap_or(u64::MAX);

            breaks.push(breaks[index] + u64::from(new) + held);
        }

        Self {
            starts,
            on,
            off,
            over,
            breaks,
        }
    }

    /// One statement or piece, with its digests, its size and its place.
    fn item(&self, raw: &Raw, stream: &[u8], exact: Option<&[u8]>, lines: &Lines<'_>) -> Item {
        let first = self.starts.partition_point(|start| *start < raw.span.start);
        let after = self.starts.partition_point(|start| *start < raw.span.end);
        let digest = kept(&stream[raw.from..raw.to]);

        Item {
            digest,
            exact: exact.map_or(digest, |exact| kept(&exact[raw.exact_from..raw.exact_to])),
            joins: raw.joins,
            tokens: u64::try_from(after - first).unwrap_or(u64::MAX),
            lines: (after > first).then(|| Held {
                first: self.on[first],
                last: self.off[after - 1],
                count: 1 + u64::try_from(self.over[first]).unwrap_or(u64::MAX) + self.breaks[after]
                    - self.breaks[first + 1],
            }),
            start: raw.place.start,
            end: raw.place.end,
            line: lines.at(raw.place.start),
            end_line: lines.at(raw.place.end.saturating_sub(1)),
            body: raw.body,
        }
    }
}
