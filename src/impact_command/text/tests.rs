//! An answer as text: its places grouped by project and file, each chain a step a line, what was read,
//! and that nothing else depends on a place only when nothing was missed (yak-graph spec CMD-1, IMP-5).

use super::{how, printed};
use crate::facts::Note;
use crate::impact::How;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::linking::sample::place;
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

#[test]
fn prints_the_places_their_chains_what_was_read_and_the_cut() {
    let answer = answer(true, true);
    let checkout = checkout(Some("abc123"), true);
    let skips = [Skip::Part {
        reader: "csharp".to_owned(),
        line: "the .NET 10 runtime is not installed; install it".to_owned(),
    }];
    let notes = [Note {
        path: "Api.csproj".to_owned(),
        text: "a condition".to_owned(),
    }];
    let read = Seen {
        skips: &skips,
        notes: &notes,
        unresolved: 2,
        ..seen(&checkout)
    };
    let unmatched = Unmatched {
        http_calls: 1,
        ..Unmatched::default()
    };

    assert_eq!(
        printed(&report(&answer, vec![read], unmatched)),
        "Impact of acme/db GetItem.sql dbo.GetItem, in the store acme

Changed: 1
  acme/db
    GetItem.sql
      1  dbo.GetItem

Affected: 1
  acme/api
    Items.cs
      12  Acme.Items.Get
        1. acme/db GetItem.sql:1 dbo.GetItem: changed
        2. acme/api Items.cs:12 Acme.Items.Get: a procedure link to the step before, exact

May be affected, to check by hand: 1
  acme/web
    src/app.ts
      3  outside every symbol
        an HTTP call made at run time; its match may be in acme/api, not read whole

Read
  acme/api: /work/api
    at abc123, with changes not committed
    not read, the files of csharp: the .NET 10 runtime is not installed; install it
    not followed: Api.csproj: a condition
    names not resolved: 2

Call ends that matched nothing: 1 HTTP calls, 0 procedure calls, 0 dependencies
The answer is cut: 2 affected places and 0 places that may be affected are left out."
    );
}

#[test]
fn says_nothing_else_depends_on_a_place_when_nothing_was_missed() {
    let answer = answer(false, false);
    let checkout = checkout(None, false);
    let text = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert!(text.contains("Affected: 0\n  Nothing else depends on it.\n"), "{text}");
    assert!(text.contains("  acme/api: /work/api\n    no commit yet\n"), "{text}");
}

#[test]
fn never_says_nothing_else_depends_on_a_place_when_something_was_missed() {
    let answer = answer(false, false);
    let checkout = checkout(Some("abc123"), false);
    let read = Seen {
        unresolved: 1,
        ..seen(&checkout)
    };
    let text = printed(&report(&answer, vec![read], Unmatched::default()));

    assert!(!text.contains("Nothing else depends on it."), "{text}");
    assert!(
        text.contains("  Nothing else was found to depend on it in what was read; what was not seen is below."),
        "{text}"
    );
}

#[test]
fn says_when_git_could_not_tell_a_commit() {
    let answer = answer(false, false);
    let mut checkout = checkout(None, false);

    checkout.state = None;

    let text = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert!(text.contains("    git could not tell its commit\n"), "{text}");
}

#[test]
fn names_a_candidates_others_or_says_it_is_the_one_left() {
    assert_eq!(
        how(&How::Candidate {
            others: vec![place("acme/app", "app/models.py", Some("app.models.B.save"), 8)],
        }),
        "may reference the step before, one of several candidates with acme/app app/models.py:8 app.models.B.save"
    );
    assert_eq!(
        how(&How::Candidate { others: Vec::new() }),
        "may reference the step before, the one candidate the reader could not confirm"
    );
}
