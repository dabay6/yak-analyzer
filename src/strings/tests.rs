//! The strings a script uses, where, and with what value (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).

use std::fmt::Write;

use super::{Imported, Part, Text, Worked};
use crate::facts::{Argument, Given, Helper, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports;

/// The strings of a script, read as the graph reads it.
fn strings(path: &str, text: &str) -> Vec<Text> {
    imports::read(path, text, None, imports::Depth::Facts)
        .expect("the script parses")
        .strings
}

/// A call's name as the script writes it.
fn named(name: &str) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

/// An argument at a position of a call made on no other call's result.
fn argument(call: &str, position: u32) -> Site {
    Site::Argument(Argument {
        call: named(call),
        position: Position::Index(position),
        receiver: None,
    })
}

/// A string on a line, in the exports given.
fn text(value: Value, site: Site, line: usize, within: &[&str]) -> Text {
    Text {
        value,
        site,
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        imported: None,
        passed: None,
        helper: None,
        branch: false,
    }
}

/// A read of an import's export, and of the members read off it.
fn read(import: usize, name: &str, members: &[&str]) -> Imported {
    Imported {
        import,
        name: name.to_owned(),
        members: members.iter().map(|member| (*member).to_owned()).collect(),
    }
}

/// A constant.
fn constant(text: &str) -> Value {
    Value::Constant(text.to_owned())
}

/// A template: each part constant text, or a hole where it is none.
fn template(pieces: &[Option<&str>]) -> Value {
    Value::Template(
        pieces
            .iter()
            .map(|piece| piece.map_or(Piece::Hole, |text| Piece::Literal(text.to_owned())))
            .collect(),
    )
}

#[test]
fn reports_a_calls_arguments_that_may_be_strings_each_with_its_value_and_position() {
    let script = "\
import { get } from './http';
export function load(id: string) {
  get('/items', 3, () => id);
  get(`items/${id}`);
  get(id);
  api.items.get(undefined, 'json', ...rest, 'after');
}
";

    assert_eq!(
        strings("src/load.ts", script),
        vec![
            text(constant("/items"), argument("get", 0), 3, &["load"]),
            text(template(&[Some("items/"), None]), argument("get", 0), 4, &["load"]),
            text(Value::Unknown, argument("get", 0), 5, &["load"]),
            text(constant("json"), argument("api.items.get", 1), 6, &["load"]),
        ]
    );
}

#[test]
fn works_out_a_value_from_the_files_own_constants_and_leaves_the_rest_to_run_time() {
    let script = "\
const base = 'api';
const items = `${base}/items`;
const routes = { byId: items + '/' + 1, list: items };
let moved = 'old';
moved = 'new';
import { remote } from './remote';
export const load = () => {
  fetch(routes.byId);
  fetch(routes.list + '?all');
  fetch(moved);
  fetch(remote);
  fetch(routes.missing);
};
";

    let found: Vec<Text> = strings("src/load.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(_)))
        .collect();

    assert_eq!(
        found,
        vec![
            text(
                template(&[Some("api/items/"), None]),
                argument("fetch", 0),
                8,
                &["load"]
            ),
            text(constant("api/items?all"), argument("fetch", 0), 9, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 10, &["load"]),
            // The import's binding is marked, for the reader to work out (yak-graph spec FACT-10).
            Text {
                imported: Some(Worked::Unknown(Some(read(0, "remote", &[])))),
                ..text(Value::Unknown, argument("fetch", 0), 11, &["load"])
            },
            text(Value::Unknown, argument("fetch", 0), 12, &["load"]),
        ]
    );
}

#[test]
fn takes_a_name_destructured_from_a_value_as_known_only_at_run_time() {
    let script = "\
const config = { base: '/api' };
const { base } = config;
const { client } = makeApi('/v1');
export function load() {
  fetch(base);
  client.get('/x');
}
";

    let found: Vec<Text> = strings("src/load.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(_)))
        .collect();

    assert_eq!(
        found,
        vec![
            text(constant("/v1"), argument("makeApi", 0), 3, &[]),
            text(Value::Unknown, argument("fetch", 0), 5, &["load"]),
            text(constant("/x"), argument("client.get", 0), 6, &["load"]),
        ]
    );
}

#[test]
fn works_out_names_that_repeat_each_other_in_time_bounded_by_the_file() {
    // Each name repeats the one before four times, so following every use afresh takes 4^16 steps.
    let mut script = "const n0 = 'x';\n".to_owned();

    for level in 1..=30 {
        let before = level - 1;

        writeln!(
            script,
            "const n{level} = `${{n{before}}}${{n{before}}}${{n{before}}}${{n{before}}}`;"
        )
        .expect("a string takes text");
    }

    script.push_str("fetch(n2);\n");

    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let _ = sender.send(strings("src/names.ts", &script));
    });

    let found = receiver
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the strings are found in time");

    assert_eq!(
        found.last(),
        Some(&text(constant(&"x".repeat(16)), argument("fetch", 0), 32, &[]))
    );
}

#[test]
fn reports_declared_values_and_an_objects_members_by_their_path() {
    let script = "\
export const Uri = {
  items: { byId: 'items/{0}', list: '/items' },
  count: 3,
} as const;
export const ORDERS = '/orders';
let once = 'kept';
export class Client {
  base = 'api/v1';
}
";

    assert_eq!(
        strings("src/uri.ts", script),
        vec![
            text(
                constant("items/{0}"),
                Site::Declared("items.byId".to_owned()),
                2,
                &["Uri.items.byId"]
            ),
            text(
                constant("/items"),
                Site::Declared("items.list".to_owned()),
                2,
                &["Uri.items.list"]
            ),
            text(constant("/orders"), Site::Declared("ORDERS".to_owned()), 5, &["ORDERS"]),
            text(constant("kept"), Site::Declared("once".to_owned()), 6, &[]),
            text(constant("api/v1"), Site::Declared("base".to_owned()), 8, &["Client"]),
        ]
    );
}

#[test]
fn takes_a_member_a_later_method_of_the_same_name_hides_as_known_only_at_run_time() {
    let script = "\
const paths = { list: '/items', list() { return '/other'; }, get one() { return '/one'; }, one: '/item' };
fetch(paths.list);
fetch(paths.one);
";

    let passed: Vec<Text> = strings("src/paths.ts", script)
        .into_iter()
        .filter(|text| matches!(text.site, Site::Argument(_)))
        .collect();

    assert_eq!(
        passed,
        vec![
            text(Value::Unknown, argument("fetch", 0), 2, &[]),
            text(constant("/item"), argument("fetch", 0), 3, &[]),
        ]
    );
}

#[test]
fn reports_values_assigned_to_members_and_given_to_an_object_outside_a_declaration() {
    let script = "\
export function send(command: { text: string }) {
  command.text = 'get_item';
  run({ text: 'list_items', retries: 2 });
}
";

    assert_eq!(
        strings("src/send.ts", script),
        vec![
            text(constant("get_item"), Site::Assigned("text".to_owned()), 2, &["send"]),
            text(constant("list_items"), Site::Assigned("text".to_owned()), 3, &["send"]),
        ]
    );
}

#[test]
fn reports_a_decorators_arguments_and_the_empty_string_for_one_given_none() {
    let script = "\
@Controller('items')
export class Items {
  @Get()
  list() {}
  @Get(':id')
  one() {}
  @Injectable
  other() {}
}
";
    // Each with the line of the declaration it is on (FACT-11).
    let attribute = |name: &str, on: u32| Site::Attribute {
        name: named(name),
        position: Position::Index(0),
        on: Some(on),
    };

    assert_eq!(
        strings("src/items.ts", script),
        vec![
            text(constant("items"), attribute("Controller", 2), 1, &["Items"]),
            text(constant(""), attribute("Get", 4), 3, &["Items"]),
            text(constant(":id"), attribute("Get", 6), 5, &["Items"]),
            text(constant(""), attribute("Injectable", 8), 7, &["Items"]),
        ]
    );
}

#[test]
fn gives_a_calls_receiver_chain_through_calls_and_names_bound_once_in_the_same_function() {
    let script = "\
const outer = app.group('/top');
export function routes(app: App) {
  app.group('/v1').group('/items').get('/{id}');
  const items = app.group('/orders');
  items.get('/{id}');
  outer.get('/x');
}
";
    let group = |prefix: &str, outer: Option<Box<Receiver>>| {
        Some(Box::new(Receiver {
            call: named("app.group"),
            strings: vec![Given {
                position: Position::Index(0),
                value: constant(prefix),
            }],
            outer,
            bound: None,
        }))
    };
    let get = |receiver: Option<Box<Receiver>>| {
        Site::Argument(Argument {
            call: named("get"),
            position: Position::Index(0),
            receiver,
        })
    };
    let found: Vec<Text> = strings("src/routes.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(argument) if argument.call.name.ends_with("get")))
        .collect();

    assert_eq!(
        found,
        vec![
            text(
                constant("/{id}"),
                get(Some(Box::new(Receiver {
                    call: named("group"),
                    strings: vec![Given {
                        position: Position::Index(0),
                        value: constant("/items"),
                    }],
                    outer: group("/v1", None),
                    bound: None,
                }))),
                3,
                &["routes"]
            ),
            text(
                constant("/{id}"),
                Site::Argument(Argument {
                    call: named("items.get"),
                    position: Position::Index(0),
                    receiver: group("/orders", None),
                }),
                5,
                &["routes"]
            ),
            text(
                constant("/x"),
                Site::Argument(Argument {
                    call: named("outer.get"),
                    position: Position::Index(0),
                    receiver: None,
                }),
                6,
                &["routes"]
            ),
        ]
    );
}

#[test]
fn marks_each_part_that_reads_an_import_with_the_read() {
    let script = "import { Uri, count } from './uri';
import * as api from './uri';
const run = Uri.billing.run;
export const load = () => {
  post(run);
  post(`${api.Base}/items/${id}`);
  post(api.Uri.other.x + '?all');
  post(count + 1);
  post(api);
};
";

    assert_eq!(
        strings("src/load.ts", script)
            .into_iter()
            .map(|found| (found.line, found.value, found.imported))
            .collect::<Vec<_>>(),
        vec![
            (
                5,
                Value::Unknown,
                Some(Worked::Unknown(Some(read(0, "Uri", &["billing", "run"]))))
            ),
            (
                6,
                template(&[None, Some("/items/"), None]),
                Some(Worked::Template(vec![
                    Part::Hole(Some(read(1, "Base", &[]))),
                    Part::Literal("/items/".to_owned()),
                    Part::Hole(None),
                ]))
            ),
            (
                7,
                template(&[None, Some("?all")]),
                Some(Worked::Template(vec![
                    Part::Hole(Some(read(1, "Uri", &["other", "x"]))),
                    Part::Literal("?all".to_owned()),
                ]))
            ),
            // A sum with no text in it, and a namespace passed whole, are known only at run time.
            (8, Value::Unknown, None),
            (9, Value::Unknown, None),
        ]
    );
}

#[test]
fn settles_each_read_with_the_value_found_for_it_and_leaves_the_rest_to_run_time() {
    let worked = Worked::Template(vec![
        Part::Hole(Some(read(0, "Base", &[]))),
        Part::Literal("/".to_owned()),
        Part::Hole(Some(read(0, "Uri", &["run"]))),
    ]);

    assert_eq!(
        worked.settled(&mut |imported| (imported.name == "Base").then(|| constant("api"))),
        template(&[Some("api/"), None])
    );
    assert_eq!(
        worked.settled(&mut |imported| Some(match imported.name.as_str() {
            "Base" => constant("api"),
            _ => template(&[Some("run/"), None]),
        })),
        template(&[Some("api/run/"), None])
    );
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).settled(&mut |_| Some(constant("x"))),
        constant("x")
    );
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).moved(2),
        Worked::Unknown(Some(read(2, "Uri", &[])))
    );
}

#[test]
fn names_the_call_a_helper_call_is_passed_to_and_the_helper_call_on_its_result() {
    let script = "\
export function load(id: string) {
  client.get(formatPath('items/{0}', id), 2);
  client.get(
    formatPath('items/{0}', id),
  );
  client.get(outer(inner('x')));
  client.get(id ? formatPath('a', id) : 'b');
}
";
    let site = |call: &str, position: u32| Argument {
        call: named(call),
        position: Position::Index(position),
        receiver: None,
    };
    let used = |value: Value, call: &str, position: u32, line: usize| {
        text(value, Site::Argument(site(call, position)), line, &["load"])
    };
    let helper = |call: &str, strings: &[u32]| {
        Some(Helper {
            call: named(call),
            receiver: None,
            strings: strings.iter().map(|at| Position::Index(*at)).collect(),
        })
    };
    let result = |call: &str, line: usize, made_by: Option<Helper>| Text {
        helper: made_by,
        ..used(Value::Unknown, call, 0, line)
    };
    let given = |value: Value, call: &str, position: u32, line: usize, to: Argument| Text {
        passed: Some(to),
        ..used(value, call, position, line)
    };
    let found: Vec<Text> = strings("src/load.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(_)))
        .collect();

    assert_eq!(
        found,
        vec![
            result("client.get", 2, helper("formatPath", &[0, 1])),
            given(constant("items/{0}"), "formatPath", 0, 2, site("client.get", 0)),
            given(Value::Unknown, "formatPath", 1, 2, site("client.get", 0)),
            // A call written over several lines: each use is on the line its argument starts on.
            result("client.get", 4, helper("formatPath", &[0, 1])),
            given(constant("items/{0}"), "formatPath", 0, 4, site("client.get", 0)),
            given(Value::Unknown, "formatPath", 1, 4, site("client.get", 0)),
            // A helper of a helper: each names the call it is passed to, and only that one.
            result("client.get", 6, helper("outer", &[0])),
            Text {
                passed: Some(site("client.get", 0)),
                ..result("outer", 6, helper("inner", &[0]))
            },
            given(constant("x"), "inner", 0, 6, site("outer", 0)),
            // A branch that is a helper call is not passed to the call itself.
            used(Value::Unknown, "client.get", 0, 7),
            used(constant("b"), "client.get", 0, 7),
            used(constant("a"), "formatPath", 0, 7),
            used(Value::Unknown, "formatPath", 1, 7),
        ]
    );
}

#[test]
fn reports_a_use_for_each_branch_of_a_conditional_written_in_place_or_bound_once_to_a_name() {
    let script = "\
export function load(flag: boolean) {
  get(flag ? '/a' : '/b');
  get(flag ? '/a' : flag ? '/b' : '/c');
  const chosen = flag ? '/a' : '/a';
  get(chosen);
  get(flag ? '/a' : undefined);
  get(`x/${flag ? 'a' : 'b'}`);
  get(flag ? 3 : 4);
  get(flag || '/a');
}
";
    let found: Vec<Text> = strings("src/load.ts", script)
        .into_iter()
        .filter(|found| matches!(&found.site, Site::Argument(_)))
        .collect();
    let used = |value: Value, line: usize| text(value, argument("get", 0), line, &["load"]);

    assert_eq!(
        found,
        vec![
            used(constant("/a"), 2),
            used(constant("/b"), 2),
            // A branch that is a conditional gives its own branches.
            used(constant("/a"), 3),
            used(constant("/b"), 3),
            used(constant("/c"), 3),
            // Two branches of the same value give one use.
            used(constant("/a"), 5),
            // A branch that is never a string gives none.
            used(constant("/a"), 6),
            // A conditional inside a template is a part known only at run time.
            used(template(&[Some("x/"), None]), 7),
            // `||` is not a conditional.
            used(Value::Unknown, 9),
        ]
    );
}
