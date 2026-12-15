//! The procedure-call ends each form of a procedure rule makes, and the procedures a script declares
//! (yak-graph spec RULE-5, SQL-2, TEST-3).

use serde_json::{Value as Json, json};

use super::{ObjectName, declared as procedures, ends};
use crate::facts::{Declaration, Facts, File, Reference, Site, SymbolKind, Value};
use crate::hand_off::rules::Kind;
use crate::linking::sample::{
    argument, constant, declared, file, place, procedure, project, rule, string, template, top_type, unresolved,
};
use crate::linking::{End, EndKind, Index};

/// The procedure-call ends the rule written makes of the repository below.
fn read(written: &Json) -> Vec<End> {
    let Kind::Procedure(rule) = rule(written).kind else {
        panic!("the rule is a procedure rule");
    };
    let facts = repository();
    let project = project("acme/data", &[], &facts);

    ends(&Index::new(&project), &rule)
}

/// A repository whose methods name procedures in each way a rule may read.
fn repository() -> Facts {
    let method = |name: &str| format!("Acme.Data.ItemRepository.{name}");
    let marker = |name: &str, line: u32| Reference {
        within: Some(method(name)),
        to: unresolved("CommandType.StoredProcedure", &["System", "System.Data"]),
        call: None,
        line,
        candidates: Vec::new(),
    };
    let run = |value: Value, line: u32| {
        string(
            &method("Run"),
            value,
            argument(unresolved("ExecuteProcedure", &[]), 0),
            line,
        )
    };

    Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Data", "ItemRepository", 5),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Get", 8),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Find", 15),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Save", 22),
                declared(SymbolKind::Member, "Acme.Data.ItemRepository", "Run", 30),
            ],
            references: vec![marker("Get", 10), marker("Save", 24)],
            strings: vec![
                string(
                    &method("Get"),
                    constant("[bp].[get_item]"),
                    Site::Assigned("CommandText".to_owned()),
                    9,
                ),
                string(
                    &method("Get"),
                    constant("@id"),
                    argument(unresolved("AddParameter", &[]), 0),
                    11,
                ),
                string(
                    &method("Find"),
                    constant("bp.find_item"),
                    Site::Assigned("CommandText".to_owned()),
                    16,
                ),
                string(
                    &method("Save"),
                    constant("bp.save_item"),
                    argument(unresolved("QueryAsync", &[]), 0),
                    23,
                ),
                string(
                    &method("Save"),
                    constant("Saved an item"),
                    argument(unresolved("Log", &[]), 0),
                    25,
                ),
                run(constant("bp.run_job"), 31),
                run(Value::Unknown, 32),
                run(template(&[Some("bp."), None]), 33),
                run(constant("SELECT * FROM items"), 34),
            ],
            ..file("Data/ItemRepository.cs")
        }],
        ..Facts::default()
    }
}

/// A procedure-call end of the repository, with the procedure's schema and name, or none.
fn call(method: &str, line: u32, name: Option<(&str, &str)>) -> End {
    End {
        place: place(
            "acme/data",
            "Data/ItemRepository.cs",
            Some(&format!("Acme.Data.ItemRepository.{method}")),
            line,
        ),
        kind: EndKind::ProcedureCall {
            name: name.map(|(schema, name)| ObjectName {
                schema: schema.to_owned(),
                name: name.to_owned(),
            }),
        },
    }
}

#[test]
fn reads_a_name_shaped_like_a_schema_objects_without_brackets_and_in_lower_case() {
    let named = |schema: &str, name: &str| {
        Some(ObjectName {
            schema: schema.to_owned(),
            name: name.to_owned(),
        })
    };

    assert_eq!(ObjectName::parse("[bp].[Get_Item]"), named("bp", "get_item"));
    assert_eq!(ObjectName::parse("Sales.get_item"), named("sales", "get_item"));
    assert_eq!(ObjectName::parse("get_item"), named("dbo", "get_item"));
    assert_eq!(ObjectName::parse("[bp].get$item#2"), named("bp", "get$item#2"));

    for written in [
        "",
        "a.b.c",
        "@id",
        "#temp",
        "get item",
        "[get item]",
        "[]",
        "[bp]x",
        "bp.",
        "SELECT * FROM items",
    ] {
        assert_eq!(ObjectName::parse(written), None, "{written}");
    }
}

#[test]
fn takes_a_calls_argument_and_marks_one_that_is_not_a_constant_unknown() {
    assert_eq!(
        read(&json!({ "kind": "procedure", "calls": [{ "name": "ExecuteProcedure", "argument": 0 }] })),
        vec![
            call("Run", 31, Some(("bp", "run_job"))),
            call("Run", 32, None),
            call("Run", 33, None),
        ]
    );
}

#[test]
fn takes_a_value_assigned_to_a_member_in_a_method_that_references_the_marker() {
    assert_eq!(
        read(&json!({
            "kind": "procedure",
            "members": [{ "member": "CommandText", "marker": "System.Data.CommandType.StoredProcedure" }]
        })),
        vec![call("Get", 9, Some(("bp", "get_item")))]
    );
}

#[test]
fn takes_each_constant_shaped_like_a_name_in_a_method_that_references_the_marker() {
    assert_eq!(
        read(&json!({ "kind": "procedure", "constants": [{ "marker": "CommandType.StoredProcedure" }] })),
        vec![
            call("Get", 9, Some(("bp", "get_item"))),
            call("Save", 23, Some(("bp", "save_item"))),
        ]
    );
}

#[test]
fn declares_each_procedure_a_script_creates_or_alters_and_no_other_object() {
    let table = Declaration {
        kind: SymbolKind::Object,
        ..procedure("bp", "items")
    };
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![procedure("bp", "Get_Item")],
                ..file("bp/get_item.sql")
            },
            File {
                declarations: vec![table],
                ..file("bp/items.sql")
            },
        ],
        ..Facts::default()
    };
    let project = project("acme/db", &[], &facts);

    assert_eq!(
        procedures(&Index::new(&project)),
        vec![End {
            place: place("acme/db", "bp/get_item.sql", Some("bp.Get_Item"), 1),
            kind: EndKind::Procedure {
                name: ObjectName {
                    schema: "bp".to_owned(),
                    name: "get_item".to_owned(),
                },
            },
        }]
    );
}
