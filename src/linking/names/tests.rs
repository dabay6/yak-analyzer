//! How a rule's name matches a declaration, and a use the reader resolved or could not (yak-graph spec
//! RULE-1, RULE-10, CS-3, TEST-3, TEST-7).

use super::{declares, names};
use crate::facts::SymbolKind;
use crate::linking::sample::{declared, name, resolved, top_type, unresolved};

#[test]
fn a_name_without_a_namespace_matches_the_simple_name_and_one_with_a_namespace_the_end_of_the_full_name() {
    let handler = top_type("Acme.Items", "ItemHandler", 4);
    let handle = declared(SymbolKind::Member, "Acme.Items.ItemHandler", "Handle", 9);

    assert!(declares(&name("ItemHandler"), &handler));
    assert!(declares(&name("Acme.Items.ItemHandler"), &handler));
    assert!(!declares(&name("Other.ItemHandler"), &handler));
    assert!(!declares(&name("Handler"), &handler));
    assert!(declares(&name("Handle"), &handle));
    assert!(declares(&name("Acme.Items.ItemHandler.Handle"), &handle));
    assert!(declares(&name("ItemHandler.Handle"), &handle));
    assert!(declares(&name("Items.ItemHandler"), &handler));
    assert!(!declares(&name("Other.ItemHandler.Handle"), &handle));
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
fn a_resolved_use_matches_by_its_full_name_or_the_end_of_it_after_a_dot() {
    let used = resolved("CommandType.StoredProcedure", "System.Data.CommandType.StoredProcedure");

    assert!(names(&name("StoredProcedure"), &used));
    assert!(names(&name("System.Data.CommandType.StoredProcedure"), &used));
    assert!(names(&name("CommandType.StoredProcedure"), &used));
    assert!(names(&name("Data.CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType"), &used));
    assert!(!names(&name("Other.CommandType.StoredProcedure"), &used));
}

#[test]
fn a_qualified_name_never_matches_a_full_name_that_only_shares_its_text_without_a_dot() {
    let run = declared(SymbolKind::Member, "Acme", "DataRun", 3);
    let exact = declared(SymbolKind::Member, "Acme.Data", "Run", 5);

    assert!(names(&name("Acme.Data.Run"), &resolved("Data.Run", "Acme.Data.Run")));
    assert!(!names(&name("Acme.Data.Run"), &resolved("DataRun", "Acme.DataRun")));
    assert!(!names(&name("Data.Run"), &resolved("DataRun", "Acme.DataRun")));
    assert!(!names(&name("Data.Run"), &resolved("MyData.Run", "Acme.MyData.Run")));
    assert!(declares(&name("Acme.Data.Run"), &exact));
    assert!(!declares(&name("Acme.Data.Run"), &run));
    assert!(!declares(&name("Data.Run"), &run));
}

#[test]
fn a_dispatch_handler_type_named_with_a_qualifier_matches_the_type_it_resolves_to() {
    let mut handler = resolved("IRequestHandler", "Acme.Mediator.IRequestHandler");

    handler.arity = 2;

    assert!(names(&name("Mediator.IRequestHandler"), &handler));
    assert!(names(&name("Mediator.IRequestHandler`2"), &handler));
    assert!(!names(&name("Other.IRequestHandler"), &handler));
    assert!(!names(&name("AcmeMediator.IRequestHandler"), &handler));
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
