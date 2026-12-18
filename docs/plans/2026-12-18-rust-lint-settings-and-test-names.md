# Rust lint settings and test file names: implementation plan

**Goal:** `Cargo.toml` and a new `clippy.toml` carry the lints `rust-tool-settings` asks for, and Cargo finds
every `tests/<name>.rs` by itself.

**Architecture:** Only settings, file names and the guide change; no line of Rust does.
`scripts/rust-settings.test.mjs`, which already reads `Cargo.toml` and `rustfmt.toml`, pins the new settings and
the test files' names, and `scripts/contributing.test.mjs` pins what the guide says of them.

**Spec:** docs/specs/2026-12-18-rust-lint-settings-and-test-names-design.md

**Implements:** LINT-1, LINT-2, LINT-3, LINT-4, NAME-1, NAME-2, NAME-3, NAME-4, DOC-1, DOC-2, SHIP-1

## Global constraints

- The lints tables and `clippy.toml` hold exactly the text of LINT-1 and LINT-2.
- No new `#[allow]` or `#[expect]` (LINT-3).
- A renamed file's content does not change, and the renames are in one commit with the removal of
  `autotests = false` and the `[[test]]` entries (NAME-1, NAME-2).
- Cargo finds the same 29 test targets, and runs the same tests, as before (NAME-3).
- One pull request, with commit types that release nothing (SHIP-1).

## The decisions this plan makes

1. **`main` is already in the branch.** It was last merged in on 2026-12-18 (`8f81763`), before this plan was
   approved, so the plan's edits match `main`'s files (NAME-4). Task 2 looks again before it renames.
2. **The renames and the list's removal are commands, not blocks.** A plan's blocks write files and cannot
   rename one, and the scratch copy that lints the blocks cannot build `tests/cli.test.rs` once the list is
   gone. So Task 2, Step 4 gives both as commands with their exact result. If yak's record shows those files
   as changes outside the plan, each gets the reason "Task 2, Step 4 of the plan".
3. **The test of the names is a script test.** It fails on a second dot in a test file's name, on
   `autotests = false` and on a `[[test]]` entry, so the hand-kept list cannot come back unnoticed.
4. **Each task is one commit, its part of the guide included:** `build(lints)` for the settings, and
   `refactor(tests)` for the names, the type the commit rule gives a rename. Neither type releases.

## Review focus

- A test lost in the rename: Task 2 compares the sorted list of targets, and of every test's name, before and
  after. No script test can pin this, since it needs both states.
- `unwrap()` in a shared helper under `tests/`: the spec's trial showed `clippy.toml` covers it, and the lint
  gate in Task 1 runs over `tests/`.
- A lint that fires on another platform only: CI's run on all five shows it.

### Task 1: The three lints and the clippy settings

**Implements:** LINT-1, LINT-2, LINT-3, LINT-4, DOC-1, SHIP-1

**Test:** `node --test scripts/rust-settings.test.mjs scripts/contributing.test.mjs`

**Files:**
- Create: `clippy.toml`
- Modify: `Cargo.toml`, `CONTRIBUTING.md`, `.cspell/project-words.txt`
- Test: `scripts/rust-settings.test.mjs`, `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: `ROOT` from `scripts/lib/run.mjs`, and `guide` in `scripts/contributing.test.mjs`.
- Produces: the lints tables and `clippy.toml`, which the lint gate reads.

- [ ] **Step 1: Write the failing tests**

The spelling check reads each file the plan changes, so the names `Cargo.toml` already uses go into the
project's word list first.

```text edit path=.cspell/project-words.txt
<<<<<<< find
autorelease
=======
autorelease
autotests
>>>>>>> replace
<<<<<<< find
dabay
=======
dabay
dirwalk
>>>>>>> replace
<<<<<<< find
fastapi
=======
fastapi
filetime
>>>>>>> replace
<<<<<<< find
lockfiles
=======
jsonschema
lockfiles
>>>>>>> replace
<<<<<<< find
sarif
=======
sarif
serde
>>>>>>> replace
```

```js edit path=scripts/rust-settings.test.mjs
<<<<<<< find
test("Cargo.toml turns on clippy's pedantic group and the compiler's missing_docs (spec LINT-1)", () => {
=======
test('Cargo.toml turns on the lints the Rust rules ask for (lint settings spec LINT-1)', () => {
>>>>>>> replace
<<<<<<< find
      '\n[lints.rust]\nmissing_docs = "warn"\n\n[lints.clippy]\npedantic = { level = "warn", priority = -1 }\n'
    )
  );
});
=======
      '\n[lints.rust]\nmissing_docs = "warn"\nunsafe_code = "deny"\n\n' +
        '[lints.clippy]\npedantic = { level = "warn", priority = -1 }\n' +
        'undocumented_unsafe_blocks = "warn"\nunwrap_used = "warn"\n'
    )
  );
});

test('clippy.toml lets test code unwrap, and sets nothing else (lint settings spec LINT-2)', () => {
  const settings = readFileSync(join(ROOT, 'clippy.toml'), 'utf8').replaceAll('\r\n', '\n');

  assert.equal(settings, 'allow-unwrap-in-tests = true\n');
});
>>>>>>> replace
```

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2)', () => {
=======
test('the guide names the lints set on their own, and what to write instead of unwrap (lint settings spec DOC-1)', () => {
  for (const said of [
    "the compiler's `unsafe_code`, at `deny`",
    "clippy's `unwrap_used` and\n`undocumented_unsafe_blocks`, at `warn`",
    '`clippy.toml` lets test code call `unwrap()`',
    '`expect()` with a message that says why the value is always there',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2)', () => {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `node --test scripts/rust-settings.test.mjs scripts/contributing.test.mjs`
Expected: FAIL, three tests: the lints tables lack the new lints, `clippy.toml` does not exist, and the guide
does not name the lints.

- [ ] **Step 3: Write the settings and the guide**

```toml edit path=Cargo.toml
<<<<<<< find
missing_docs = "warn"
=======
missing_docs = "warn"
unsafe_code = "deny"
>>>>>>> replace
<<<<<<< find
pedantic = { level = "warn", priority = -1 }
=======
pedantic = { level = "warn", priority = -1 }
undocumented_unsafe_blocks = "warn"
unwrap_used = "warn"
>>>>>>> replace
```

```toml path=clippy.toml
allow-unwrap-in-tests = true
```

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
A Rust update that brings new pedantic lints, such as Dependabot's `rust-toolchain` pull request,
=======
Three lints are set on their own: the compiler's `unsafe_code`, at `deny`, which fails every build and
not only the lint gate, and clippy's `unwrap_used` and
`undocumented_unsafe_blocks`, at `warn`. `clippy.toml` lets test code call `unwrap()`. Other code
returns an error where input, the file system or a caller can cause the missing value, and otherwise
calls `expect()` with a message that says why the value is always there. Code that truly needs
`unsafe` silences `unsafe_code` there, as above, and says in a `// SAFETY:` comment on each block why
it is sound.

A Rust update that brings new pedantic lints, such as Dependabot's `rust-toolchain` pull request,
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and the lint gate**

Run: `node --test scripts/rust-settings.test.mjs scripts/contributing.test.mjs`
Expected: PASS.

Run: `cargo clippy --release --all-targets --locked -- -D warnings`
Expected: exit 0 with no warning.

- [ ] **Step 5: Commit**

```bash
git add .cspell/project-words.txt Cargo.toml clippy.toml CONTRIBUTING.md scripts/rust-settings.test.mjs scripts/contributing.test.mjs
git commit -m "build(lints): deny unsafe code and warn on unwrap outside tests"
```
Expected: one commit of these six files.

### Task 2: Test files Cargo finds by itself

**Implements:** NAME-1, NAME-2, NAME-3, NAME-4, DOC-2, SHIP-1

**Test:** `node --test scripts/rust-settings.test.mjs scripts/contributing.test.mjs && cargo test --release --locked --test resolve`

**Files:**
- Modify: `Cargo.toml`, `CONTRIBUTING.md`
- Rename: the 16 `tests/<name>.test.rs` files to `tests/<name>.rs`
- Test: `scripts/rust-settings.test.mjs`, `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: the two script test files as Task 1 left them.
- Produces: test targets named by their files, so `--test <name>` works as before.

- [ ] **Step 1: Take in `main` if it moved, and record what Cargo finds now**

```bash
git fetch origin && git merge --no-edit origin/main
cargo metadata --no-deps --format-version 1 --locked | node -e 'const m = JSON.parse(require("node:fs").readFileSync(0, "utf8")); console.log(m.packages[0].targets.filter((t) => t.kind[0] === "test").map((t) => t.name).sort().join("\n"))' > target/targets-before.txt
cargo test --release --locked -- --list | grep ': test$' | sort > target/tests-before.txt
wc -l target/targets-before.txt target/tests-before.txt
```
Expected: "Already up to date.", or a merge, after which this plan is refreshed if an edit no longer matches;
29 targets, unless the merge brought or removed a test file.

- [ ] **Step 2: Write the failing tests**

```js edit path=scripts/rust-settings.test.mjs
<<<<<<< find
import { readFileSync } from 'node:fs';
=======
import { readdirSync, readFileSync } from 'node:fs';
>>>>>>> replace
<<<<<<< find
test('clippy.toml lets test code unwrap, and sets nothing else (lint settings spec LINT-2)', () => {
=======
test('Cargo finds every Rust test file by itself: no name has a second dot, and no list is kept (lint settings spec NAME-1, NAME-2)', () => {
  const manifest = readFileSync(join(ROOT, 'Cargo.toml'), 'utf8');
  const dotted = readdirSync(join(ROOT, 'tests')).filter((name) => /\..*\.rs$/u.test(name));

  assert.deepEqual(dotted, []);
  assert.doesNotMatch(manifest, /^autotests\b/mu);
  assert.doesNotMatch(manifest, /^\[\[test\]\]/mu);
});

test('clippy.toml lets test code unwrap, and sets nothing else (lint settings spec LINT-2)', () => {
>>>>>>> replace
```

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2)', () => {
=======
test('the guide says a new Rust test file needs no entry in Cargo.toml (lint settings spec DOC-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  assert.ok(text.includes('Cargo finds each `tests/<name>.rs` by itself'));
  assert.ok(text.includes('has no second dot'));
  assert.ok(!text.includes('`[[test]]`'));
});

test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2)', () => {
>>>>>>> replace
```

- [ ] **Step 3: Run the tests to see them fail**

Run: `node --test scripts/rust-settings.test.mjs scripts/contributing.test.mjs`
Expected: FAIL, two tests: one lists the 16 dotted names, the other misses the guide's sentence.

- [ ] **Step 4: Remove the list, rename the files, and correct the guide**

```bash
sed -i -e '/^autotests = false$/d' -e '/^\[\[test\]\]$/,/^$/d' Cargo.toml
for file in tests/*.test.rs; do git mv "$file" "${file%.test.rs}.rs"; done
git diff --stat Cargo.toml
git status --short
```
Expected: `Cargo.toml` loses 117 lines, the `autotests` line and 29 entries of four lines each, and gains
none; 16 renames.

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
Each test file is named in `Cargo.toml` with a `[[test]]` entry; a new file gets one. One file's
tests run with its name:
=======
Cargo finds each `tests/<name>.rs` by itself, so a new file needs no entry in `Cargo.toml`. Its name
has no second dot, since Cargo cannot build `tests/<name>.test.rs` without one. One file's tests run
with its name:
>>>>>>> replace
```

- [ ] **Step 5: Compare what Cargo finds, and run every test**

```bash
cargo metadata --no-deps --format-version 1 --locked | node -e 'const m = JSON.parse(require("node:fs").readFileSync(0, "utf8")); console.log(m.packages[0].targets.filter((t) => t.kind[0] === "test").map((t) => t.name).sort().join("\n"))' | diff target/targets-before.txt -
cargo test --release --locked -- --list | grep ': test$' | sort | diff target/tests-before.txt -
```
Expected: no output from either `diff`.

Run: `cargo clippy --release --all-targets --locked -- -D warnings`
Expected: exit 0 with no warning.

Run: `dotnet test --solution readers/dotnet/Readers.slnx`, then `cargo test --release --locked`
Expected: PASS, all of them. The first builds the C# reader that `proof` and `store` start; Python 3.11 or
later must be on the `PATH`.

Run: `node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add -A Cargo.toml CONTRIBUTING.md scripts/rust-settings.test.mjs scripts/contributing.test.mjs tests
git commit -m "refactor(tests): let cargo find the test files by itself"
git show --stat --find-renames=100% HEAD
```
Expected: 16 renames at 100%, and the four edited files.

### Task 3: Live check

**Implements:** LINT-1, LINT-2, NAME-2

**Check:** In a scratch copy of the branch, a person adds a file `tests/brand-new.rs` with one failing test and
does not touch `Cargo.toml`: `cargo test --release --locked --test brand-new` runs it and shows it failing. They
then add an `unwrap()` to a function in `src/`: the lint gate fails and names `unwrap_used` and the line. The
same `unwrap()` in the new test file brings no warning. Last, an `unsafe` block in `src/` stops even a plain
`cargo build --release --locked`, which names `unsafe_code`.
