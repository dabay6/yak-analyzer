//! Facts, rules and places written in the tests in few words.

use serde_json::Value as Json;

use super::{Place, Project};
use crate::facts::{Argument, Declaration, Facts, File, Piece, Site, StringUse, SymbolKind, Target, Value};
use crate::hand_off::rules::{self, Name, Position, Rule};

/// The rule written, as the pack `generic` states it.
pub fn rule(written: &Json) -> Rule {
    rules::read("generic", written.as_object().expect("a rule is an object")).expect("the rule can be used")
}

/// A name as a rule writes it.
pub fn name(text: &str) -> Name {
    Name::parse(text).expect("a name as a rule writes it")
}

/// A use of a symbol the reader could not resolve, with the namespaces its file brings in.
pub fn unresolved(name: &str, namespaces: &[&str]) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: namespaces.iter().map(|namespace| (*namespace).to_owned()).collect(),
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

/// A use of a symbol the reader resolved to its full name.
pub fn resolved(name: &str, full: &str) -> Target {
    Target {
        full: Some(full.to_owned()),
        ..unresolved(name, &[])
    }
}

/// A type declared at the top of a namespace.
pub fn top_type(namespace: &str, name: &str, line: u32) -> Declaration {
    Declaration {
        kind: SymbolKind::Type,
        name: name.to_owned(),
        namespace: Some(namespace.to_owned()),
        within: None,
        arity: 0,
        line,
    }
}

/// A symbol declared within another, named by its full name.
pub fn declared(kind: SymbolKind, within: &str, name: &str, line: u32) -> Declaration {
    Declaration {
        kind,
        name: name.to_owned(),
        namespace: None,
        within: Some(within.to_owned()),
        arity: 0,
        line,
    }
}

/// A script's export.
pub fn export(name: &str, line: u32) -> Declaration {
    Declaration {
        kind: SymbolKind::Export,
        name: name.to_owned(),
        namespace: None,
        within: None,
        arity: 0,
        line,
    }
}

/// A procedure a script creates or alters, on its first line.
pub fn procedure(schema: &str, name: &str) -> Declaration {
    Declaration {
        kind: SymbolKind::Procedure,
        name: name.to_owned(),
        namespace: Some(schema.to_owned()),
        within: None,
        arity: 0,
        line: 1,
    }
}

/// A constant string.
pub fn constant(text: &str) -> Value {
    Value::Constant(text.to_owned())
}

/// A template: each part constant text, or a hole where it is none.
pub fn template(pieces: &[Option<&str>]) -> Value {
    Value::Template(
        pieces
            .iter()
            .map(|piece| piece.map_or(Piece::Hole, |text| Piece::Literal(text.to_owned())))
            .collect(),
    )
}

/// A call's argument at a position, made on no other call's result.
pub fn argument(call: Target, position: u32) -> Site {
    Site::Argument(Argument {
        call,
        position: Position::Index(position),
        receiver: None,
    })
}

/// A string used in the symbol of the full name given.
pub fn string(within: &str, value: Value, site: Site, line: u32) -> StringUse {
    StringUse {
        within: Some(within.to_owned()),
        value,
        site,
        line,
        passed: None,
        helper: None,
        decorator: false,
    }
}

/// A file with nothing in it yet.
pub fn file(path: &str) -> File {
    File {
        path: path.to_owned(),
        ..File::default()
    }
}

/// A project whose files were all read.
pub fn project<'a>(id: &'a str, rules: &'a [Rule], facts: &'a Facts) -> Project<'a> {
    Project {
        id,
        rules,
        facts,
        unread: &[],
    }
}

/// A place in a project.
pub fn place(project: &str, file: &str, symbol: Option<&str>, line: u32) -> Place {
    Place {
        project: project.to_owned(),
        file: file.to_owned(),
        symbol: symbol.map(str::to_owned),
        line,
    }
}
