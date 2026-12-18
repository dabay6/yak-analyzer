# duplicates at fallow's time, plan 2: a faster grouping step, and the bar on both machines: implementation plan

**Goal:** The grouping step (`duplication::groups`) finds the same groups in about half the time, by the
three changes its timing calls for, and `duplicates` is then measured against fallow's `find_dupes` on
the six roots on Linux and on Windows.

**Architecture:** The grouping step's time is in finding each list kind's repeats: building the
sequence of symbols (`Text::of`) and its suffix array (`suffixes`). The suffix array keeps its prefix
doubling but orders each round by two counting sorts instead of a comparison sort; the map that numbers
the forms hashes a digest by its first eight bytes; and the five list kinds are found on threads through
the one helper every pass on threads runs through (`scripts::ahead`), their results taken in their
order. Nothing after the repeats changes. The measuring is two live checks, Linux here and Windows
through a package.

**Spec:** docs/specs/2026-12-15-duplicates-at-fallow-time-design.md

**Implements:** GRP-1 to GRP-3, MEET-1 to MEET-7, PR-2

## Global constraints

- `duplicates`' groups, their order, their copies' order, their acceptance, its `settings` and its
  notices stay byte for byte as at this branch's base (`54ddd64`), on every fixture and on the six roots
  (GRP-3; anti-goals).
- Every other command's output and exit are unchanged; `audit` reports duplication through the same
  `groups`, so its findings stay byte for byte too (anti-goals).
- The number of threads is `available_parallelism()`, or 1, never more than the items; no setting for
  it; every thread the helper starts has `STACK`; a panic is kept in its item's place and passed on in
  order (THR-2, THR-3; anti-goals).
- The bar: the first-call median of `duplicates` at most 1.1 times `find_dupes`'; a ratio between 1.0
  and 1.2 is timed once more and the retime decides (MEET-2).
- Times, splits and private repository names go in the item's report folder, never in the repository
  (MEET-4; CONTRIBUTING.md).
- clippy pedantic with `-D warnings`; no `unwrap` outside tests; dependencies pinned, and none added
  (CONTRIBUTING.md).

## The decisions this plan makes

1. **GRP-1's split was taken while writing this plan,** by a probe build of `54ddd64` on yakshaver on
   Linux, and is in the item's report folder (`pr-2/judged-pace.md`, with the probe's source beside it).
   The step took about 55 ms on one thread; finding the repeats of statements and of properties was
   53 ms of it: the suffix array 26 ms, building the sequence 16 ms, making the groups 8 ms, the common
   prefixes, intervals and left-maximal filter 3 ms. Keeping the widest groups (`outermost`'s every
   pair), which the code read pointed at, took under 1 ms, so it stays as it is.
2. **Three changes, each tried in the probe first** (GRP-2), with their times before and after on
   yakshaver, Linux, under a load average of 10 to 13:

   | Change | Part it speeds up | Before | After |
   |---|---|---|---|
   | Task 1: the suffix array orders each doubling round by two counting sorts | the suffix array, statements / properties | 17.5 / 8.2 ms | 7.5 to 10.2 / about 4 ms |
   | Task 2: the forms' map hashes a digest by its first eight bytes | building the sequence, statements / properties | 11.0 to 14.1 / 3.5 to 4.2 ms | 6.8 to 9.2 / 3.3 to 3.8 ms |
   | Task 3: the five list kinds are found on threads | every kind's repeats found | about 38 ms, one after another | about 23 ms, the longest kind's |

   With all three, the step's median was 27 ms against 35 ms with the kinds on one thread (the same
   build, taking turns, 9 runs each), and the CLI `duplication` on yakshaver went from 0.139 s to
   0.110 s median (15 runs each, taking turns), with output byte-identical with `f85e12b`'s. Task 4
   times the step again from the real build.
3. **The suffix array is the same array by construction.** A suffix array is the one order of the
   sequence's suffixes, and every suffix here is distinct, since each list ends in a symbol of its own;
   prefix doubling reaches it whatever sort puts each round in order, as long as the sort orders by the
   same pair of ranks. So `suffixes` keeps its ranks, its pairs and its end, and only the sort changes:
   the places by the rank of what follows them, then, keeping that order, by their own rank, each a
   counting sort over ranks below the number of places.
4. **The forms keep their numbers.** A form is numbered by where it is first seen, which depends on the
   map's answers, not on its hasher: a hasher changes only where the map keeps a key, and two digests
   whose first eight bytes match are still told apart by the map's own comparison. The digest is the
   first sixteen bytes of a SHA-256 digest, so its first eight are already spread evenly. The hasher
   ignores the length the array writes before its bytes, which is always sixteen.
5. **The kinds on threads go through `scripts::ahead`** with `scripts::threads(available_parallelism(),
   5)` threads, so at most four start; each kind's result is taken in the kinds' order, statements
   first, and a kind whose thread did not take it is found on the calling thread. A panic while finding
   one kind is passed on when its turn comes, as when the kinds were found one after another. The
   statements' groups are still chosen, and their copies in unreported files removed, before the
   pieces', so `Unreported`'s entries and counts fill in the same order.
6. **GRP-3's tests:** the old suffix array is kept in the tests only (`doubled`, the code as it stands
   at `54ddd64`) and compared with the new one over made-up sequences: the empty one, one symbol, all one
   symbol, every symbol distinct either way round, one shaped as `Text::of` makes it, and drawn ones over
   alphabets of 2 to 50 symbols up to 5,000 long. The duplication fixtures under `tests/` each build a
   project and run the binary, so they can't call `suffixes`; their written-down outputs, made before
   this change, are what hold "the same groups" on each fixture, and MEET-7 holds them on the six roots
   (as plan 1's decision 5 did for the lists-only reading).
7. **Task 1's Test line first checks that its test is listed.** `src/duplication.rs` has no test module
   yet, and the line that declares it is code, so before Task 1's code its tests file is not compiled
   and a filtered `cargo test` would pass with no test run. `cargo test … -- --list` piped to `grep`
   fails until the test exists, so the test-first run fails for the reason it should. Tasks 2 and 3 add
   to the module Task 1 declared and need no such check.
8. **The measuring is two live checks, Task 4 on Linux and Task 5 on Windows,** as plan 1's Task 4 was:
   they need fallow, the six roots and the owner's machines. Plan 1's Windows rerun saw `entry_points`
   slower by more than a tenth (put down to noise; `windows-run2-note.md`), and its first Windows run saw
   fallow faster on a warm call on yakshaver (1.08): both are looked at again here, the first by MEET-5's
   retime and the second by MEET-2's warm split.

## Review focus

- **A panic while finding one kind's groups.** No fixture makes the grouping step panic; Task 3 relies
  on `scripts::ahead` and `scripts::taken`, whose own tests (`src/scripts/tests.rs`) pin that a panic is
  kept in its item's place and passed on when it is taken.
- **The order the unreported files' counts and accepted entries fill in.** `Unreported::removed` runs
  for the statements before the pieces, as before; `tests/unreported.rs` and the accepted-group tests in
  `tests/audit.test.rs` run unchanged and pin the notices it leads to.
- **`audit`'s duplication findings.** `audit` calls the same `groups`; `tests/audit.test.rs` runs
  unchanged.
- **A suffix array of a sequence with one place, or none.** `suffixes` returns before its first round;
  Task 1's test covers both.

### Task 1: The suffix array by counting sorts

**Implements:** GRP-1, GRP-2, GRP-3

**Test:** `cargo test --release --locked --bin yak-analyzer duplication::tests -- --list | grep -q 'suffix_array.*: test$' && cargo test --release --locked --bin yak-analyzer duplication::tests`

**Files:**
- Modify: `src/duplication.rs`
- Test: `src/duplication/tests.rs`

**Interfaces:**
- Consumes: `suffixes(symbols: &[u64]) -> Vec<usize>` as it stands.
- Produces: the same `suffixes`, ordering each round by `counted(places: &[usize], keys: usize, key:
  impl Fn(usize) -> usize) -> Vec<usize>`; the module `duplication::tests`.

- [ ] **Step 1: Write the failing test**

```rust path=src/duplication/tests.rs
//! The grouping step finds what it found before, faster: its suffix array is the one a comparison sort
//! made (duplicates at fallow's time spec GRP-2, GRP-3).

use super::suffixes;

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
```

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test --release --locked --bin yak-analyzer duplication::tests -- --list | grep -q 'suffix_array.*: test$'`
Expected: exit 1: the module is not declared yet, so no test is listed.

- [ ] **Step 3: Declare the tests and order each round by counting sorts**

```rust edit path=src/duplication.rs
<<<<<<< find
//! BIG-4, TELL-6).

use std::collections::{BTreeSet, HashMap};
=======
//! BIG-4, TELL-6).

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashMap};
>>>>>>> replace
<<<<<<< find
/// The suffix array of a sequence: its places, sorted by what follows each, by prefix doubling.
fn suffixes(symbols: &[u64]) -> Vec<usize> {
=======
/// The suffix array of a sequence: its places, sorted by what follows each, by prefix doubling, each
/// round put in order by two counting sorts, by the rank of what follows a place and then by its own
/// (duplicates at fallow's time spec GRP-2).
fn suffixes(symbols: &[u64]) -> Vec<usize> {
>>>>>>> replace
<<<<<<< find
    let mut next = vec![0; count];
    let mut step = 1;

    loop {
        let key = |place: usize| (rank[place], rank.get(place + step).map_or(0, |after| after + 1));

        order.sort_unstable_by_key(|place| key(*place));
        next[order[0]] = 0;

        for pair in order.windows(2) {
            next[pair[1]] = next[pair[0]] + usize::from(key(pair[0]) != key(pair[1]));
        }
=======
    let places: Vec<usize> = (0..count).collect();
    let mut next = vec![0; count];
    let mut step = 1;

    loop {
        // What follows a place: one more than its rank, and 0 where nothing does, so below `count + 1`.
        let after = |place: usize| rank.get(place + step).map_or(0, |after| after + 1);
        let key = |place: usize| (rank[place], after(place));

        order = counted(&counted(&places, count + 1, after), count, |place| rank[place]);
        next[order[0]] = 0;

        for pair in order.windows(2) {
            next[pair[1]] = next[pair[0]] + usize::from(key(pair[0]) != key(pair[1]));
        }
>>>>>>> replace
<<<<<<< find
/// For each place of the suffix array, the length of the prefix it shares with the place before it; 0
/// for the first (Kasai's method).
=======
/// The places given, ordered by their keys, each below `keys`, places with the same key keeping their
/// order: a counting sort.
fn counted(places: &[usize], keys: usize, key: impl Fn(usize) -> usize) -> Vec<usize> {
    let mut starts = vec![0; keys];

    for &place in places {
        starts[key(place)] += 1;
    }

    let mut before = 0;

    for start in &mut starts {
        let here = *start;

        *start = before;
        before += here;
    }

    let mut sorted = vec![0; places.len()];

    for &place in places {
        let start = &mut starts[key(place)];

        sorted[*start] = place;
        *start += 1;
    }

    sorted
}

/// For each place of the suffix array, the length of the prefix it shares with the place before it; 0
/// for the first (Kasai's method).
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bin yak-analyzer duplication::tests`
Expected: `test duplication::tests::makes_the_suffix_array_a_comparison_sort_made ... ok`, 1 passed.

Run: `cargo test --release --locked --test duplication --test pieces --test templates --test style-blocks --test stylesheets --test unreported --test audit`
Expected: every test passes, their written-down outputs unchanged.

- [ ] **Step 5: Commit**

```bash
git add src/duplication.rs src/duplication/tests.rs
git commit -m "perf(duplication): build the suffix array with counting sorts"
```
Expected: one commit with the two files.

### Task 2: A digest's hash from its first bytes

**Implements:** GRP-2, GRP-3

**Test:** `cargo test --release --locked --bin yak-analyzer duplication::tests`

**Files:**
- Modify: `src/duplication.rs`
- Test: `src/duplication/tests.rs`

**Interfaces:**
- Consumes: `Text::of(files: &[(&str, &[List])], kind: ListKind) -> Text`, `forms::Item`, `forms::List`.
- Produces: `Digested`, a `Hasher` the forms' map in `Text::of` is built with.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/duplication/tests.rs
<<<<<<< find
use super::suffixes;
=======
use std::hash::{Hash, Hasher};

use super::{Digested, Text, suffixes};
use crate::forms::{DIGEST, Held, Item, List, ListKind};
>>>>>>> replace
<<<<<<< find
/// A sequence of the length given, of symbols below the alphabet's size, drawn from the seed given.
=======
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
>>>>>>> replace
<<<<<<< find
    for symbols in &sequences {
        assert_eq!(suffixes(symbols), doubled(symbols), "{} symbols", symbols.len());
    }
}
=======
    for symbols in &sequences {
        assert_eq!(suffixes(symbols), doubled(symbols), "{} symbols", symbols.len());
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
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --release --locked --bin yak-analyzer duplication::tests`
Expected: does not compile: no `Digested` in `duplication`.

- [ ] **Step 3: Hash the forms' digests by their first bytes**

```rust edit path=src/duplication.rs
<<<<<<< find
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
=======
use std::collections::{BTreeSet, HashMap};
use std::hash::{BuildHasherDefault, Hasher};
use std::path::Path;
>>>>>>> replace
<<<<<<< find
        let mut forms: HashMap<[u8; DIGEST], u64> = HashMap::new();
=======
        let mut forms: HashMap<[u8; DIGEST], u64, BuildHasherDefault<Digested>> = HashMap::default();
>>>>>>> replace
<<<<<<< find
/// The suffix array of a sequence: its places, sorted by what follows each, by prefix doubling, each
=======
/// Hashes a form's digest by its first eight bytes: they are a SHA-256 digest's, so already spread
/// evenly, and hashing all sixteen again is most of the time it takes to number the forms (duplicates at
/// fallow's time spec GRP-2).
#[derive(Default)]
struct Digested(u64);

impl Hasher for Digested {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut first = [0; 8];

        for (to, from) in first.iter_mut().zip(bytes) {
            *to = *from;
        }

        self.0 = u64::from_le_bytes(first);
    }

    /// The length a digest's bytes are written after, always the same, so it changes nothing.
    fn write_usize(&mut self, _: usize) {}
}

/// The suffix array of a sequence: its places, sorted by what follows each, by prefix doubling, each
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bin yak-analyzer duplication::tests`
Expected: 3 passed.

Run: `cargo test --release --locked --test duplication --test pieces --test templates --test style-blocks --test stylesheets --test unreported --test audit`
Expected: every test passes, their written-down outputs unchanged.

- [ ] **Step 5: Commit**

```bash
git add src/duplication.rs src/duplication/tests.rs
git commit -m "perf(duplication): number the forms with a cheaper hash"
```
Expected: one commit with the two files.

### Task 3: The list kinds found on threads

**Implements:** GRP-2, GRP-3

**Test:** `cargo test --release --locked --bin yak-analyzer duplication::tests`

**Files:**
- Modify: `src/duplication.rs`
- Test: `src/duplication/tests.rs`

**Interfaces:**
- Consumes: `scripts::ahead`, `scripts::taken`, `scripts::threads`, `Text::of`, `Text::repeats`,
  `Text::group`.
- Produces: `KINDS: [ListKind; 5]`; `found(files: &[(&str, &[List])], kind: ListKind, settings:
  &Settings, minimum: u64) -> Vec<Group>`; `each_kind(threads: usize, found: impl Fn(ListKind) ->
  Vec<Group> + Sync) -> Vec<Vec<Group>>`.

- [ ] **Step 1: Write the failing test**

```rust edit path=src/duplication/tests.rs
<<<<<<< find
use super::{Digested, Text, suffixes};
=======
use super::{Digested, KINDS, Settings, Text, each_kind, found, suffixes};
>>>>>>> replace
<<<<<<< find
#[test]
fn hashes_a_digest_by_its_first_eight_bytes() {
=======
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
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test --release --locked --bin yak-analyzer duplication::tests`
Expected: does not compile: no `KINDS`, `each_kind` or `found` in `duplication`.

- [ ] **Step 3: Find the kinds through the one helper**

```rust edit path=src/duplication.rs
<<<<<<< find
use std::hash::{BuildHasherDefault, Hasher};
use std::path::Path;
=======
use std::hash::{BuildHasherDefault, Hasher};
use std::path::Path;
use std::thread;
>>>>>>> replace
<<<<<<< find
use crate::reading::{self, Reading, Start};
use crate::stop::Stop;
=======
use crate::reading::{self, Reading, Start};
use crate::scripts;
use crate::stop::Stop;
>>>>>>> replace
<<<<<<< find
/// The fewest copies a group needs where no declaration says (spec TUNE-3).
const COPIES: u64 = 2;
=======
/// The fewest copies a group needs where no declaration says (spec TUNE-3).
const COPIES: u64 = 2;

/// The list kinds, in the order their groups are chosen: statements, then the four kinds of pieces
/// (inside statements spec NEST-1).
const KINDS: [ListKind; 5] = [
    ListKind::Statements,
    ListKind::Properties,
    ListKind::Children,
    ListKind::Rules,
    ListKind::Markup,
];
>>>>>>> replace
<<<<<<< find
    let found = |kind: ListKind| -> Vec<Group> {
        let text = Text::of(&files, kind);

        text.repeats()
            .into_iter()
            .filter_map(|(length, at)| text.group(length, at, settings, minimum))
            .collect()
    };
    let accepted: BTreeSet<&str> = settings
=======
    let count = scripts::threads(thread::available_parallelism(), KINDS.len());
    // Statements first, as `KINDS` orders them, then the pieces.
    let mut kinds = each_kind(count, |kind| found(&files, kind, settings, minimum)).into_iter();
    let accepted: BTreeSet<&str> = settings
>>>>>>> replace
<<<<<<< find
    let statements: Vec<(Group, String)> = kept(unreported.removed(widest(found(ListKind::Statements))));
=======
    let statements: Vec<(Group, String)> = kept(unreported.removed(widest(kinds.next().unwrap_or_default())));
>>>>>>> replace
<<<<<<< find
    let pieces: Vec<(Group, String)> = unreported
        .removed(widest(
            [
                found(ListKind::Properties),
                found(ListKind::Children),
                found(ListKind::Rules),
                found(ListKind::Markup),
            ]
            .concat(),
        ))
        .into_iter()
=======
    let pieces: Vec<(Group, String)> = unreported
        .removed(widest(kinds.flatten().collect()))
        .into_iter()
>>>>>>> replace
<<<<<<< find
/// The message of a group's finding: how many copies it has, of a run of what kind and how many pieces
=======
/// The groups each list kind's runs make, as large as they go, in `KINDS`' order, the kinds found on the
/// number of threads given through the helper every pass on threads runs through, each taken in its
/// turn, so a panic finding one is passed on when its turn comes (duplicates at fallow's time spec
/// GRP-2, THR-2).
fn each_kind(threads: usize, found: impl Fn(ListKind) -> Vec<Group> + Sync) -> Vec<Vec<Group>> {
    scripts::ahead(&KINDS, threads, |_| true, |kind| found(*kind))
        .into_iter()
        .zip(KINDS)
        .map(|(slot, kind)| scripts::taken(slot).unwrap_or_else(|| found(kind)))
        .collect()
}

/// The groups the runs of one list kind of the files make, each as large as it goes, with enough copies
/// and large enough (spec SAME-3, SAME-4, SIZE-2).
fn found(files: &[(&str, &[List])], kind: ListKind, settings: &Settings, minimum: u64) -> Vec<Group> {
    let text = Text::of(files, kind);

    text.repeats()
        .into_iter()
        .filter_map(|(length, at)| text.group(length, at, settings, minimum))
        .collect()
}

/// The message of a group's finding: how many copies it has, of a run of what kind and how many pieces
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --release --locked --bin yak-analyzer duplication::tests`
Expected: 4 passed.

Run: `cargo test --release --locked`
Expected: every test passes (the C# reader built first, as CONTRIBUTING.md says).

Run: `cargo clippy --release --all-targets --locked -- -D warnings`
Expected: no warning.

- [ ] **Step 5: Commit**

```bash
git add src/duplication.rs src/duplication/tests.rs
git commit -m "perf(duplication): find each list kind's groups on threads"
```
Expected: one commit with the two files.

### Task 4: The Linux check, split and timing

**Implements:** GRP-2, MEET-1, MEET-2, MEET-3, MEET-4, MEET-5, MEET-7

**Check:** On the owner's Linux machine, with a release build of this branch and one of `f85e12b`, as
plan 1's Task 4 did (its method and scripts in the item's report folder, `pace/`): (1) MEET-7:
`duplication` on each of the six roots prints the same `groups` and `settings` with both builds, and
notices that differ only by those ONLY-3 names; (2) GRP-2: a probe build of this branch times the
grouping step's parts on yakshaver as GRP-1's did, beside GRP-1's split; (3) MEET-1 and MEET-2: the pace
scripts time the `duplicates` tool beside fallow's `find_dupes` on the six roots, first call three times
from a fresh server and five warm calls, medians, a ratio between 1.0 and 1.2 retimed, and a warm median
where fallow is faster given its split from a probe build; (4) MEET-5: the same sitting times the tools
`audit` (with a base), `complexity`, `entry_points` and the explain tools with both builds, taking turns,
and no first-call or warm median is slower with this branch by more than a tenth after a retime, with
`links` timed on yakshaver's store hand-off file if one exists by then, and said not to exist if not;
(5) MEET-3: a root that misses the bar opens a follow-up item with its times and split. Every time,
split and judgment goes in `pr-2/judged-pace.md` in the item's report folder, never in the repository
(MEET-4).

**Files:** none in the repository.

**Interfaces:**
- Consumes: the release builds; the pace scripts and hand-off files in the item's report folder.
- Produces: `pr-2/judged-pace.md`, Linux sections.

### Task 5: The Windows check and timing

**Implements:** MEET-1, MEET-2, MEET-3, MEET-4, MEET-5, MEET-6, MEET-7, PR-2

**Check:** A package sent to the owner's Windows machine by Taildrop, as plan 1's Windows run was
(MEET-6): the source of this branch and of `f85e12b` to build there, the pace scripts and their Windows
settings, the six roots' hand-off files, and a file of instructions an agent there follows; it holds no
private repository. On Windows: (1) MEET-7 as on Linux; (2) MEET-1 and MEET-2: `duplicates` beside
`find_dupes` on the six roots, retimes as the bar says, and yakshaver's warm call, where fallow was faster
in plan 1's run (1.08), timed again and given its split from a probe build if fallow is still faster;
(3) MEET-5: the other tools with both builds, taking turns, with `entry_points`, which plan 1's second
Windows run saw slower by more than a tenth, retimed if it is again, and a fault fixed before the pull
request leaves draft if still slower; (4) MEET-3 for any root that misses. The results come back and go
in `pr-2/judged-pace-windows.md` in the item's report folder (MEET-4).

**Files:** none in the repository.

**Interfaces:**
- Consumes: the package; the roots and fallow already on the Windows machine.
- Produces: `pr-2/judged-pace-windows.md`.
