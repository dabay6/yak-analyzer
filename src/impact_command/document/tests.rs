//! An answer as one JSON document, for yak (yak-graph spec CMD-1, IMP-5, VERS-1; impact closeness spec
//! TOTAL-2, DIRECT-4, PROOF-3, PROOF-5; re-export spec OUT-1, PROOF-3).

use serde_json::json;

use super::{how, printed};
use crate::impact::{How, Question};
use crate::impact_command::Report;
use crate::impact_command::sample::{QUESTION, answer, checkout, report, seen};
use crate::linking::sample::place;
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

#[test]
fn holds_the_question_the_places_and_the_chains() {
    let answer = answer(true, false);
    let checkout = checkout(Some("abc123"), false);
    let document = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert_eq!(document["store"], "acme");
    assert_eq!(
        document["question"],
        json!({ "project": "acme/db", "path": "GetItem.sql", "symbol": "dbo.GetItem" })
    );
    assert_eq!(document["changed"][0]["symbol"], "dbo.GetItem");
    assert_eq!(document["affected"][0]["ambiguous"], false);
    assert_eq!(document["affected"][0]["chain"][0]["how"], json!({ "kind": "changed" }));
    assert_eq!(
        document["affected"][0]["chain"][1]["how"],
        json!({ "kind": "link", "link": { "kind": "procedure" }, "state": { "state": "exact" } })
    );
    assert_eq!(document["possible"][0]["end"]["kind"], "call");
    assert_eq!(document["possible"][0]["unknown"], json!(["acme/api"]));
    assert_eq!(document["cut"], json!(null));
    assert_eq!(document.get("notListed"), None);
}

#[test]
fn says_the_direct_uses_were_asked_for_and_that_they_leave_nothing_out() {
    let answer = answer(true, false);
    let checkout = checkout(Some("abc123"), false);
    let question = Question {
        direct: true,
        ..QUESTION
    };
    let document = printed(&Report {
        question: &question,
        ..report(&answer, vec![seen(&checkout)], Unmatched::default())
    });

    assert_eq!(
        document["question"],
        json!({ "project": "acme/db", "path": "GetItem.sql", "symbol": "dbo.GetItem", "direct": true })
    );
    assert_eq!(document["notListed"], json!([]));
}

#[test]
fn holds_what_each_project_s_reading_could_not_see() {
    let answer = answer(false, true);
    let checkout = checkout(Some("abc123"), true);
    let skips = [Skip::Whole("git could not list its files; install git".to_owned())];
    let read = Seen {
        skips: &skips,
        unresolved: 3,
        ..seen(&checkout)
    };
    let unmatched = Unmatched {
        procedure_calls: 2,
        ..Unmatched::default()
    };
    let document = printed(&report(&answer, vec![read], unmatched));

    assert_eq!(
        document["projects"],
        json!([{
            "id": "acme/api",
            "folder": "/work/api",
            "commit": "abc123",
            "changed": true,
            "skips": [{ "reader": null, "line": "git could not list its files; install git" }],
            "unparsed": [],
            "notes": [],
            "unresolved": 3,
        }])
    );
    assert_eq!(
        document["unmatched"],
        json!({ "httpCalls": 0, "procedureCalls": 2, "dependencies": 0 })
    );
    assert_eq!(document["cut"], json!({ "affected": 2, "possible": 0, "direct": 2 }));
}

#[test]
fn holds_null_for_a_commit_git_could_not_tell() {
    let answer = answer(false, false);
    let mut checkout = checkout(None, false);

    checkout.state = None;

    let document = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert_eq!(document["projects"][0]["commit"], json!(null));
    assert_eq!(document["projects"][0]["changed"], json!(null));
}

#[test]
fn holds_a_candidates_others_by_their_places() {
    assert_eq!(
        how(&How::Candidate {
            others: vec![place("acme/app", "app/models.py", Some("app.models.B.save"), 8)],
        }),
        json!({
            "kind": "candidate",
            "others": [{ "project": "acme/app", "file": "app/models.py", "symbol": "app.models.B.save", "line": 8 }],
        })
    );
}
