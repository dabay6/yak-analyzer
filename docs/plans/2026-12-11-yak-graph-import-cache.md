# Cache an import read's values by file and symbol in the built-in reader: implementation plan

**Goal:** the built-in reader works each symbol a read of an import lands on out once at each depth in a
run, so imports that read each other in a circle or converge in a chain end in milliseconds, with every
value it reports unchanged.

**Architecture:** `valued`, `known` and `values_of` in `src/readers/built_in.rs` become methods of a
`Follower`, built once in `facts` for the project's run, which holds the reading, the landing, the
constants and a `RefCell` map of what each target was found to be, keyed by its file, its dotted symbol
and its depth, as `Finder.values` in `src/strings.rs` caches within a file. `values_of` looks each target
up in it before working its strings out.

**Spec:** docs/specs/2026-12-11-yak-graph-import-cache-design.md

**Implements:** MEMO-1, MEMO-2, MEMO-3, MEMO-4, HANG-1, HANG-2, HANG-3, HANG-3a, HANG-4, HANG-5

## Global constraints

- Every value and fact the reader reports stays exactly what it is today, near the depth limit too
  (spec Goals, anti-goals).
- `DEPTH` stays 32, and `src/strings.rs` is unchanged (spec Non-goals).
- The cache lives for one run of the built-in reader, one project, with no settings and no eviction
  (MEMO-3, spec Non-goals).
- HANG-1's time limit is 10 seconds, `recv_timeout(Duration::from_secs(10))`.
- Every HANG test reads through `BuiltIn::read` and asserts reported values (HANG-5).

## The decisions this plan makes

1. **One task.** The tests and the cache are one change: HANG-1's tests fail on the time limit before
   it, and the guards (HANG-2, HANG-3, HANG-3a) pass before and after, so the task's recorded red run
   fails on HANG-1 alone, as the spec says.
2. **The holder is `Follower<'s, 'f>`,** with `reading`, `landing`, `constants` and `found`. The name
   `Valuer` was dropped: clippy's `similar_names` refuses a `valuer` beside the `values` in `file`.
3. **Each method takes its own lifetime `'t`, with `'s: 't`.** The free functions got a fresh lifetime at
   each call, because a symbol's strings are looked up in `Constants` by a name built for the read, which
   shortens the lifetime of the strings found. Methods tied to the struct's `'s` would not compile;
   `values_of` reads the landing at `'t` (`let landing: &Landing<'t> = self.landing;`), which the
   landing's covariance allows.
4. **The key is `(&'s str, String, usize)`:** the declaring file's path borrowed from the reading, which
   lives for the run, and the dotted symbol owned, since `values_of` builds it for each read anyway. A
   `HashMap`, as `Finder.values` is.
5. **The lookup and the insert take separate borrows,** with nothing borrowed while the strings are
   worked out, as `Finder::value` does (spec, Left to the builder).
6. **`file` takes the `Follower` in place of `constants`,** which only `valued` used; `reading` and
   `landing` stay its parameters for `targets` and `holders`.
7. **A target with no entry in `Constants` is not cached** (MEMO-2): `values_of` returns early for it
   before the cache is reached, as today.
8. **The expected values were read from today's code.** The guards' values come from running these
   tests on the branch as it is; HANG-1's from the cached code, with today's code failing the limit. With
   the depth left out of the key, HANG-3a's values for `b.ts`, `c.ts` and `e.ts` change; with the flag
   dropped on a hit, HANG-3's first value becomes `[Hole, Literal("/x/y")]`. Both were run in a scratch
   copy, so the guards are known to catch the two mistakes the anti-goals name.
9. **Three test helpers** in `src/readers/built_in/tests.rs`: `values`, a file's reported values;
   `read_in_time`, `read` on a spawned thread with owned scripts (spec, Left to the builder), none past
   10 seconds; `read_scripts`, `read` of scripts alone.

## Review focus

- **A read that lands in several files** (`export *` from two files): each target is cached on its own,
  and `values_of` still combines them as today. No new test writes it;
  `gives_a_read_the_branches_values_files_agree_on_in_any_order` pins it
  (HANG-4).
- **A read of an exported object's member** (`Uri.billing.run`): the key's symbol is the dotted name.
  `works_out_a_members_value_and_a_calls_argument_that_reads_it_through_imports` pins it (HANG-4).
- **A missing `Constants` entry inside a loop over several landing files** returns early with the
  running flag, as today: unchanged code, covered by the existing tests.
- **The `RefCell` borrow** in `found`: the `if let` holds the shared borrow only while it clones a hit;
  nothing in the reader's tests would show a `BorrowMutError` other than a panic, which every test that
  reads an import would hit.

### Task 1: Cache each target's values for the project's run

**Implements:** MEMO-1, MEMO-2, MEMO-3, MEMO-4, HANG-1, HANG-2, HANG-3, HANG-3a, HANG-4, HANG-5

**Test:** `cargo test --release --locked --bins -- readers::built_in::`

**Files:**
- Modify: `src/readers/built_in.rs`
- Modify: `src/readers/built_in/tests.rs`

**Interfaces:**
- Consumes: `read` and `Folder` in `src/readers/built_in/tests.rs`; `Facts`, `Value`, `Piece` in
  `src/facts.rs`; `Kind` in `src/files.rs`; `Landing::of` in `src/uses.rs`; `Text`, `Worked`,
  `Imported` in `src/strings.rs`.
- Produces: the private `Follower<'s, 'f>` with `valued`, `known`, `values_of` and `found`, and the type
  `Found<'s>`, in `src/readers/built_in.rs`; the free functions `valued`, `known` and `values_of` are
  gone; `file` takes `follower: &Follower<'s, '_>` in place of `constants`. No public item changes.

- [ ] **Step 1: Write the failing tests**

The helpers and the five tests (HANG-1, HANG-2, HANG-3, HANG-3a), after the file's last test:

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
    // Files that give the same values agree, whatever order their branches are in (yak-graph spec FACT-12).
    assert_eq!(
        pay.strings.iter().map(|used| &used.value).collect::<Vec<_>>(),
        [
            &Value::Constant("/api/a".to_owned()),
            &Value::Constant("/api/b".to_owned()),
        ]
    );
}
=======
    // Files that give the same values agree, whatever order their branches are in (yak-graph spec FACT-12).
    assert_eq!(
        pay.strings.iter().map(|used| &used.value).collect::<Vec<_>>(),
        [
            &Value::Constant("/api/a".to_owned()),
            &Value::Constant("/api/b".to_owned()),
        ]
    );
}

/// The values the strings of the file given are reported with, in the order they are reported.
fn values(facts: &Facts, path: &str) -> Vec<Value> {
    facts
        .files
        .iter()
        .find(|file| file.path == path)
        .expect("the file was read")
        .strings
        .iter()
        .map(|used| used.value.clone())
        .collect()
}

/// The facts of a project of the scripts given, read on a thread of its own, and none when the reading
/// takes more than ten seconds (spec HANG-1).
fn read_in_time(name: &'static str, scripts: Vec<(String, String)>) -> Option<Facts> {
    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let files: Vec<(&str, Kind, &str)> = scripts
            .iter()
            .map(|(path, content)| (path.as_str(), Kind::Script, content.as_str()))
            .collect();
        let _ = sender.send(read(name, &files));
    });

    match receiver.recv_timeout(std::time::Duration::from_secs(10)) {
        Ok(Outcome::Read(facts)) => Some(facts),
        Ok(outcome) => panic!("the project is read: {outcome:?}"),
        Err(_) => None,
    }
}

/// The facts of a project of the scripts given.
fn read_scripts(name: &str, scripts: &[(&str, &str)]) -> Facts {
    let files: Vec<(&str, Kind, &str)> = scripts
        .iter()
        .map(|(path, content)| (*path, Kind::Script, *content))
        .collect();
    let outcome = read(name, &files);
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };

    facts
}

#[test]
fn works_out_a_circle_of_imports_that_doubles_at_each_step_in_time() {
    let facts = read_in_time(
        "built-in-doubling-circle",
        vec![
            (
                "src/a.ts".to_owned(),
                "import { B } from './b';\nexport const A = `${B}${B}`;\n".to_owned(),
            ),
            (
                "src/b.ts".to_owned(),
                "import { A } from './a';\nexport const B = `${A}${A}`;\n".to_owned(),
            ),
        ],
    )
    .expect("the circle is worked out within ten seconds");

    // Each step doubles the holes until the value holds the most a value may (spec HANG-1).
    let holes = vec![Value::Template(vec![Piece::Hole; 65_536])];

    assert_eq!(values(&facts, "src/a.ts"), holes);
    assert_eq!(values(&facts, "src/b.ts"), holes);
}

#[test]
fn works_out_a_chain_of_imports_that_converges_at_each_step_in_time() {
    // Each of 32 files reads the next one's constant twice, and the last gives `x`.
    let scripts = (0..32)
        .map(|level| {
            let next = level + 1;
            let content = if level == 31 {
                "export const L31 = 'x';\n".to_owned()
            } else {
                format!(
                    "import {{ L{next} }} from './l{next}';\nexport const L{level} = `${{L{next}}}/${{L{next}}}`;\n"
                )
            };

            (format!("src/l{level}.ts"), content)
        })
        .collect();
    let facts = read_in_time("built-in-converging-chain", scripts).expect("the chain is worked out within ten seconds");

    // Each step doubles the value, which ends past the most a value may hold (spec HANG-1).
    assert_eq!(values(&facts, "src/l30.ts"), [Value::Constant("x/x".to_owned())]);
    assert_eq!(values(&facts, "src/l0.ts"), [Value::Unknown]);
}

#[test]
fn works_out_a_symbol_two_reads_meet_on_as_each_read_alone_would() {
    let facts = read_scripts(
        "built-in-diamond",
        &[
            (
                "src/d0.ts",
                "import { D1 } from './d1';\nexport const call = () => post(`${D1}/${D1}`);\n",
            ),
            (
                "src/d1.ts",
                "import { D2 } from './d2';\nexport const D1 = `${D2}/${D2}`;\n",
            ),
            (
                "src/d2.ts",
                "import { D3 } from './d3';\nexport const D2 = `${D3}-${D3}`;\n",
            ),
            ("src/d3.ts", "export const D3 = 'x';\n"),
        ],
    );

    // The same values before the cache and after it (spec HANG-2).
    assert_eq!(
        values(&facts, "src/d0.ts"),
        [Value::Constant("x-x/x-x/x-x/x-x".to_owned())]
    );
    assert_eq!(values(&facts, "src/d1.ts"), [Value::Constant("x-x/x-x".to_owned())]);
}

#[test]
fn keeps_a_conditional_a_second_read_meets_known_only_at_run_time_in_a_template() {
    let facts = read_scripts(
        "built-in-conditional-diamond",
        &[
            ("src/x.ts", "export const X = '/x';\n"),
            (
                "src/c.ts",
                "import { X } from './x';\nexport const C = Math.random() > 0.5 ? `${X}` : `${X}`;\n",
            ),
            (
                "src/use.ts",
                "import { C } from './c';\nexport const both = () => [post(`${C}${C}/y`), post(C)];\n",
            ),
        ],
    );

    // Both branches give `/x`, so only the conditional makes a part that reads it a hole, the second time
    // as the first; a read that is the whole string gives its one value (spec HANG-3).
    assert_eq!(
        values(&facts, "src/use.ts"),
        [
            Value::Template(vec![Piece::Hole, Piece::Hole, Piece::Literal("/y".to_owned())]),
            Value::Constant("/x".to_owned()),
        ]
    );
}

#[test]
fn cuts_a_circle_of_imports_off_by_how_deep_each_read_reaches_it() {
    let facts = read_scripts(
        "built-in-depth-circle",
        &[
            ("src/a.ts", "import { B } from './b';\nexport const A = `a${B}`;\n"),
            ("src/b.ts", "import { A } from './a';\nexport const B = `b${A}`;\n"),
            (
                "src/c.ts",
                "import { A } from './a';\nexport const ca = () => post(A);\n",
            ),
            (
                "src/d.ts",
                "import { D } from './e';\nexport const da = () => post(D);\n",
            ),
            ("src/e.ts", "import { A } from './a';\nexport const D = `e${A}`;\n"),
        ],
    );
    let cut = |text: &str| vec![Value::Template(vec![Piece::Literal(text.to_owned()), Piece::Hole])];

    // `c.ts` reaches `A` one import deep and `d.ts` two, so each is cut off at its own place (spec HANG-3a).
    assert_eq!(values(&facts, "src/a.ts"), cut("ababababababababababababababababa"));
    assert_eq!(values(&facts, "src/b.ts"), cut("babababababababababababababababab"));
    assert_eq!(values(&facts, "src/c.ts"), cut("abababababababababababababababab"));
    assert_eq!(values(&facts, "src/d.ts"), cut("eabababababababababababababababa"));
    assert_eq!(values(&facts, "src/e.ts"), cut("eabababababababababababababababab"));
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --bins -- readers::built_in::
```

Expected: FAIL after about 10 seconds. `works_out_a_circle_of_imports_that_doubles_at_each_step_in_time`
and `works_out_a_chain_of_imports_that_converges_at_each_step_in_time` fail on their time limit ("worked
out within ten seconds"). The three guards and every other reader test pass.

- [ ] **Step 3: Write the code**

The cache, the `Follower` built in `facts`, and `file` reading through it (MEMO-1 to MEMO-4):

```rust edit path=src/readers/built_in.rs
<<<<<<< find
use std::collections::{BTreeMap, BTreeSet};
=======
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
>>>>>>> replace
<<<<<<< find
type Constants<'s> = BTreeMap<(&'s str, &'s str), Vec<&'s Text>>;
=======
type Constants<'s> = BTreeMap<(&'s str, &'s str), Vec<&'s Text>>;

/// What a symbol a read of an import lands on was found to be, by the file that declares it, its name
/// there and the depth its strings were worked out at: its values, each once, and whether a string of it
/// is a branch of a conditional (spec MEMO-1).
type Found<'s> = HashMap<(&'s str, String, usize), (Vec<Value>, bool)>;
>>>>>>> replace
<<<<<<< find
    let constants = constants(reading);
    let files = reading
        .scripts
        .read
        .iter()
        .map(|(path, read)| file(reading, &landing, &constants, path, read))
        .collect();
=======
    let constants = constants(reading);
    // One for the whole project, so a symbol many files read is worked out once (spec MEMO-3).
    let follower = Follower {
        reading,
        landing: &landing,
        constants: &constants,
        found: RefCell::default(),
    };
    let files = reading
        .scripts
        .read
        .iter()
        .map(|(path, read)| file(reading, &landing, &follower, path, read))
        .collect();
>>>>>>> replace
<<<<<<< find
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
) -> File {
=======
    landing: &Landing<'s>,
    follower: &Follower<'s, '_>,
    path: &'s str,
    read: &'s Read,
) -> File {
>>>>>>> replace
<<<<<<< find
            let values = valued(reading, landing, constants, path, read, text, 0);
=======
            let values = follower.valued(path, read, text, 0);
>>>>>>> replace
<<<<<<< find
/// A string's values: as its file works it out, with each read of an import given the value the file the
/// import leads to gives it, followed no more than [`DEPTH`] imports deep (yak-graph spec FACT-10); a read
/// that is the whole string gives each of the values that file gives it, one for each branch of a
/// conditional (yak-graph spec FACT-12).
fn valued<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    text: &'s Text,
    depth: usize,
) -> Vec<Value> {
    match &text.imported {
        Some(Worked::Unknown(Some(imported))) if depth < DEPTH => {
            let (values, _) = values_of(reading, landing, constants, path, read, imported, depth);

            if values.is_empty() {
                vec![Value::Unknown]
            } else {
                values
            }
        }
        Some(worked) if depth < DEPTH => {
            vec![worked.settled(&mut |imported| known(reading, landing, constants, path, read, imported, depth))]
        }
        Some(worked) => vec![worked.settled(&mut |_| None)],
        None => vec![text.value.clone()],
    }
}

/// The value a read of an import stands for in a part of a template: the one value the symbol it lands on
/// is given, where that value is a constant or a template; nothing otherwise, as where the file that
/// declares it gives it none, or gives it a conditional, whatever its branches are (yak-graph spec FACT-12).
fn known<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    imported: &'s Imported,
    depth: usize,
) -> Option<Value> {
    match values_of(reading, landing, constants, path, read, imported, depth) {
        (values, false) => match values.as_slice() {
            [value @ (Value::Constant(_) | Value::Template(_))] => Some(value.clone()),
            _ => None,
        },
        (_, true) => None,
    }
}

/// The values a read of an import stands for: those the symbol it lands on is given in the file that
/// declares it, each once; where it lands in several files, the values they agree on, and none where they
/// differ; none where a file that declares it gives it none. With them, whether a file gives it a
/// conditional (yak-graph spec FACT-12).
fn values_of<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    imported: &'s Imported,
    depth: usize,
) -> (Vec<Value>, bool) {
    let Some(import) = read.imports.get(imported.import) else {
        return (Vec::new(), false);
    };
    let mut given: Vec<Vec<Value>> = Vec::new();
    let mut conditional = false;

    for (_, reached) in landing.of(path, imported.import, import, Some(&imported.name)) {
        for (file, export) in reached {
            let Some(export) = export else {
                return (Vec::new(), conditional);
            };
            // A file that only passes the name on gives it no value of its own.
            let Some((file, target)) = reading
                .scripts
                .read
                .get_key_value(&file)
                .filter(|(_, target)| target.exports.iter().any(|each| each.name == export))
            else {
                continue;
            };
            let symbol = std::iter::once(export)
                .chain(imported.members.iter().cloned())
                .collect::<Vec<_>>()
                .join(".");
            let Some(texts) = constants.get(&(file.as_str(), symbol.as_str())) else {
                return (Vec::new(), conditional);
            };
            let mut values = Vec::new();

            for text in texts {
                conditional |= text.branch;

                for value in valued(reading, landing, constants, file, target, text, depth + 1) {
                    if !values.contains(&value) {
                        values.push(value);
                    }
                }
            }

            // Files agree when they give the same values, whatever order their branches are in.
            if !given
                .iter()
                .any(|each| each.len() == values.len() && each.iter().all(|value| values.contains(value)))
            {
                given.push(values);
            }
        }
    }

    match given.as_slice() {
        [values] => (values.clone(), conditional),
        _ => (Vec::new(), conditional),
    }
}
=======
/// Works out the values of a project's strings that read imports, keeping what each symbol they land on
/// was found to be, so that a symbol read many times, from one file or many, is worked out once at each
/// depth (spec MEMO-1 to MEMO-4). Its methods each take the lifetime of the strings they are given, which
/// may be shorter than the project's, as a symbol's strings are found by a name built for the read.
struct Follower<'s, 'f> {
    /// The project's reading, whose files the reads land in.
    reading: &'s Reading,
    /// Where each read of an import lands.
    landing: &'f Landing<'s>,
    /// The strings that give each file's own symbols their values.
    constants: &'f Constants<'s>,
    /// What each symbol was found to be, filled as it is first worked out.
    found: RefCell<Found<'s>>,
}

impl<'s> Follower<'s, '_> {
    /// A string's values: as its file works it out, with each read of an import given the value the file
    /// the import leads to gives it, followed no more than [`DEPTH`] imports deep (yak-graph spec FACT-10);
    /// a read that is the whole string gives each of the values that file gives it, one for each branch of
    /// a conditional (yak-graph spec FACT-12).
    fn valued<'t>(&self, path: &'t str, read: &'t Read, text: &'t Text, depth: usize) -> Vec<Value>
    where
        's: 't,
    {
        match &text.imported {
            Some(Worked::Unknown(Some(imported))) if depth < DEPTH => {
                let (values, _) = self.values_of(path, read, imported, depth);

                if values.is_empty() {
                    vec![Value::Unknown]
                } else {
                    values
                }
            }
            Some(worked) if depth < DEPTH => {
                vec![worked.settled(&mut |imported| self.known(path, read, imported, depth))]
            }
            Some(worked) => vec![worked.settled(&mut |_| None)],
            None => vec![text.value.clone()],
        }
    }

    /// The value a read of an import stands for in a part of a template: the one value the symbol it lands
    /// on is given, where that value is a constant or a template; nothing otherwise, as where the file that
    /// declares it gives it none, or gives it a conditional, whatever its branches are (yak-graph spec
    /// FACT-12).
    fn known<'t>(&self, path: &'t str, read: &'t Read, imported: &'t Imported, depth: usize) -> Option<Value>
    where
        's: 't,
    {
        match self.values_of(path, read, imported, depth) {
            (values, false) => match values.as_slice() {
                [value @ (Value::Constant(_) | Value::Template(_))] => Some(value.clone()),
                _ => None,
            },
            (_, true) => None,
        }
    }

    /// The values a read of an import stands for: those the symbol it lands on is given in the file that
    /// declares it, each once; where it lands in several files, the values they agree on, and none where
    /// they differ; none where a file that declares it gives it none. With them, whether a file gives it a
    /// conditional (yak-graph spec FACT-12).
    fn values_of<'t>(&self, path: &'t str, read: &'t Read, imported: &'t Imported, depth: usize) -> (Vec<Value>, bool)
    where
        's: 't,
    {
        let Some(import) = read.imports.get(imported.import) else {
            return (Vec::new(), false);
        };
        let mut given: Vec<Vec<Value>> = Vec::new();
        let mut conditional = false;

        // Read at the read's lifetime, which may be shorter than the project's.
        let landing: &Landing<'t> = self.landing;

        for (_, reached) in landing.of(path, imported.import, import, Some(&imported.name)) {
            for (file, export) in reached {
                let Some(export) = export else {
                    return (Vec::new(), conditional);
                };
                // A file that only passes the name on gives it no value of its own.
                let Some((file, target)) = self
                    .reading
                    .scripts
                    .read
                    .get_key_value(&file)
                    .filter(|(_, target)| target.exports.iter().any(|each| each.name == export))
                else {
                    continue;
                };
                let symbol = std::iter::once(export)
                    .chain(imported.members.iter().cloned())
                    .collect::<Vec<_>>()
                    .join(".");
                let Some(texts) = self.constants.get(&(file.as_str(), symbol.as_str())) else {
                    return (Vec::new(), conditional);
                };
                let (values, branch) = self.found(file, &symbol, target, texts, depth + 1);

                conditional |= branch;

                // Files agree when they give the same values, whatever order their branches are in.
                if !given
                    .iter()
                    .any(|each| each.len() == values.len() && each.iter().all(|value| values.contains(value)))
                {
                    given.push(values);
                }
            }
        }

        match given.as_slice() {
            [values] => (values.clone(), conditional),
            _ => (Vec::new(), conditional),
        }
    }

    /// What a symbol is found to be from the strings its file gives it, worked out at the depth given: its
    /// values, each once, and whether a string of it is a branch of a conditional. It is worked out once
    /// for each depth: the borrow of what was found ends before the strings are worked out, since they may
    /// read more symbols (spec MEMO-1, MEMO-2, MEMO-4).
    fn found<'t>(
        &self,
        file: &'s str,
        symbol: &str,
        target: &'t Read,
        texts: &[&'t Text],
        depth: usize,
    ) -> (Vec<Value>, bool)
    where
        's: 't,
    {
        let key = (file, symbol.to_owned(), depth);

        if let Some(found) = self.found.borrow().get(&key) {
            return found.clone();
        }

        let mut values = Vec::new();
        let mut branch = false;

        for text in texts {
            branch |= text.branch;

            for value in self.valued(file, target, text, depth) {
                if !values.contains(&value) {
                    values.push(value);
                }
            }
        }

        self.found.borrow_mut().insert(key, (values.clone(), branch));

        (values, branch)
    }
}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --bins -- readers::built_in::
```

Expected: PASS, in well under a second: the five new tests and every existing reader test (HANG-4).

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked
git add -A && git commit -m "perf(yak-graph): work out each imported symbol once per run"
```

Expected: every gate passes, and one commit.
