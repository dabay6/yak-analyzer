//! The facts a reader reports about one project's files: what each file declares, what it references,
//! the string constants it uses and where, and how its types relate; and the packages the project
//! publishes and depends on (yak-graph spec FACT-1 to FACT-6).
//!
//! A reader reports what is in the code and nothing about what a link means (yak-graph spec READ-1):
//! the rules that make link ends of these facts are the graph's, in `linking`. A symbol is named by its
//! full name, its namespace or the full name of the symbol it is declared in, then its simple name,
//! joined by `.`; a method's overloads are one symbol (yak-graph spec IMP-2).

use crate::hand_off::rules::Position;

/// What the readers reported about one project.
#[derive(Debug, Default, PartialEq)]
pub struct Facts {
    /// The files read.
    pub files: Vec<File>,
    /// The packages the project publishes (yak-graph spec FACT-6).
    pub published: Vec<Published>,
    /// The packages the project depends on (yak-graph spec FACT-6).
    pub dependencies: Vec<Dependency>,
    /// The files given that did not parse or could not be read, which are not among the files read
    /// (yak-graph spec FACT-5).
    pub unparsed: Vec<Unparsed>,
    /// What a reader did not follow in the files it was given, each file's said once (yak-graph spec CS-2).
    pub notes: Vec<Note>,
}

/// What a reader did not follow in a file it was given, as a project file's condition or import, said once
/// for the file (yak-graph spec CS-2).
#[derive(Debug, PartialEq)]
pub struct Note {
    /// The file's path from the project's root, with `/` between folders.
    pub path: String,
    /// What was not followed, as the reader says it.
    pub text: String,
}

/// A file a reader was given and could not read: it does not parse, or cannot be read (yak-graph spec
/// FACT-5).
#[derive(Debug, PartialEq)]
pub struct Unparsed {
    /// The file's path from the project's root, with `/` between folders.
    pub path: String,
    /// Why, as the reader says it.
    pub reason: String,
}

/// What one file holds.
#[derive(Debug, Default, PartialEq)]
pub struct File {
    /// The file's path from the project's root, with `/` between folders, as git lists it.
    pub path: String,
    /// Each symbol the file declares.
    pub declarations: Vec<Declaration>,
    /// Each use of a symbol.
    pub references: Vec<Reference>,
    /// Each string constant the code uses, with where it is used.
    pub strings: Vec<StringUse>,
    /// What the file's types implement or extend, and what its members implement or override.
    pub relations: Vec<Relation>,
}

/// A symbol a file declares. A Python module is named by its dotted name, and a symbol at its top level
/// has that name as its namespace (yak-graph Python spec PYF-1a).
#[derive(Debug, PartialEq)]
pub struct Declaration {
    /// What kind of symbol it is.
    pub kind: SymbolKind,
    /// Its simple name.
    pub name: String,
    /// For a symbol declared in no other, its namespace or, in SQL, its schema.
    pub namespace: Option<String>,
    /// The full name of the symbol it is declared in.
    pub within: Option<String>,
    /// How many type parameters it takes.
    pub arity: u32,
    /// The line it is declared on, from 1.
    pub line: u32,
}

impl Declaration {
    /// Its full name: the symbol it is declared in, or else its namespace, then its simple name, joined
    /// by `.`.
    pub fn full_name(&self) -> String {
        match self.within.as_deref().or(self.namespace.as_deref()) {
            Some(outer) => format!("{outer}.{}", self.name),
            None => self.name.clone(),
        }
    }
}

/// A kind of symbol, at each language's level of detail (yak-graph spec FACT-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolKind {
    /// A type: a class, struct, interface, record or enum.
    Type,
    /// A type's method, property, field or constant.
    Member,
    /// A SQL procedure.
    Procedure,
    /// Another SQL schema object: a function, view, table, type or synonym.
    Object,
    /// A script's export.
    Export,
    /// A Python module, which is its file (yak-graph Python spec PYF-1a).
    Module,
    /// A Python function at a module's top level (yak-graph Python spec PYF-1a).
    Function,
}

/// A use of a symbol.
#[derive(Debug, PartialEq)]
pub struct Reference {
    /// The full name of the symbol the use is in, or nothing for a use outside every symbol.
    pub within: Option<String>,
    /// The symbol it names.
    pub to: Target,
    /// When the use is an argument of a call, as `new GetItem(id)` passed to `Send`, that call.
    pub call: Option<Argument>,
    /// The line it is on.
    pub line: u32,
    /// When the reader could not pin the symbol down to one, the full name of each symbol of the project
    /// it may be, sorted: such a use is always ambiguous, even with one left (yak-graph Python spec PYF-7).
    pub candidates: Vec<String>,
}

/// A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    /// The name as the code writes it, with the names before it that the code writes, as
    /// `CommandType.StoredProcedure`.
    pub name: String,
    /// Its full name, when the reader resolved it.
    pub full: Option<String>,
    /// When it is not resolved, the namespaces its file brings in, any of which may hold it (yak-graph
    /// spec CS-3).
    pub namespaces: Vec<String>,
    /// How many type arguments the use gives it.
    pub arity: u32,
    /// The package that holds it, when it is nothing in the project and the project's files say which
    /// package it is in.
    pub package: Option<String>,
    /// With a package, the entry point of it the use's import names, as a `package.json`'s `exports`
    /// writes it: `.` for the package itself, `./utils` for its subpath `utils` (yak-graph spec LINK-4).
    pub subpath: Option<String>,
    /// For a use outside the project reached through a Python import, the module the import names, by its
    /// dotted name, as `shared.models`; the name is then the use's full dotted name as imported, as
    /// `shared.models.Foo.save`, the module and the path within it. Such a use is never unresolved
    /// (yak-graph Python spec PYF-3, PKG-4).
    pub module: Option<String>,
}

/// The call a string or a reference is an argument of.
#[derive(Clone, Debug, PartialEq)]
pub struct Argument {
    /// The method or function called.
    pub call: Target,
    /// Which of its arguments.
    pub position: Position,
    /// The call whose result it is made on, in the same method, directly or through a local variable
    /// assigned once from it.
    pub receiver: Option<Box<Receiver>>,
}

/// A call whose result another call is made on: a step of a chain such as
/// `app.MapGroup("/v1").MapGroup("/items")`.
#[derive(Clone, Debug, PartialEq)]
pub struct Receiver {
    /// The method or function called.
    pub call: Target,
    /// Its string arguments.
    pub strings: Vec<Given>,
    /// The call whose result this one is made on, in turn.
    pub outer: Option<Box<Receiver>>,
    /// When the call's result is bound to a name that is bound once, the full name of the symbol that name
    /// is, as a Python module's `bp` (yak-graph Python spec PYF-5).
    pub bound: Option<String>,
}

/// A string argument of a receiver's call.
#[derive(Clone, Debug, PartialEq)]
pub struct Given {
    /// Which argument.
    pub position: Position,
    /// Its value.
    pub value: Value,
}

/// A string constant the code uses, and where (yak-graph spec FACT-1).
#[derive(Debug, PartialEq)]
pub struct StringUse {
    /// The full name of the symbol it is in, or nothing outside every symbol.
    pub within: Option<String>,
    /// Its value.
    pub value: Value,
    /// How it is used.
    pub site: Site,
    /// The line it is on.
    pub line: u32,
    /// When it is an argument of a helper call, the call the helper call is passed to (yak-graph spec
    /// FACT-13).
    pub passed: Option<Argument>,
    /// When it is a helper call's result, a value known only at run time, that helper call (yak-graph spec
    /// FACT-13).
    pub helper: Option<Helper>,
    /// Whether the call it is an argument of is a decorator, as Python's `@bp.route("/x")` (yak-graph
    /// Python spec PYF-9).
    pub decorator: bool,
}

/// A helper call whose result is a call's argument (yak-graph spec FACT-13).
#[derive(Clone, Debug, PartialEq)]
pub struct Helper {
    /// The method or function called.
    pub call: Target,
    /// The call whose result it is made on, as an argument's.
    pub receiver: Option<Box<Receiver>>,
    /// The positions of its arguments that may be strings, each a string use of its own.
    pub strings: Vec<Position>,
}

/// A string's value (yak-graph spec FACT-4).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A constant, with its value worked out where it is built from other constants.
    Constant(String),
    /// Constant text and run-time parts, as an interpolated string or a template literal.
    Template(Vec<Piece>),
    /// Not a constant and not a template: a value from run time.
    Unknown,
}

/// A part of a template.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// Constant text.
    Literal(String),
    /// A part known only at run time.
    Hole,
}

/// How a string is used (yak-graph spec FACT-1).
#[derive(Clone, Debug, PartialEq)]
pub enum Site {
    /// As an argument of a call, by position or by name.
    Argument(Argument),
    /// As an attribute's argument, by position or by name, as `[HttpGet("items")]`.
    Attribute {
        /// The attribute.
        name: Target,
        /// Which of its arguments.
        position: Position,
        /// The line of the declaration the attribute is on, where the reader gives it, which tells a
        /// method's overloads apart (yak-graph spec FACT-11).
        on: Option<u32>,
    },
    /// As the value assigned to a member of this name, as `CommandText`, in an assignment or an object
    /// initializer.
    Assigned(String),
    /// As the value of a declared constant, a local assigned once, a property or an object's member, of
    /// this name; an object's member is named by its path from the object, as `items.byId`.
    Declared(String),
}

/// A type's relation to a type it implements or extends, or a member's to the member it implements or
/// overrides.
#[derive(Debug, PartialEq)]
pub struct Relation {
    /// The full name of the type or member, declared in this file.
    pub from: String,
    /// The type or member it implements, extends or overrides.
    pub to: Target,
    /// The type arguments it gives that type, in order (yak-graph spec CS-4).
    pub arguments: Vec<Target>,
}

/// A package the project publishes.
#[derive(Debug, PartialEq)]
pub struct Published {
    /// Its ecosystem.
    pub ecosystem: Ecosystem,
    /// Its name.
    pub name: String,
    /// The version the project's source states, where it states one.
    pub version: Option<String>,
    /// The file that publishes it, as `package.json` or a `.csproj`, by its path from the root.
    pub file: String,
    /// The line that names it.
    pub line: u32,
    /// The source files each of its entry points leads to, where the reader can tell (yak-graph spec
    /// LINK-4).
    pub entries: Vec<Entry>,
    /// For a Python package, its top-level modules, each by its path from the root: a folder holding a
    /// package, or a module's `.py` file, sorted (yak-graph Python spec PKG-1).
    pub modules: Vec<String>,
}

/// An entry point of a published package, the source files it leads to, and the export that declares
/// each name it offers (yak-graph spec LINK-4).
#[derive(Debug, PartialEq)]
pub struct Entry {
    /// The entry point, as a `package.json`'s `exports` writes it: `.` for the package itself.
    pub subpath: String,
    /// The source files it leads to, by their paths from the root, sorted.
    pub files: Vec<String>,
    /// Each name an import of it may use, with the export that declares it, by its full name: in one of
    /// its files, or in the file an `export … from` or `export *` of theirs passes it on from, renames
    /// followed; a namespace passed on, with that file's `*` and each of its exports; sorted.
    pub exports: Vec<(String, String)>,
    /// Whether one of its files passes on a name from another file: an import of a name its exports do
    /// not list then lands on no file of it.
    pub passes: bool,
}

/// A package the project depends on.
#[derive(Debug, PartialEq)]
pub struct Dependency {
    /// Its ecosystem.
    pub ecosystem: Ecosystem,
    /// Its name.
    pub name: String,
    /// The range of versions the project asks for, where it gives one.
    pub range: Option<String>,
    /// The file that names it, by its path from the root.
    pub file: String,
    /// The line that names it.
    pub line: u32,
}

/// An ecosystem packages are published in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ecosystem {
    /// npm's, named in `package.json`.
    Npm,
    /// `NuGet`'s, named in a `.csproj`.
    NuGet,
    /// Python's, named in a `pyproject.toml` or a requirements file (yak-graph Python spec PKG-3).
    Python,
}
