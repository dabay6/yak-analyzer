//! What an import is, and what a script's names are: parsing a script and finding every import in it,
//! the names each brings in, what the script exports, and what of each import's target it uses (spec
//! PARSE-1 to PARSE-4, IMP-1 to IMP-4, USE-1, USE-2; comparison spec DYN-1 to DYN-3); and, for the
//! graph, each place its code names an import's binding or one of its own exports (yak-graph spec
//! FACT-1).

#[cfg(test)]
mod tests;

use oxc_allocator::Allocator;
use oxc_ast::AstKind;
use oxc_ast::ast::{
    Argument, ArrayPatternElement, BindingIdentifier, BindingPattern, CallExpression, Declaration,
    ExportAllDeclaration, ExportDefaultDeclarationKind, ExportFromDeclaration, Expression, ImportDeclaration,
    ImportDeclarationSpecifier, ImportExpression, JSXMemberExpressionObject, ModuleExportName, ObjectExpression,
    ObjectMethodKind, ObjectPattern, ObjectPropertyKind, Program, PropertyKey, Statement, StringLiteral,
    TSImportEqualsDeclaration, TSImportType, TSImportTypeQualifier, TSModuleReference, TSTypeName, UnaryOperator,
    VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_parser::config::RuntimeParserConfig;
use oxc_semantic::{AstNodes, NodeId, Semantic, SemanticBuilder, SymbolId};
use oxc_span::{GetSpan, SourceType, Span};

use crate::duplication::Lens;
use crate::facts::Argument as Call;
use crate::forms::{self, List};
use crate::functions::{self, Unit};
use crate::strings::{self, Text};

/// The name an import or an export has for the whole of a file: its namespace, or all it exports.
pub const EVERY: &str = "*";

/// The name of a file's default export.
pub const DEFAULT: &str = "default";

/// How much a parse reads beyond its check (duplicates at fallow's time spec ONLY-2, ONLY-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// The statement lists through the lens alone, for duplication's own reading.
    Lists,
    /// The imports, the exports, the uses, the functions, and the statement lists where a lens is given.
    Whole,
    /// All `Whole` reads, and where its code names things and the strings it uses, for the graph
    /// (yak-graph spec FACT-1).
    Facts,
}

/// How an import is written (spec IMP-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// `import … from '…'`, or `import '…'`.
    Import,
    /// `export … from '…'`.
    Export,
    /// `export * from '…'`, and `export * as name from '…'`.
    ExportAll,
    /// `import name = require('…')`.
    ImportEquals,
    /// `import('…')` with a literal.
    Dynamic,
    /// `require('…')` with a literal, where `require` is the bare name.
    Require,
    /// `import('…')` written where a type is expected.
    TypeImport,
    /// The `src` of a Vue component's script block, or of an HTML page's script element.
    Src,
}

impl Form {
    /// The form's name in what `graph` prints.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Export => "export",
            Self::ExportAll => "export-all",
            Self::ImportEquals => "import-equals",
            Self::Dynamic => "dynamic",
            Self::Require => "require",
            Self::TypeImport => "type-import",
            Self::Src => "src",
        }
    }
}

/// One name an import brings in (spec USE-1).
#[derive(Debug, PartialEq, Eq)]
pub struct Name {
    /// The export of the target it names: the export's name, `default`, or `*` for the namespace.
    #[expect(
        clippy::struct_field_names,
        reason = "a `Name` is a name an import brings in, and this is the export's own name, as spec USE-1 says"
    )]
    pub name: String,
    /// The binding it makes in the importing file, where it makes one.
    pub local: Option<String>,
    /// The names the importing file offers it under again, each of which passes a use on to the target
    /// (spec USE-2, USE-2a).
    pub exported: Vec<String>,
    /// The line each name of `exported` is written on in its `export` statement, in the same order,
    /// counted from one (re-export spec REX-2a).
    pub lines: Vec<usize>,
}

/// One use an import makes of its target (spec USE-2).
#[derive(Debug, PartialEq, Eq)]
pub struct Used {
    /// The export used, or none for every export of the target.
    pub name: Option<String>,
    /// The line the use counts from, counted from one.
    pub line: usize,
}

/// One import.
#[derive(Debug, PartialEq, Eq)]
pub struct Import {
    /// The specifier as it is written.
    pub specifier: String,
    /// How it is written.
    pub form: Form,
    /// Whether it brings in types alone: `import type`, `export type`, a type import, or an `import`
    /// or `export … from` all of whose names are marked `type`.
    pub type_only: bool,
    /// The line it begins on, counted from one.
    pub line: usize,
    /// The names it brings in, in the order they are written (spec USE-1).
    pub names: Vec<Name>,
    /// What of its target the importing file uses through it (spec USE-2).
    pub uses: Vec<Used>,
}

impl Import {
    /// Whether the specifier carries a query or a fragment: a `?`, or a `#` that is not its first
    /// character (spec IMP-4).
    pub fn has_query(&self) -> bool {
        self.specifier.contains('?') || self.specifier.get(1..).is_some_and(|rest| rest.contains('#'))
    }
}

/// One name a file's own `export` statements offer, declared in the file (spec USE-1).
#[derive(Debug, PartialEq, Eq)]
pub struct Export {
    /// Its name; `default` for the default export.
    pub name: String,
    /// Whether it is a type, an interface or a type alias or a namespace of types alone, and not a
    /// value.
    pub is_type: bool,
    /// The line its name is on, counted from one.
    pub line: usize,
    /// The column its name begins at, counted from one in UTF-16 code units.
    pub column: usize,
    /// Whether the file itself refers to it, apart from exporting it (spec USE-2).
    pub used_in_file: bool,
}

/// What reading a script found.
#[derive(Debug, Default)]
pub struct Read {
    /// Its imports, in the order they are written.
    pub imports: Vec<Import>,
    /// How many calls of `import(…)` or `require(…)` have an argument that cannot be followed
    /// (spec IMP-2).
    pub computed: usize,
    /// The names its own `export` statements offer, in the order they are written (spec USE-1).
    pub exports: Vec<Export>,
    /// The uses a file makes of its own exports from outside its scripts, as a Vue component's
    /// template does (spec USE-4).
    pub named: Vec<Used>,
    /// Its functions, classes and object literals, in source order, from which its functions' names
    /// and scores are read (complexity spec FN-3).
    pub units: Vec<Unit>,
    /// Its statement lists, where duplication is looked for; none otherwise (duplication spec COPY-5).
    pub lists: Vec<List>,
    /// Each place its code names an import's binding or one of its own exports, where its facts are read
    /// (yak-graph spec FACT-1).
    pub refers: Vec<Refer>,
    /// The strings its code uses, and where, where its facts are read (yak-graph spec FACT-1, FACT-4).
    pub strings: Vec<Text>,
    /// The members of its exported object literals, at any depth, each once, where its facts are read
    /// (yak-graph spec FACT-9).
    pub members: Vec<Member>,
}

/// A member of an exported object literal, a symbol of its own (yak-graph spec FACT-9).
#[derive(Debug, PartialEq, Eq)]
pub struct Member {
    /// Its path from the export, the export's name first, as `Uri.billing.run`.
    pub name: String,
    /// The line its key is on, counted from one.
    pub line: usize,
}

/// One place a script's code names an import's binding, or one of the script's own exports (yak-graph
/// spec FACT-1).
#[derive(Debug, PartialEq)]
pub struct Refer {
    /// What it names.
    pub to: Named,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The script's own exports whose declaration holds it, each as the innermost member of an exported
    /// object that holds it where one does; none when it lies outside every one (yak-graph spec FACT-9).
    pub within: Vec<String>,
    /// When it is an argument of a call, that call.
    pub call: Option<Call>,
    /// The members read off it by name, one after another, as `billing` and `run` in `Uri.billing.run`;
    /// for a namespace, those after the export read off it (yak-graph spec FACT-9).
    pub members: Vec<String>,
}

/// What a place in a script's code names.
#[derive(Debug, PartialEq, Eq)]
pub enum Named {
    /// An export of what the import at this place in the list leads to, by its name, or none for every
    /// export.
    Import {
        /// The import's place in the list of imports.
        import: usize,
        /// The export's name, or none for every export.
        name: Option<String>,
    },
    /// The script's own export of this name.
    Own(String),
}

/// The script's own exports, each with the code of its declaration.
#[derive(Debug, Default)]
pub struct Holders(Vec<(Span, String)>);

impl Holders {
    /// The names of the exports whose declaration holds the offset given, each once, in the order of the
    /// exports; where a member of an exported object holds it, the innermost such member in place of its
    /// export (yak-graph spec FACT-9).
    pub fn of(&self, offset: u32) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();

        for (span, name) in &self.0 {
            if span.start <= offset && offset < span.end && !names.contains(name) {
                names.push(name.clone());
            }
        }

        names
            .iter()
            .filter(|name| {
                !names.iter().any(|other| {
                    other
                        .strip_prefix(name.as_str())
                        .is_some_and(|rest| rest.starts_with('.'))
                })
            })
            .cloned()
            .collect()
    }
}

/// Why a script did not parse: the line of the first syntax error, where there is one, and its message.
#[derive(Debug)]
pub struct Broken {
    /// The line, counted from one.
    pub line: Option<usize>,
    /// What the parser said.
    pub message: String,
}

/// Parses a script, as a module first and then as a script, and finds, as deep as the depth given says,
/// its imports and its names (spec PARSE-1), its statement lists through the lens where one is given
/// (duplication spec COPY-5), and where its code names things and the strings it uses (yak-graph spec
/// FACT-1).
pub fn read(path: &str, text: &str, lens: Option<&Lens>, depth: Depth) -> Result<Read, Broken> {
    read_as(text, source_type(path), false, lens, depth)
}

/// Parses a Vue component's script block in the language its `lang` names: `ts`, `tsx`, `js` or
/// `jsx`, and JavaScript when it names none; nothing for a block in any other language (spec PARSE-3).
pub fn read_block(text: &str, lang: Option<&str>, lens: Option<&Lens>, depth: Depth) -> Option<Result<Read, Broken>> {
    let source_type = match lang {
        None | Some("js" | "jsx") => SourceType::jsx(),
        Some("ts") => SourceType::ts(),
        Some("tsx") => SourceType::tsx(),
        Some(_) => return None,
    };

    Some(read_as(text, source_type, true, lens, depth))
}

/// The places each import given is used, as its uses say, each outside every export, with an import that
/// brings in no name using all of its target: for a file whose code is not parsed whole, as an MDX
/// document's or an HTML page's (yak-graph spec FACT-1).
pub fn outside(imports: &[Import]) -> Vec<Refer> {
    let mut refers = Vec::new();

    for (index, import) in imports.iter().enumerate() {
        let every = import.names.is_empty() && import.uses.is_empty();

        refers.extend(
            import
                .uses
                .iter()
                .map(|used| (used.name.clone(), used.line))
                .chain(every.then_some((None, import.line)))
                .map(|(name, line)| Refer {
                    to: Named::Import { import: index, name },
                    line,
                    within: Vec::new(),
                    call: None,
                    members: Vec::new(),
                }),
        );
    }

    refers
}

/// Parses statements of an MDX document as a JavaScript module and keeps the `import` and `export …
/// from` statements among them, and nothing else (spec PARSE-4).
pub fn read_statements(text: &str) -> Result<Vec<Import>, Broken> {
    parse(text, SourceType::jsx().with_module(true), false, None, Depth::Whole).map(|read| {
        read.imports
            .into_iter()
            .filter(|import| matches!(import.form, Form::Import | Form::Export | Form::ExportAll))
            .collect()
    })
}

/// Parses as a module first and then as a script.
fn read_as(
    text: &str,
    source_type: SourceType,
    component: bool,
    lens: Option<&Lens>,
    depth: Depth,
) -> Result<Read, Broken> {
    let module = source_type.with_module(true);

    match parse(text, module, component, lens, depth) {
        Ok(read) => Ok(read),
        Err(broken) => parse(text, module.with_script(true), component, lens, depth).map_err(|_| broken),
    }
}

/// The language of a script, from its name. A type declaration file is TypeScript, and JavaScript allows
/// JSX whatever its ending.
fn source_type(path: &str) -> SourceType {
    let typescript = [".ts", ".mts", ".cts"].iter().any(|ending| path.ends_with(ending));
    let declaration = [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|ending| path.ends_with(ending));

    #[expect(
        clippy::case_sensitive_file_extension_comparisons,
        reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
    )]
    let tsx = path.ends_with(".tsx");

    if tsx {
        SourceType::tsx()
    } else if typescript {
        SourceType::ts().with_typescript_definition(declaration)
    } else {
        SourceType::jsx()
    }
}

/// Parses once with the source type given. With a lens, the parser keeps its tokens, and the statement
/// lists are read first (duplication spec COPY-5); at `Depth::Lists` nothing else is (duplicates at
/// fallow's time spec ONLY-2, ONLY-4). In a Vue component's block, the default export is the component
/// itself, so what it names is used and not passed on (spec USE-4). At `Depth::Facts`, the places its
/// code names things and the strings it uses are read too (yak-graph spec FACT-1).
fn parse(
    text: &str,
    source_type: SourceType,
    component: bool,
    lens: Option<&Lens>,
    depth: Depth,
) -> Result<Read, Broken> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, source_type)
        .with_config(RuntimeParserConfig::new(lens.is_some()))
        .parse();
    let lines = Lines::of(text);

    if let Some(error) = parsed.diagnostics.iter().next() {
        let line = error.labels.first().map(|label| lines.at(label.offset()));

        return Err(Broken {
            line,
            message: error.message.to_string(),
        });
    }

    if parsed.fatal_error {
        return Err(Broken {
            line: None,
            message: "the parser stopped".to_owned(),
        });
    }

    let lists = lens.map_or_default(|lens| forms::lists(&parsed.program, &parsed.tokens, text, &lines, lens));

    if depth == Depth::Lists {
        return Ok(Read {
            lists,
            ..Read::default()
        });
    }

    // The binding analysis is oxc's: each reference tied to the binding it names (spec USE-1).
    let semantic = SemanticBuilder::new()
        .with_build_nodes(true)
        .build(&parsed.program)
        .semantic;
    let mut finder = Finder {
        lines: &lines,
        semantic: &semantic,
        component,
        imports: Vec::new(),
        computed: 0,
        bound: Vec::new(),
        loads: Vec::new(),
        holders: Vec::new(),
        named: Vec::new(),
        members: Vec::new(),
    };

    finder.visit_program(&parsed.program);

    let exports = finder.exports(&parsed.program);

    finder.followed();
    finder.used();

    let holders = Holders(std::mem::take(&mut finder.holders));
    let (refers, strings, members) = if depth == Depth::Facts {
        let refers = std::mem::take(&mut finder.named)
            .into_iter()
            .map(|(to, offset, call, members)| Refer {
                to,
                line: lines.at(offset),
                within: holders.of(offset),
                call,
                members,
            })
            .collect();
        let imported = finder
            .bound
            .iter()
            .map(|(symbol, import, name)| (*symbol, (*import, finder.imports[*import].names[*name].name.clone())))
            .collect();

        (
            refers,
            strings::find(&parsed.program, &semantic, &lines, &holders, &imported),
            std::mem::take(&mut finder.members),
        )
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };

    // The functions are found and scored in the same parse (complexity spec FN-3).
    let units = functions::units(&parsed.program, &semantic, &lines);

    Ok(Read {
        imports: finder.imports,
        computed: finder.computed,
        exports,
        named: Vec::new(),
        units,
        lists,
        refers,
        strings,
        members,
    })
}

/// Where each line of a text begins, to turn an offset into a line and a column.
pub struct Lines<'t> {
    /// The text.
    text: &'t str,
    /// The offset each line begins at.
    starts: Vec<usize>,
}

impl<'t> Lines<'t> {
    /// The starts of the lines of a text.
    pub fn of(text: &'t str) -> Self {
        Self {
            text,
            starts: std::iter::once(0)
                .chain(text.match_indices('\n').map(|(at, _)| at + 1))
                .collect(),
        }
    }

    /// The line an offset lies on, counted from one.
    pub fn at(&self, offset: u32) -> usize {
        let offset = usize::try_from(offset).unwrap_or(usize::MAX);

        self.starts.partition_point(|start| *start <= offset)
    }

    /// The line an offset lies on and its column there, each counted from one, the column in UTF-16
    /// code units, as SARIF counts one.
    pub fn place(&self, offset: u32) -> (usize, usize) {
        let line = self.at(offset);
        let start = self.starts[line - 1];
        let before = usize::try_from(offset)
            .ok()
            .and_then(|offset| self.text.get(start..offset))
            .unwrap_or_default();

        (line, before.encode_utf16().count() + 1)
    }
}

/// Walks a program and collects its imports, with the names each brings in.
struct Finder<'s, 'a> {
    lines: &'s Lines<'s>,
    semantic: &'s Semantic<'a>,
    component: bool,
    imports: Vec<Import>,
    computed: usize,
    /// The binding each name of an import makes: its symbol, and the places of the import and of the
    /// name in their lists.
    bound: Vec<(SymbolId, usize, usize)>,
    /// Each `import()` and `require()` with a literal: its place in the list of imports, its node, and
    /// whether its result is a promise of the module, as an `import()`'s is, rather than the module
    /// (spec DYN-1).
    loads: Vec<(usize, NodeId, bool)>,
    /// The code of each of the script's own exports' declarations, with the export's name (yak-graph spec
    /// FACT-1).
    holders: Vec<(Span, String)>,
    /// Each place the code names an import's binding or an own export, by its offset, with the call it
    /// is an argument of and the members read off it by name (yak-graph spec FACT-1, FACT-9).
    named: Vec<(Named, u32, Option<Call>, Vec<String>)>,
    /// The members of the exported object literals (yak-graph spec FACT-9).
    members: Vec<Member>,
}

/// What the uses of what an `import()` or a `require()` loads read off it (spec DYN-1, DYN-2).
#[derive(Default)]
struct Reads {
    /// Each export read by its name, with the offset of the read and the call it is an argument of.
    names: Vec<(String, u32, Option<Call>)>,
    /// Whether a use passes the result on, or reads it in a way that can't be followed, so that it
    /// uses every export.
    every: bool,
    /// The bindings that hold the module or its promise, which a Vue component's template may name
    /// (spec USE-4).
    bindings: Vec<String>,
}

impl<'a> Finder<'_, 'a> {
    /// Records one import and returns its place in the list.
    fn found(&mut self, specifier: String, form: Form, type_only: bool, span: Span) -> usize {
        self.imports.push(Import {
            specifier,
            form,
            type_only,
            line: self.lines.at(span.start),
            names: Vec::new(),
            uses: Vec::new(),
        });

        self.imports.len() - 1
    }

    /// Records a name the import at the place given brings in, with the binding it makes, or the
    /// name an `export … from` offers it under and where that name is written.
    fn brings(
        &mut self,
        import: usize,
        name: String,
        local: Option<&BindingIdentifier<'a>>,
        exported: Option<(String, Span)>,
    ) {
        let (exported, lines) = exported
            .map(|(name, span)| (name, self.lines.at(span.start)))
            .into_iter()
            .unzip();
        let names = &mut self.imports[import].names;

        if let Some(local) = local {
            self.bound.push((local.symbol_id(), import, names.len()));
        }

        names.push(Name {
            name,
            local: local.map(|local| local.name.to_string()),
            exported,
            lines,
        });
    }

    /// Records that the import at the place given uses every export of its target, from its own line.
    fn uses_every(&mut self, import: usize) {
        let line = self.imports[import].line;

        self.imports[import].uses.push(Used { name: None, line });
    }

    /// The text of a string literal, as JavaScript reads it.
    fn text(literal: &StringLiteral<'_>) -> String {
        literal.value.display().to_string()
    }

    /// The text of an argument that is a string or a template with no substitution, or nothing.
    fn literal(expression: &Expression<'_>) -> Option<String> {
        match expression {
            Expression::StringLiteral(literal) => Some(Self::text(literal)),
            Expression::TemplateLiteral(template) if template.expressions.is_empty() => {
                template.quasis.first().map(|quasi| match quasi.value.cooked {
                    Some(cooked) => cooked.display().to_string(),
                    None => quasi.value.raw.to_string(),
                })
            }
            _ => None,
        }
    }

    /// The name an `import` or `export` statement writes for an export.
    fn written(name: &ModuleExportName<'_>) -> String {
        match name {
            ModuleExportName::IdentifierName(identifier) => identifier.name.to_string(),
            ModuleExportName::IdentifierReference(identifier) => identifier.name.to_string(),
            ModuleExportName::StringLiteral(literal) => Self::text(literal),
        }
    }

    /// The import and the name a symbol is the binding of, where it is one.
    fn binding(&self, symbol: SymbolId) -> Option<(usize, usize)> {
        self.bound
            .iter()
            .find(|(bound, _, _)| *bound == symbol)
            .map(|(_, import, name)| (*import, *name))
    }

    /// Whether a reference is only the naming of a binding in an `export` statement, which passes a
    /// use on and is not one (spec USE-2). A component's default export is the component, so naming a
    /// binding there uses it (spec USE-4).
    fn exporting(&self, reference: NodeId) -> bool {
        match self.semantic.nodes().parent_kind(reference) {
            AstKind::ExportSpecifier(_) => true,
            AstKind::ExportDefaultDeclaration(_) => !self.component,
            _ => false,
        }
    }

    /// The names the script's own `export` statements offer, each once. A name that is an import's
    /// binding is passed on, and recorded on the import (spec USE-1, USE-2a). Only the statements at
    /// the top of the script are a module's exports.
    fn exports(&mut self, program: &Program<'a>) -> Vec<Export> {
        let mut found: Vec<Export> = Vec::new();

        for statement in &program.body {
            match statement {
                Statement::ExportDeclaration(export) => {
                    let mut declared = Vec::new();

                    Self::declared(&export.declaration, &mut declared);

                    for identifier in declared {
                        self.offered(
                            identifier.name.to_string(),
                            identifier.span,
                            Some(identifier.symbol_id()),
                            &mut found,
                        );
                    }
                }
                Statement::ExportNamedDeclaration(export) => {
                    for specifier in &export.specifiers {
                        if let ModuleExportName::IdentifierReference(local) = &specifier.local {
                            let symbol = self.semantic.scoping().get_reference(local.reference_id()).symbol_id();

                            self.offered(
                                Self::written(&specifier.exported),
                                specifier.exported.span(),
                                symbol,
                                &mut found,
                            );
                        }
                    }
                }
                Statement::ExportDefaultDeclaration(export) => {
                    let symbol = match &export.declaration {
                        ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
                            function.id.as_ref().map(BindingIdentifier::symbol_id)
                        }
                        ExportDefaultDeclarationKind::ClassDeclaration(class) => {
                            class.id.as_ref().map(BindingIdentifier::symbol_id)
                        }
                        ExportDefaultDeclarationKind::TSInterfaceDeclaration(interface) => {
                            Some(interface.id.symbol_id())
                        }
                        ExportDefaultDeclarationKind::Identifier(identifier) => self
                            .semantic
                            .scoping()
                            .get_reference(identifier.reference_id())
                            .symbol_id(),
                        _ => None,
                    };

                    self.offered(DEFAULT.to_owned(), export.declaration.span(), symbol, &mut found);
                }
                _ => {}
            }
        }

        found
    }

    /// The bindings a declaration makes, which an `export` before it offers by their names.
    fn declared<'d>(declaration: &'d Declaration<'a>, found: &mut Vec<&'d BindingIdentifier<'a>>) {
        match declaration {
            Declaration::VariableDeclaration(variables) => {
                for declarator in &variables.declarations {
                    Self::patterned(&declarator.id, found);
                }
            }
            Declaration::FunctionDeclaration(function) => found.extend(&function.id),
            Declaration::ClassDeclaration(class) => found.extend(&class.id),
            Declaration::TSTypeAliasDeclaration(alias) => found.push(&alias.id),
            Declaration::TSInterfaceDeclaration(interface) => found.push(&interface.id),
            Declaration::TSEnumDeclaration(enumeration) => found.push(&enumeration.id),
            Declaration::TSNamespaceDeclaration(namespace) => found.push(&namespace.id),
            Declaration::TSImportEqualsDeclaration(import) => found.push(&import.id),
            Declaration::TSExternalModuleDeclaration(_) | Declaration::TSGlobalDeclaration(_) => {}
        }
    }

    /// The bindings a pattern makes: a name, or each name a destructuring holds.
    fn patterned<'d>(pattern: &'d BindingPattern<'a>, found: &mut Vec<&'d BindingIdentifier<'a>>) {
        match pattern {
            BindingPattern::BindingIdentifier(identifier) => found.push(identifier),
            BindingPattern::ObjectPattern(object) => {
                for property in &object.properties {
                    Self::patterned(&property.value, found);
                }

                if let Some(rest) = &object.rest {
                    Self::patterned(&rest.argument, found);
                }
            }
            BindingPattern::ArrayPattern(array) => {
                for element in array
                    .elements
                    .iter()
                    .filter_map(ArrayPatternElement::as_binding_pattern)
                {
                    Self::patterned(element, found);
                }

                if let Some(rest) = &array.rest {
                    Self::patterned(&rest.argument, found);
                }
            }
            BindingPattern::AssignmentPattern(assignment) => {
                Self::patterned(&assignment.left, found);
            }
        }
    }

    /// Records one name an `export` statement offers. The binding of an import is passed on under the
    /// name; anything else is the script's own export, a value unless its binding is a type alone, and
    /// one export when the name is offered more than once, as overloads and merged declarations are.
    fn offered(&mut self, name: String, span: Span, symbol: Option<SymbolId>, found: &mut Vec<Export>) {
        let passed = symbol
            .and_then(|symbol| self.binding(symbol))
            .filter(|_| !(self.component && name == DEFAULT));

        if let Some((import, bound)) = passed {
            let line = self.lines.at(span.start);
            let passing = &mut self.imports[import].names[bound];

            passing.exported.push(name);
            passing.lines.push(line);

            return;
        }

        let scoping = self.semantic.scoping();
        let nodes = self.semantic.nodes();
        let is_type = symbol.is_some_and(|symbol| !scoping.symbol_flags(symbol).is_value());
        let used_in_file = symbol.is_some_and(|symbol| {
            scoping
                .get_resolved_references(symbol)
                .any(|reference| !self.exporting(reference.node_id()))
        });

        // The export's declaration holds the code it is made of, and each other place that names it is a
        // place the file uses it (yak-graph spec FACT-1).
        // A class's decorators, written before it, are part of its declaration.
        let holder = symbol.map_or(span, |symbol| match nodes.kind(scoping.symbol_declaration(symbol)) {
            AstKind::Class(class) => Span::new(
                class
                    .decorators
                    .iter()
                    .map(|decorator| decorator.span.start)
                    .fold(class.span.start, u32::min),
                class.span.end,
            ),
            declaration => declaration.span(),
        });

        self.holders.push((holder, name.clone()));

        for reference in symbol
            .into_iter()
            .flat_map(|symbol| scoping.get_resolved_references(symbol))
        {
            if !self.exporting(reference.node_id()) {
                self.named.push((
                    Named::Own(name.clone()),
                    nodes.kind(reference.node_id()).span().start,
                    strings::argument_of(nodes, reference.node_id()),
                    read_off(nodes, reference.node_id(), 0),
                ));
            }
        }

        // Each member of an exported object literal is a symbol of its own (yak-graph spec FACT-9).
        if let Some(symbol) = symbol
            && let AstKind::VariableDeclarator(declarator) = nodes.kind(scoping.symbol_declaration(symbol))
            && declarator.id.get_binding_identifier().is_some()
            && let Some(Expression::ObjectExpression(object)) =
                declarator.init.as_ref().map(Expression::get_inner_expression)
        {
            self.object_members(object, &name);
        }

        if let Some(export) = found.iter_mut().find(|export| export.name == name) {
            export.is_type &= is_type;
            export.used_in_file |= used_in_file;
        } else {
            let (line, column) = self.lines.place(span.start);

            found.push(Export {
                name,
                is_type,
                line,
                column,
                used_in_file,
            });
        }
    }

    /// Records the members of an object literal an export holds, each named by its path from the export, and
    /// the code of each as its holder; an object a member holds is followed in turn. A member whose key is
    /// computed, or is not a name or a string, is not one (yak-graph spec FACT-9).
    fn object_members(&mut self, object: &ObjectExpression<'a>, path: &str) {
        for property in &object.properties {
            let (key, span, value) = match property {
                ObjectPropertyKind::ObjectProperty(property) => (&property.key, property.span, Some(&property.value)),
                ObjectPropertyKind::MethodProperty(method) if method.kind == ObjectMethodKind::Method => {
                    (&method.key, method.span, None)
                }
                _ => continue,
            };
            let key = match key {
                PropertyKey::StaticIdentifier(identifier) => identifier.name.to_string(),
                PropertyKey::StaticStringLiteral(literal) => Self::text(literal),
                _ => continue,
            };
            let named = format!("{path}.{key}");

            if self.members.iter().all(|earlier| earlier.name != named) {
                self.members.push(Member {
                    name: named.clone(),
                    line: self.lines.at(span.start),
                });
            }

            self.holders.push((span, named.clone()));

            if let Some(Expression::ObjectExpression(inner)) = value.map(Expression::get_inner_expression) {
                self.object_members(inner, &named);
            }
        }
    }

    /// Records what each import's bindings are used for: a named or default binding uses its export
    /// where the script refers to it, in code or in a type; a namespace's binding, and the binding of
    /// `import name = require('…')`, uses the member read off it, and every export where it is referred
    /// to in any other way (spec USE-2, DYN-3).
    fn used(&mut self) {
        let scoping = self.semantic.scoping();
        let nodes = self.semantic.nodes();

        for (symbol, import, name) in self.bound.clone() {
            let imported = self.imports[import].names[name].name.clone();
            let mut uses: Vec<Used> = Vec::new();

            for reference in scoping.get_resolved_references(symbol) {
                let node = reference.node_id();

                if self.exporting(node) {
                    continue;
                }

                let used_name = if imported == EVERY {
                    member(nodes.parent_kind(node), node)
                } else {
                    Some(imported.clone())
                };
                // A namespace's first member is the export it reads.
                let skip = usize::from(imported == EVERY && used_name.is_some());

                self.named.push((
                    Named::Import {
                        import,
                        name: used_name.clone(),
                    },
                    nodes.kind(node).span().start,
                    strings::argument_of(nodes, node),
                    read_off(nodes, node, skip),
                ));

                if uses.iter().all(|earlier| earlier.name != used_name) {
                    uses.push(Used {
                        name: used_name,
                        line: self.lines.at(nodes.kind(node).span().start),
                    });
                }
            }

            self.imports[import].uses.extend(uses);
        }
    }

    /// Records what each literal `import()` and `require()` uses of its target: the exports read off
    /// its result where every use of it is a form DYN-1 lists, each from the line of its first read;
    /// nothing where the result is not used; and every export, from the line of the call, otherwise
    /// (spec DYN-1, DYN-2). A binding of the module or of its promise is recorded as a name of the
    /// import, so a template that names it uses every export (spec USE-4).
    fn followed(&mut self) {
        for (import, node, promise) in std::mem::take(&mut self.loads) {
            let mut reads = Reads::default();

            if promise {
                self.promise_at(node, &mut reads);
            } else {
                self.module_at(node, &mut reads);
            }

            for binding in reads.bindings {
                self.imports[import].names.push(Name {
                    name: EVERY.to_owned(),
                    local: Some(binding),
                    exported: Vec::new(),
                    lines: Vec::new(),
                });
            }

            if reads.every {
                self.uses_every(import);
                self.named.push((
                    Named::Import { import, name: None },
                    self.semantic.nodes().kind(node).span().start,
                    strings::argument_of(self.semantic.nodes(), node),
                    Vec::new(),
                ));
                continue;
            }

            for (name, offset, call) in reads.names {
                let line = self.lines.at(offset);

                self.named.push((
                    Named::Import {
                        import,
                        name: Some(name.clone()),
                    },
                    offset,
                    call,
                    Vec::new(),
                ));

                let uses = &mut self.imports[import].uses;

                if uses
                    .iter()
                    .all(|earlier| earlier.name.as_deref() != Some(name.as_str()))
                {
                    uses.push(Used { name: Some(name), line });
                }
            }
        }
    }

    /// What uses the value of the node given: the place of the node that holds it, past any
    /// parentheses around it, and that node's parent, by its id and its kind.
    fn user(&self, node: NodeId) -> (Span, NodeId, AstKind<'a>) {
        let nodes = self.semantic.nodes();
        let mut at = node;

        loop {
            let parent = nodes.parent_id(at);

            match nodes.kind(parent) {
                AstKind::ParenthesizedExpression(_) => at = parent,
                kind => return (nodes.kind(at).span(), parent, kind),
            }
        }
    }

    /// Follows the result of an `import()`, a promise of the module: awaited or given a `then`, held
    /// by a binding, or thrown away (spec DYN-1, DYN-2).
    fn promise_at(&self, node: NodeId, reads: &mut Reads) {
        if self.promised(node, reads) {
            return;
        }

        match self.user(node) {
            (_, declarator, AstKind::VariableDeclarator(variable)) => {
                self.bound(variable, declarator, true, reads);
            }
            (_, _, kind) if discarded(kind) => {}
            _ => reads.every = true,
        }
    }

    /// Follows a promise of the module where the node given is awaited or given a `then`, and says
    /// whether it is. A member read straight off the promise is neither (spec DYN-1).
    fn promised(&self, node: NodeId, reads: &mut Reads) -> bool {
        match self.user(node) {
            (_, awaited, AstKind::AwaitExpression(_)) => self.module_at(awaited, reads),
            (span, member, AstKind::StaticMemberExpression(then))
                if then.object.span() == span && then.property.name == "then" =>
            {
                match self.user(member) {
                    (callee, _, AstKind::CallExpression(call)) if call.callee.span() == callee => {
                        self.callback(call.arguments.first(), reads);
                    }
                    _ => reads.every = true,
                }
            }
            _ => return false,
        }

        true
    }

    /// Follows the module itself, the result of a `require()` or of an awaited `import()`: a member
    /// read by a name or a literal key, a binding, or thrown away (spec DYN-1, DYN-2).
    fn module_at(&self, node: NodeId, reads: &mut Reads) {
        match self.user(node) {
            (span, _, AstKind::StaticMemberExpression(member)) if member.object.span() == span => {
                reads.names.push((
                    member.property.name.to_string(),
                    member.property.span.start,
                    strings::argument_of(self.semantic.nodes(), node),
                ));
            }
            (span, _, AstKind::ComputedMemberExpression(member)) if member.object.span() == span => {
                match Self::literal(&member.expression) {
                    Some(name) => reads.names.push((
                        name,
                        member.expression.span().start,
                        strings::argument_of(self.semantic.nodes(), node),
                    )),
                    None => reads.every = true,
                }
            }
            (_, declarator, AstKind::VariableDeclarator(variable)) => {
                self.bound(variable, declarator, false, reads);
            }
            (_, _, kind) if discarded(kind) => {}
            _ => reads.every = true,
        }
    }

    /// Follows a declaration's binding of the result: a name that holds the module or its promise, and
    /// is not exported; or, for the module, a destructuring (spec DYN-1, DYN-2).
    fn bound(&self, variable: &VariableDeclarator<'a>, declarator: NodeId, promise: bool, reads: &mut Reads) {
        match &variable.id {
            BindingPattern::BindingIdentifier(identifier) => {
                let nodes = self.semantic.nodes();
                let exported = matches!(
                    nodes.parent_kind(nodes.parent_id(declarator)),
                    AstKind::ExportDeclaration(_)
                );

                if exported {
                    reads.every = true;
                    return;
                }

                reads.bindings.push(identifier.name.to_string());
                self.held(identifier, promise, reads);
            }
            BindingPattern::ObjectPattern(object) if !promise => Self::destructured(object, reads),
            _ => reads.every = true,
        }
    }

    /// Follows every reference of a binding: of the module, each must read a member by a name or a
    /// literal key; of its promise, each must await it or give it a `then`. Any other reference passes
    /// it on, and uses every export (spec DYN-1, DYN-2).
    fn held(&self, identifier: &BindingIdentifier<'a>, promise: bool, reads: &mut Reads) {
        let nodes = self.semantic.nodes();

        for reference in self.semantic.scoping().get_resolved_references(identifier.symbol_id()) {
            let node = reference.node_id();
            let followed = if promise {
                self.promised(node, reads)
            } else {
                match member(nodes.parent_kind(node), node) {
                    Some(name) => {
                        reads
                            .names
                            .push((name, nodes.kind(node).span().start, strings::argument_of(nodes, node)));
                        true
                    }
                    None => false,
                }
            };

            if !followed {
                reads.every = true;
            }
        }
    }

    /// Follows the callback a `then` on a promise of the module is given, when it is a function
    /// written in place: its first parameter holds the module, as a name or as a destructuring (spec
    /// DYN-1).
    fn callback(&self, argument: Option<&Argument<'a>>, reads: &mut Reads) {
        let parameters = match argument.and_then(Argument::as_expression) {
            Some(Expression::ArrowFunctionExpression(arrow)) => &arrow.params,
            Some(Expression::FunctionExpression(function)) => &function.params,
            _ => {
                reads.every = true;
                return;
            }
        };

        match parameters.items.first().map(|parameter| &parameter.pattern) {
            Some(BindingPattern::BindingIdentifier(identifier)) => {
                self.held(identifier, false, reads);
            }
            Some(BindingPattern::ObjectPattern(object)) => Self::destructured(object, reads),
            Some(_) => reads.every = true,
            None if parameters.rest.is_some() => reads.every = true,
            None => {}
        }
    }

    /// Records the names a destructuring of the module reads: each key at its top, whatever its value's
    /// pattern or default. A rest element, or a key that is not a name or a literal, uses every export
    /// (spec DYN-1, DYN-2).
    fn destructured(object: &ObjectPattern<'_>, reads: &mut Reads) {
        if object.rest.is_some() {
            reads.every = true;
            return;
        }

        for property in &object.properties {
            match property.key.static_name() {
                Some(name) => reads
                    .names
                    .push((name.display().to_string(), property.key.span().start, None)),
                None => reads.every = true,
            }
        }
    }
}

/// Whether a node of this kind throws away the value it holds: a statement of its own, or `void`
/// (spec DYN-2).
fn discarded(kind: AstKind<'_>) -> bool {
    match kind {
        AstKind::ExpressionStatement(_) => true,
        AstKind::UnaryExpression(unary) => unary.operator == UnaryOperator::Void,
        _ => false,
    }
}

/// The member a reference to a namespace reads off it, where its parent reads one by a name the
/// script writes: `ns.name`, `ns["name"]`, `ns.Name` in a type, or `<ns.Name />` (spec USE-2).
fn member(parent: AstKind<'_>, reference: NodeId) -> Option<String> {
    match parent {
        AstKind::StaticMemberExpression(member) => {
            is_reference(&member.object, reference).then(|| member.property.name.to_string())
        }
        AstKind::ComputedMemberExpression(member) => is_reference(&member.object, reference)
            .then(|| Finder::literal(&member.expression))
            .flatten(),
        AstKind::TSQualifiedName(qualified) => match &qualified.left {
            TSTypeName::IdentifierReference(identifier) if identifier.node_id.get() == reference => {
                Some(qualified.right.name.to_string())
            }
            _ => None,
        },
        AstKind::JSXMemberExpression(member) => match &member.object {
            JSXMemberExpressionObject::IdentifierReference(identifier) if identifier.node_id.get() == reference => {
                Some(member.property.name.to_string())
            }
            _ => None,
        },
        _ => None,
    }
}

/// The members read off a use by name, one after another, as `billing` and `run` in `Uri.billing.run`, all
/// but the first `skip`: a member read with a computed key, or anything else done with the value, ends
/// them (yak-graph spec FACT-9).
fn read_off(nodes: &AstNodes<'_>, node: NodeId, skip: usize) -> Vec<String> {
    let mut at = nodes.kind(node).span();
    let mut names = Vec::new();

    for ancestor in nodes.ancestors(node) {
        match ancestor.kind() {
            AstKind::ParenthesizedExpression(_) | AstKind::TSNonNullExpression(_) => at = ancestor.kind().span(),
            AstKind::StaticMemberExpression(member) if member.object.span() == at => {
                names.push(member.property.name.to_string());
                at = member.span;
            }
            _ => break,
        }
    }

    names.split_off(skip.min(names.len()))
}

/// Whether an expression is the reference with the node given.
fn is_reference(expression: &Expression<'_>, reference: NodeId) -> bool {
    matches!(expression, Expression::Identifier(identifier) if identifier.node_id.get() == reference)
}

impl<'a> Visit<'a> for Finder<'_, 'a> {
    fn visit_import_declaration(&mut self, declaration: &ImportDeclaration<'a>) {
        // `import { type A, type B }` brings in types alone, as `import type` does.
        let types_alone = declaration.specifiers.as_ref().is_some_and(|specifiers| {
            !specifiers.is_empty()
                && specifiers.iter().all(|specifier| {
                    matches!(
                        specifier,
                        ImportDeclarationSpecifier::ImportSpecifier(named)
                            if named.import_kind.is_type()
                    )
                })
        });
        let import = self.found(
            Self::text(&declaration.source),
            Form::Import,
            declaration.import_kind.is_type() || types_alone,
            declaration.span,
        );

        // An import that brings in no name loads its target for what running it does, which uses all of it.
        if declaration.specifiers.is_none() {
            self.named.push((
                Named::Import { import, name: None },
                declaration.span.start,
                None,
                Vec::new(),
            ));
        }

        for specifier in declaration.specifiers.iter().flatten() {
            let name = match specifier {
                ImportDeclarationSpecifier::ImportSpecifier(specifier) => Self::written(&specifier.imported),
                ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => DEFAULT.to_owned(),
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => EVERY.to_owned(),
            };

            self.brings(import, name, Some(specifier.local()), None);
        }

        walk::walk_import_declaration(self, declaration);
    }

    fn visit_export_from_declaration(&mut self, declaration: &ExportFromDeclaration<'a>) {
        // `export { type A, type B } from` passes types alone on, as `export type` does.
        let types_alone = !declaration.specifiers.is_empty()
            && declaration
                .specifiers
                .iter()
                .all(|specifier| specifier.export_kind.is_type());
        let import = self.found(
            Self::text(&declaration.source),
            Form::Export,
            declaration.export_kind.is_type() || types_alone,
            declaration.span,
        );

        for specifier in &declaration.specifiers {
            self.brings(
                import,
                Self::written(&specifier.local),
                None,
                Some((Self::written(&specifier.exported), specifier.exported.span())),
            );
        }

        walk::walk_export_from_declaration(self, declaration);
    }

    fn visit_export_all_declaration(&mut self, declaration: &ExportAllDeclaration<'a>) {
        let import = self.found(
            Self::text(&declaration.source),
            Form::ExportAll,
            declaration.export_kind.is_type(),
            declaration.span,
        );

        self.brings(
            import,
            EVERY.to_owned(),
            None,
            declaration
                .exported
                .as_ref()
                .map(|exported| (Self::written(exported), exported.span())),
        );

        walk::walk_export_all_declaration(self, declaration);
    }

    fn visit_ts_import_equals_declaration(&mut self, declaration: &TSImportEqualsDeclaration<'a>) {
        if let TSModuleReference::ExternalModuleReference(reference) = &declaration.module_reference {
            let import = self.found(
                Self::text(&reference.expression),
                Form::ImportEquals,
                declaration.import_kind.is_type(),
                declaration.span,
            );

            self.brings(import, EVERY.to_owned(), Some(&declaration.id), None);
        }

        walk::walk_ts_import_equals_declaration(self, declaration);
    }

    fn visit_import_expression(&mut self, expression: &ImportExpression<'a>) {
        match Self::literal(&expression.source) {
            Some(specifier) => {
                let import = self.found(specifier, Form::Dynamic, false, expression.span);

                self.loads.push((import, expression.node_id.get(), true));
            }
            None => self.computed += 1,
        }

        walk::walk_import_expression(self, expression);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::Identifier(callee) = &call.callee
            && callee.name == "require"
        {
            match call
                .arguments
                .first()
                .and_then(Argument::as_expression)
                .and_then(Self::literal)
            {
                Some(specifier) => {
                    let import = self.found(specifier, Form::Require, false, call.span);

                    self.loads.push((import, call.node_id.get(), false));
                }
                None => self.computed += 1,
            }
        }

        walk::walk_call_expression(self, call);
    }

    fn visit_ts_import_type(&mut self, import: &TSImportType<'a>) {
        let found = self.found(Self::text(&import.source), Form::TypeImport, true, import.span);
        // `import('./x').A.B` reads `A` off the file; with nothing read off it, it is the whole file.
        let mut qualifier = import.qualifier.as_ref();

        while let Some(TSImportTypeQualifier::QualifiedName(qualified)) = qualifier {
            qualifier = Some(&qualified.left);
        }

        // The place names what it reads off the file, or all of the file (yak-graph spec FACT-1).
        let read = if let Some(TSImportTypeQualifier::Identifier(identifier)) = qualifier {
            Some(identifier.name.to_string())
        } else {
            None
        };

        self.named.push((
            Named::Import {
                import: found,
                name: read,
            },
            import.span.start,
            None,
            Vec::new(),
        ));

        match qualifier {
            Some(TSImportTypeQualifier::Identifier(identifier)) => {
                let line = self.imports[found].line;

                self.brings(found, identifier.name.to_string(), None, None);
                self.imports[found].uses.push(Used {
                    name: Some(identifier.name.to_string()),
                    line,
                });
            }
            _ => self.uses_every(found),
        }

        walk::walk_ts_import_type(self, import);
    }
}
