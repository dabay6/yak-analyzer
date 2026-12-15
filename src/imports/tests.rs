//! Each place a script's code names an import's binding or one of its own exports, and the exports whose
//! declaration holds it (yak-graph spec FACT-1).

use super::{Depth, Member, Named, Refer, read};
use crate::duplication::Lens;
use crate::facts::{Argument, Target};
use crate::hand_off::rules::Position;
use crate::pages;

/// The places a script names things, read as the graph reads it.
fn refers(path: &str, text: &str) -> Vec<Refer> {
    read(path, text, None, Depth::Facts).expect("the script parses").refers
}

#[test]
fn a_lists_only_parse_reads_the_same_lists_as_a_whole_one_and_nothing_else() {
    let lens = Lens::default();
    let script = "import { a } from './a';
export function one(items: number[]) {
  const total = items.length;
  return { width: total, height: total * 2 };
}
";
    let whole = read("src/one.ts", script, Some(&lens), Depth::Whole).expect("the script parses");
    let lists = read("src/one.ts", script, Some(&lens), Depth::Lists).expect("the script parses");

    // The statement lists are read the same way (duplicates at fallow's time spec ONLY-2, ONLY-4).
    assert_ne!(whole.lists.len(), 0);
    assert_eq!(lists.lists, whole.lists);
    assert!(lists.imports.is_empty() && lists.exports.is_empty() && lists.units.is_empty());
}

#[test]
fn a_lists_only_parse_retries_as_a_script_and_fails_as_a_whole_one_does() {
    let lens = Lens::default();
    // `with` is not allowed in a module, so this parses only as a script.
    let script = "with (scope) { total = 1; }\n";

    assert_eq!(
        read("src/old.js", script, Some(&lens), Depth::Lists)
            .expect("the script parses as a script")
            .lists,
        read("src/old.js", script, Some(&lens), Depth::Whole)
            .expect("the script parses as a script")
            .lists
    );

    let broken = |depth| {
        read("src/broken.ts", "const = ;\n", Some(&lens), depth)
            .map(|_| ())
            .map_err(|broken| (broken.line, broken.message))
    };

    assert!(broken(Depth::Lists).is_err());
    assert_eq!(broken(Depth::Lists), broken(Depth::Whole));
}

#[test]
fn a_lists_only_parse_of_a_vue_component_reads_its_blocks_lists() {
    let lens = Lens::default();
    let component = "<template>\n  <div><p>one</p><p>two</p></div>\n</template>
<script lang=\"ts\">
export function one(items: number[]) {
  return items.length;
}
</script>
<script lang=\"coffee\">
x = 1
</script>
";
    let (whole, whole_skipped) = pages::vue(component, Some(&lens), Depth::Whole).expect("the component parses");
    let (lists, lists_skipped) = pages::vue(component, Some(&lens), Depth::Lists).expect("the component parses");

    assert_ne!(whole.lists.len(), 0);
    assert_eq!(lists.lists, whole.lists);
    assert_eq!(lists_skipped, whole_skipped);
    assert!(lists.exports.is_empty() && lists.units.is_empty());
}

/// A place that names an export of an import's target, or every export of it.
fn import(import: usize, name: Option<&str>, line: usize, within: &[&str]) -> Refer {
    Refer {
        to: Named::Import {
            import,
            name: name.map(str::to_owned),
        },
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        call: None,
        members: Vec::new(),
    }
}

/// A place that names one of the script's own exports.
fn own(name: &str, line: usize, within: &[&str]) -> Refer {
    Refer {
        to: Named::Own(name.to_owned()),
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        call: None,
        members: Vec::new(),
    }
}

/// A place as given, with the members read off it by name.
fn reading(refer: Refer, members: &[&str]) -> Refer {
    Refer {
        members: members.iter().map(|name| (*name).to_owned()).collect(),
        ..refer
    }
}

/// A member of an exported object, by its path from the export, on its line.
fn member(name: &str, line: usize) -> Member {
    Member {
        name: name.to_owned(),
        line,
    }
}

/// A place as given, as the argument at the position given of a call of the name given.
fn argument(refer: Refer, call: &str, position: u32) -> Refer {
    Refer {
        call: Some(Argument {
            call: Target {
                name: call.to_owned(),
                full: None,
                namespaces: Vec::new(),
                arity: 0,
                package: None,
                subpath: None,
                module: None,
            },
            position: Position::Index(position),
            receiver: None,
        }),
        ..refer
    }
}

#[test]
fn records_every_place_a_binding_is_named_with_the_export_that_holds_it() {
    let script = "\
import { get } from './http';
import * as routes from './routes';
import './polyfill';
export function one() { return get(routes.item); }
export function two() { return get(routes.list); }
function helper() { return get(routes); }
export const three = () => helper() + one();
export { helper as four };
";

    assert_eq!(
        refers("src/api.ts", script),
        vec![
            import(2, None, 3, &[]),
            own("one", 7, &["three"]),
            own("four", 7, &["three"]),
            import(0, Some("get"), 4, &["one"]),
            import(0, Some("get"), 5, &["two"]),
            import(0, Some("get"), 6, &["four"]),
            argument(import(1, Some("item"), 4, &["one"]), "get", 0),
            argument(import(1, Some("list"), 5, &["two"]), "get", 0),
            argument(import(1, None, 6, &["four"]), "get", 0),
        ]
    );
}

#[test]
fn records_the_call_a_place_is_an_argument_of_with_its_position() {
    let script = "\
import { GetItem, bus } from './commands';
import * as all from './all';
const log = require('./log');
export function one(id) { return bus.execute(id, new GetItem(id)); }
export function two() { return send((GetItem as any), ...rest, GetItem); }
export function three() { return GetItem(all.ListItems, log.write); }
";

    assert_eq!(
        refers("src/api.ts", script),
        vec![
            argument(import(2, Some("write"), 6, &["three"]), "GetItem", 1),
            argument(import(0, Some("GetItem"), 4, &["one"]), "bus.execute", 1),
            argument(import(0, Some("GetItem"), 5, &["two"]), "send", 0),
            import(0, Some("GetItem"), 5, &["two"]),
            import(0, Some("GetItem"), 6, &["three"]),
            reading(import(0, Some("bus"), 4, &["one"]), &["execute"]),
            argument(import(1, Some("ListItems"), 6, &["three"]), "GetItem", 0),
        ]
    );
}

#[test]
fn records_the_call_a_member_read_through_optional_chaining_is_an_argument_of() {
    let script = "\
import * as routes from './routes';
export function one() { return send(routes?.item); }
";

    assert_eq!(
        refers("src/api.ts", script),
        vec![argument(import(0, Some("item"), 2, &["one"]), "send", 0)]
    );
}

#[test]
fn records_the_places_of_a_vue_components_blocks_and_template_counted_in_the_file() {
    let component = "\
<template>
  <Card :title=\"title\" />
</template>
<script src=\"./setup.ts\"></script>
<script setup lang=\"ts\">
import Card from './Card.vue';
export const title = 'Items';
</script>
";
    let (read, _) = pages::vue(component, None, Depth::Facts).expect("the component parses");

    assert_eq!(
        read.refers,
        vec![
            import(0, None, 4, &[]),
            import(1, Some("default"), 2, &[]),
            own("title", 2, &[]),
        ]
    );
}

#[test]
fn records_the_uses_of_an_mdx_documents_imports_outside_every_export() {
    let document = "\
import { Chart } from './chart';
import './styles.css';

<Chart />
";

    assert_eq!(
        pages::mdx(document).0.refers,
        vec![import(0, Some("Chart"), 4, &[]), import(1, None, 2, &[])]
    );
}

#[test]
fn records_each_member_of_an_exported_object_and_the_members_a_place_reads_off_a_binding() {
    let script = "import { Uri } from './uri';
import * as api from './uri';
export const Local = {
  a: { b: 'x' },
  'c-d': 'y',
  [key]: { e: 'z' },
  ...rest,
};
export function one() { return post(Uri.billing.run, Local.a.b); }
export function two() { const { billing } = Uri; return api.Uri.billing[key] + Uri!.other.x; }
";
    let read = read("src/api.ts", script, None, Depth::Facts).expect("the script parses");

    // A member whose key is computed, and a spread, are not split out (yak-graph spec FACT-9).
    assert_eq!(
        read.members,
        vec![member("Local.a", 4), member("Local.a.b", 4), member("Local.c-d", 5)]
    );
    assert_eq!(
        read.refers,
        vec![
            argument(reading(own("Local", 9, &["one"]), &["a", "b"]), "post", 1),
            argument(
                reading(import(0, Some("Uri"), 9, &["one"]), &["billing", "run"]),
                "post",
                0
            ),
            import(0, Some("Uri"), 10, &["two"]),
            reading(import(0, Some("Uri"), 10, &["two"]), &["other", "x"]),
            reading(import(1, Some("Uri"), 10, &["two"]), &["billing"]),
        ]
    );
}

#[test]
fn holds_a_place_in_a_member_by_the_innermost_member_of_an_exported_object() {
    let script = "import { base } from './base';
export const Uri = {
  billing: { run: `${base}/run`, other: 'x' },
};
";

    assert_eq!(
        refers("src/uri.ts", script),
        vec![import(0, Some("base"), 3, &["Uri.billing.run"])]
    );
}
