//! The grouping step finds what it found before, faster: its suffix array is the one a comparison sort
//! made (duplicates at fallow's time spec GRP-2, GRP-3).

use std::hash::{Hash, Hasher};

use super::{Digested, KINDS, Settings, Text, each_kind, found, suffixes};
use crate::forms::{DIGEST, Held, Item, List, ListKind};

/// The suffix array as it was made before this change: prefix doubling, each round put in order by a
/// comparison sort (duplicates at fallow's time spec GRP-3).
fn doubled(symbols: &[u64]) -> Vec<usize> {
    let count = symbols.len();
    let mut order: Vec<usize> = (0..count).collect();

    if count < 2 {
        return order;
    }

    let mut sorted = symbols.to_vec();

    sorted.sort_unstable();
    sorted.dedup();

    let mut rank: Vec<usize> = symbols
        .iter()
        .map(|symbol| sorted.partition_point(|other| other < symbol))
        .collect();
    let mut next = vec![0; count];
    let mut step = 1;

    loop {
        let key = |place: usize| (rank[place], rank.get(place + step).map_or(0, |after| after + 1));

        order.sort_unstable_by_key(|place| key(*place));
        next[order[0]] = 0;

        for pair in order.windows(2) {
            next[pair[1]] = next[pair[0]] + usize::from(key(pair[0]) != key(pair[1]));
        }

        std::mem::swap(&mut rank, &mut next);

        if rank[order[count - 1]] == count - 1 {
            break;
        }

        step *= 2;
    }

    order
}

/// A digest whose first eight bytes are the byte given and whose last is the other.
fn digest(first: u8, last: u8) -> [u8; DIGEST] {
    let mut digest = [first; DIGEST];

    digest[DIGEST - 1] = last;
    digest
}

/// An item of a list whose form has the digest given, which holds ten tokens on the line given.
fn item(digest: [u8; DIGEST], joins: bool, line: usize) -> Item {
    let start = u32::try_from(line).unwrap() * 10;

    Item {
        digest,
        exact: digest,
        joins,
        tokens: 10,
        lines: Some(Held {
            first: line,
            last: line,
            count: 1,
        }),
        start,
        end: start + 9,
        line,
        end_line: line,
        body: None,
    }
}

/// A list of the kind given, holding the items given.
fn list(kind: ListKind, items: Vec<Item>) -> List {
    List { kind, items }
}

/// A sequence of the length given, of symbols below the alphabet's size, drawn from the seed given.
fn drawn(count: usize, alphabet: u64, seed: u64) -> Vec<u64> {
    let mut state = seed;

    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);

            (state >> 33) % alphabet
        })
        .collect()
}

#[test]
fn makes_the_suffix_array_a_comparison_sort_made() {
    let mut sequences: Vec<Vec<u64>> = vec![
        Vec::new(),
        vec![7],
        vec![3, 3],
        vec![5; 64],
        (0..200).collect(),
        (0..200).rev().collect(),
    ];
    // Shaped as `Text::of` makes it: forms that repeat, and a symbol of its own after each list.
    let mut shaped = Vec::new();
    let mut alone = u64::from(u32::MAX);

    for list in 0..40 {
        for item in 0..=list % 9 {
            shaped.push(item % 4);
        }

        alone += 1;
        shaped.push(alone);
    }

    sequences.push(shaped);

    for (count, alphabet) in [(10, 2), (100, 2), (1000, 3), (2000, 10), (5000, 50)] {
        for seed in 0..3 {
            sequences.push(drawn(count, alphabet, seed));
        }
    }

    for symbols in &sequences {
        assert_eq!(suffixes(symbols), doubled(symbols), "{} symbols", symbols.len());
    }
}

#[test]
fn finds_each_kind_in_its_place_whatever_the_number_of_threads() {
    let lists = |line: usize| {
        [
            list(
                ListKind::Statements,
                vec![
                    item(digest(1, 1), true, line),
                    item(digest(2, 2), true, line + 1),
                    item(digest(3, 3), true, line + 2),
                ],
            ),
            list(
                ListKind::Properties,
                vec![item(digest(4, 4), true, line + 3), item(digest(5, 5), true, line + 4)],
            ),
        ]
    };
    let (a, b) = (lists(1), lists(11));
    let files = [("a.ts", a.as_slice()), ("b.ts", b.as_slice())];
    let settings = Settings {
        minimum_tokens: Some(1),
        copies: 2,
        ..Settings::default()
    };
    let one: Vec<_> = KINDS.iter().map(|&kind| found(&files, kind, &settings, 1)).collect();

    assert_eq!(one[0].len(), 1, "a group of statements");
    assert_eq!(one[0][0].kind, ListKind::Statements);
    assert_eq!(one[1].len(), 1, "a group of properties");
    assert_eq!(one[1][0].kind, ListKind::Properties);

    for threads in [1, 2, 3, 5] {
        assert_eq!(
            each_kind(threads, |kind| found(&files, kind, &settings, 1)),
            one,
            "{threads} threads"
        );
    }
}

#[test]
fn hashes_a_digest_by_its_first_eight_bytes() {
    let digest: [u8; DIGEST] = std::array::from_fn(|at| u8::try_from(at).unwrap() + 1);
    let mut hasher = Digested::default();

    digest.hash(&mut hasher);

    assert_eq!(hasher.finish(), u64::from_le_bytes([1, 2, 3, 4, 5, 6, 7, 8]));
}

#[test]
fn numbers_each_form_where_it_is_first_seen_and_tells_apart_forms_whose_first_bytes_match() {
    let a = [
        list(
            ListKind::Statements,
            vec![
                item(digest(1, 1), true, 1),
                item(digest(2, 2), true, 2),
                item(digest(1, 1), true, 3),
                item(digest(3, 3), false, 4),
            ],
        ),
        list(ListKind::Properties, vec![item(digest(2, 2), true, 5)]),
    ];
    let b = [list(
        ListKind::Statements,
        vec![item(digest(2, 2), true, 1), item(digest(1, 4), true, 2)],
    )];
    let files = [("a.ts", a.as_slice()), ("b.ts", b.as_slice())];
    let text = Text::of(&files, ListKind::Statements);
    let alone = u64::from(u32::MAX);

    assert_eq!(text.symbols, [0, 1, 0, alone + 1, alone + 2, 1, 2, alone + 3]);
    assert_eq!(
        text.places,
        [
            Some((0, 0, 0)),
            Some((0, 0, 1)),
            Some((0, 0, 2)),
            Some((0, 0, 3)),
            None,
            Some((1, 0, 0)),
            Some((1, 0, 1)),
            None,
        ]
    );
}
