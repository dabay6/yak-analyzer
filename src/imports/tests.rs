//! Each place a script's code names an import's binding or one of its own exports, and the exports whose
//! declaration holds it (yak-graph spec FACT-1).

use super::{Named, Refer, read};
use crate::facts::{Argument, Target};
use crate::hand_off::rules::Position;
use crate::pages;

/// The places a script names things, read as the graph reads it.
fn refers(path: &str, text: &str) -> Vec<Refer> {
    read(path, text, None, true).expect("the script parses").refers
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
    }
}

/// A place that names one of the script's own exports.
fn own(name: &str, line: usize, within: &[&str]) -> Refer {
    Refer {
        to: Named::Own(name.to_owned()),
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        call: None,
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
            import(0, Some("bus"), 4, &["one"]),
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
    let (read, _) = pages::vue(component, None, true).expect("the component parses");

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
