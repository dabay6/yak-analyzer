//! A store's graph as one document: its name, every end, every link and every end that matched nothing
//! (yak-graph spec CMD-2).

use serde_json::json;

use super::printed;
use crate::hand_off::rules::Method;
use crate::linking::sample::place;
use crate::linking::{End, EndKind, Graph, Link, LinkKind, State};

#[test]
fn prints_the_store_its_ends_its_links_and_what_matched_nothing() {
    let from = place("acme/web", "src/app.ts", None, 3);
    let to = place("acme/db", "GetItem.sql", Some("dbo.GetItem"), 1);
    let graph = Graph {
        ends: vec![End {
            place: to.clone(),
            kind: EndKind::ProcedureCall { name: None },
        }],
        links: vec![Link {
            from,
            to,
            kind: LinkKind::Procedure,
            state: State::Exact,
        }],
        unmatched: Vec::new(),
    };
    let document = printed("acme", &graph);

    assert_eq!(document["store"], "acme");
    assert_eq!(document["ends"].as_array().map(Vec::len), Some(1));
    assert_eq!(document["links"][0]["kind"], json!({ "kind": "procedure" }));
    assert_eq!(document["links"][0]["state"], json!({ "state": "exact" }));
    assert_eq!(
        document["unmatched"],
        json!([{ "end": document["ends"][0], "unknown": [] }])
    );
}

#[test]
fn prints_a_call_made_at_run_time_as_an_end_that_matched_nothing() {
    let call = End {
        place: place("acme/web", "src/app.ts", None, 7),
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
            same_origin: false,
        },
    };
    let graph = Graph {
        ends: vec![call],
        links: Vec::new(),
        unmatched: Vec::new(),
    };
    let document = printed("acme", &graph);

    assert_eq!(
        document["unmatched"],
        json!([{ "end": document["ends"][0], "unknown": [] }])
    );
}
