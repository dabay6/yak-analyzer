//! How a rule's name matches a declaration, and a use the reader resolved or could not (yak-graph spec
//! RULE-1, CS-3, TEST-3).

use super::{declares, names};
use crate::facts::SymbolKind;
use crate::linking::sample::{declared, name, resolved, top_type, unresolved};

#[test]
fn a_name_without_a_namespace_matches_the_simple_name_and_one_with_a_namespace_the_full_name() {
    let handler = top_type("Acme.Items", "ItemHandler", 4);
    let handle = declared(SymbolKind::Member, "Acme.Items.ItemHandler", "Handle", 9);

    assert!(declares(&name("ItemHandler"), &handler));
    assert!(declares(&name("Acme.Items.ItemHandler"), &handler));
    assert!(!declares(&name("Other.ItemHandler"), &handler));
    assert!(!declares(&name("Handler"), &handler));
    assert!(declares(&name("Handle"), &handle));
    assert!(declares(&name("Acme.Items.ItemHandler.Handle"), &handle));
    assert!(!declares(&name("ItemHandler.Handle"), &handle));
}

#[test]
fn an_arity_matches_only_that_many_type_parameters_and_no_arity_matches_every_one() {
    let mut handler = top_type("Acme.Mediator", "IHandler", 3);
    let mut used = unresolved("IHandler", &["Acme.Mediator"]);

    handler.arity = 2;
    used.arity = 2;

    assert!(declares(&name("IHandler"), &handler));
    assert!(declares(&name("IHandler`2"), &handler));
    assert!(!declares(&name("IHandler`1"), &handler));
    assert!(names(&name("IHandler"), &used));
    assert!(names(&name("Acme.Mediator.IHandler`2"), &used));
    assert!(!names(&name("IHandler`3"), &used));
}

#[test]
fn a_resolved_use_matches_by_its_full_name() {
    let used = resolved("CommandType.StoredProcedure", "System.Data.CommandType.StoredProcedure");

    assert!(names(&name("StoredProcedure"), &used));
    assert!(names(&name("System.Data.CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType"), &used));
}

#[test]
fn an_unresolved_use_matches_as_written_or_under_a_namespace_its_file_brings_in() {
    let used = unresolved("CommandType.StoredProcedure", &["System", "System.Data"]);
    let mapped = unresolved("MapGet", &["Microsoft.AspNetCore.Builder"]);

    assert!(names(&name("StoredProcedure"), &used));
    assert!(names(&name("CommandType.StoredProcedure"), &used));
    assert!(names(&name("System.Data.CommandType.StoredProcedure"), &used));
    assert!(!names(&name("Other.CommandType.StoredProcedure"), &used));
    assert!(names(&name("MapGet"), &mapped));
    assert!(names(&name("Microsoft.AspNetCore.Builder.MapGet"), &mapped));
    assert!(!names(&name("MapPost"), &mapped));
}
