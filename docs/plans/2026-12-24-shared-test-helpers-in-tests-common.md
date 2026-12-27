# Move the shared test helpers to tests/common: implementation plan

<!-- The blocks quote old spellings and made-up words they replace or name. cspell:ignore labelled honour normalised spelt Texter elsewise fooo nosuch feff jsons repositorys copys pnpms aspnets -->
<!-- cspell:ignore CPLX esbuild FIXT hexdigit modelcontextprotocol NVARCHAR PTEST reindented setuptools subpaths vitest -->

**Goal:** The helpers the Rust tests share sit in `tests/common/`, and every test file, the guide and the
guide's check name that folder. The older spelling errors in those test files are settled first.

**Architecture:** First a commit settles the spelling, by corrections, words added to the project's list and
ignore comments. After it, only paths and one module's name change. The four helper files move with their
content as it is, and each test file takes them in by the route it uses today.

**Spec:** docs/specs/2026-12-24-shared-test-helpers-in-tests-common-design.md

**Implements:** SPELL-1, SPELL-2, SPELL-3, SPELL-4, SPELL-5, MOVE-1, MOVE-2, MOVE-3, MOVE-4, DOC-1, SHIP-1

**No live check:** the change moves test code and corrects the guide, so the analyzer's own commands behave as
before and nothing can be seen working beyond the tests. Tasks 1 and 2 compare every test's name and result
before and after they change a file.

## Global constraints

- The four helper files move with their content unchanged (MOVE-1).
- The spelling commit renames eight tests and changes no other test's name or any result (SPELL-5).
- In the move's commit, only the `mod support;` and `use support::` lines and the
  `#[path]` lines of the test files change (MOVE-2).
- The move and the test files' edits are one commit (MOVE-3), and so are the guide and its check (DOC-1).
- No lint exception is added or changed.
- One pull request, with commit types that release nothing (SHIP-1).

## The decisions this plan makes

1. **Three commits:** `test` for the spelling, `refactor(tests)` for the move, the type the commit rule gives a
   move, and `docs` for the guide with its check. No type of these releases.
2. **Task 1's Test line is the spelling check** of every test file but `tests/life.rs`, which this work leaves to
   the queued spelling item. The task's whole test run is a step of its own.
3. **Task 2's Test line is the lint gate.** It compiles every test file, so a missed path fails it, and it also
   fails on a `dead_code` exception that no longer applies. The whole test run is a step of its own.
4. **The comparison is by test file.** Two test files may each have a test of the same name, so each result is
   saved with the test file it came from.

## Review focus

- A test lost in the move: Task 2 compares the names and results of every test before and after. No test can
  pin this, since it needs both states.
- An old path left in a file no build reads: Task 3's last steps search the repository for it.

### Task 1: The spelling in the test files

**Implements:** SPELL-1, SPELL-2, SPELL-3, SPELL-4, SPELL-5, SHIP-1

**Test:** `node_modules/.bin/cspell lint --no-progress --exclude tests/life.rs "tests/*.rs"`

**Files:**
- Modify: `.cspell/project-words.txt`
- Test: the 13 test files the blocks name; `duplication.rs` and `unreported.rs` need only the word list

**Interfaces:**
- Consumes: nothing from another task.
- Produces: the test files the next task edits, `target/results.sh`, which prints every test's result, and
  `target/results-spelled.txt`, what it prints after this task.

- [ ] **Step 1: Save what every test gives now**

```bash
dotnet test --solution readers/dotnet/Readers.slnx
cat > target/results.sh <<'EOF'
cargo test --release --locked --no-fail-fast 2>&1 | awk '
  $1 == "Running" { file = $2 ~ /^tests/ ? $2 : $3 }
  /^test / && !/^test result:/ { print file ": " $0 }' | sort
EOF
bash target/results.sh > target/results-before.txt
wc -l target/results-before.txt && grep -vcE ' (ok|ignored.*)$' target/results-before.txt
```
Expected: the readers' tests pass; then the number of tests, and 0 that neither passed nor were ignored.
Python 3.11 or later must be on the `PATH`.

- [ ] **Step 2: Correct the words, and name the made-up ones where they are used**

```rust edit path=tests/audit.rs
<<<<<<< find
//! their groups' copies (duplication spec DUP-1 to DUP-3, QUIET-1, QUIET-2, FRESH-1 to FRESH-4).
=======
//! their groups' copies (duplication spec DUP-1 to DUP-3, QUIET-1, QUIET-2, FRESH-1 to FRESH-4).

// cspell:ignore nosuch
>>>>>>> replace
<<<<<<< find
    // git 2.44 is the first to honour the switch that turns lazy fetching off (spec COMMIT-2, CMD-3
=======
    // git 2.44 is the first to honor the switch that turns lazy fetching off (spec COMMIT-2, CMD-3
>>>>>>> replace
<<<<<<< find
fn labelled(name: &str, label: &str) -> String {
=======
fn labeled(name: &str, label: &str) -> String {
>>>>>>> replace
<<<<<<< find
            ("src/label-1.ts", &labelled("l1", "first")),
            ("src/label-2.ts", &labelled("l2", "first")),
=======
            ("src/label-1.ts", &labeled("l1", "first")),
            ("src/label-2.ts", &labeled("l2", "first")),
>>>>>>> replace
<<<<<<< find
        .write("src/label-2.ts", &labelled("l2", "second"))
=======
        .write("src/label-2.ts", &labeled("l2", "second"))
>>>>>>> replace
<<<<<<< find
            ("src/short-1.ts", &labelled("h1", "same")),
            ("src/short-2.ts", &labelled("h2", "same")),
=======
            ("src/short-1.ts", &labeled("h1", "same")),
            ("src/short-2.ts", &labeled("h2", "same")),
>>>>>>> replace
<<<<<<< find
            &labelled("h1", "same").replace("console.log(\"same\", ", "console.log(\n    \"same\",\n    "),
=======
            &labeled("h1", "same").replace("console.log(\"same\", ", "console.log(\n    \"same\",\n    "),
>>>>>>> replace
<<<<<<< find
            &labelled("h2", "same").replace("console.log(\"same\", ", "console.log(\n    \"same\",\n    "),
=======
            &labeled("h2", "same").replace("console.log(\"same\", ", "console.log(\n    \"same\",\n    "),
>>>>>>> replace
```

```rust edit path=tests/complexity.rs
<<<<<<< find
//! FN-1 to FN-5, LIMIT-1, LIMIT-2, CPX-4, CPX-5, SOLO-1 to SOLO-4, CASE-1).
=======
//! FN-1 to FN-5, LIMIT-1, LIMIT-2, CPX-4, CPX-5, SOLO-1 to SOLO-4, CASE-1).

// cspell:ignore elsewise
>>>>>>> replace
<<<<<<< find
export function labelled(list) { outer: for (const x of list) { for (const y of x) { if (y) continue outer; break outer; } } }
=======
export function labeled(list) { outer: for (const x of list) { for (const y of x) { if (y) continue outer; break outer; } } }
>>>>>>> replace
<<<<<<< find
            ("labelled", 4, 8),
=======
            ("labeled", 4, 8),
>>>>>>> replace
```

```rust edit path=tests/entries.rs
<<<<<<< find
fn a_package_jsons_main_module_types_and_bin_name_entry_points_mapped_back_to_their_source() {
=======
fn the_main_module_types_and_bin_of_a_package_json_name_entry_points_mapped_back_to_their_source() {
>>>>>>> replace
```

```rust edit path=tests/file-list.rs
<<<<<<< find
//! FIX-1, FIX-6, FIX-7).
=======
//! FIX-1, FIX-6, FIX-7).

// cspell:ignore spelt
>>>>>>> replace
<<<<<<< find
fn does_not_start_a_program_the_repositorys_own_settings_name() {
=======
fn does_not_start_a_program_the_settings_of_the_repository_name() {
>>>>>>> replace
```

```rust edit path=tests/imports.rs
<<<<<<< find
//! USE-2, USE-2a, FIX-1, FIX-2; comparison spec DYN-1 to DYN-4).
=======
//! USE-2, USE-2a, FIX-1, FIX-2; comparison spec DYN-1 to DYN-4).

// cspell:ignore feff
>>>>>>> replace
```

```rust edit path=tests/packages.rs
<<<<<<< find
//! PACK-1 to PACK-6, RUN-4).
=======
//! PACK-1 to PACK-6, RUN-4).

// cspell:ignore feff
>>>>>>> replace
<<<<<<< find
fn reads_the_workspace_from_an_object_and_from_pnpms_list() {
=======
fn reads_the_workspace_from_an_object_and_from_the_list_of_pnpm() {
>>>>>>> replace
<<<<<<< find
fn reads_pnpms_list_within_its_bounds_and_its_values_as_typed() {
=======
fn reads_the_list_of_pnpm_within_its_bounds_and_its_values_as_typed() {
>>>>>>> replace
```

```rust edit path=tests/proof.rs
<<<<<<< find
fn a_controller_written_as_aspnets_own_template_writes_it_links_to_the_front_ends_calls() {
=======
fn a_controller_written_as_the_template_of_asp_net_writes_it_links_to_the_front_ends_calls() {
>>>>>>> replace
```

```rust edit path=tests/python-proof.rs
<<<<<<< find
//! built-in reader, and the answers `impact` and `links` give about them (yak-graph Python spec TST-2).
=======
//! built-in reader, and the answers `impact` and `links` give about them (yak-graph Python spec TST-2).

// cspell:ignore Texter
>>>>>>> replace
<<<<<<< find
    // `Acme_Catalog>=1` is `acme-catalog` once normalised, and `-r more/base.txt` is followed.
=======
    // `Acme_Catalog>=1` is `acme-catalog` once normalized, and `-r more/base.txt` is followed.
>>>>>>> replace
```

```rust edit path=tests/resolve.rs
<<<<<<< find
//! to MAP-4, LIST-5, LIST-8, PACK-3, PACK-5, PACK-6, FIX-2, FIX-3, FIX-4).
=======
//! to MAP-4, LIST-5, LIST-8, PACK-3, PACK-5, PACK-6, FIX-2, FIX-3, FIX-4).

// cspell:ignore fooo
>>>>>>> replace
```

```rust edit path=tests/serve.rs
<<<<<<< find
    // Where the file system ignores letter case, the same folder spelt otherwise.
=======
    // Where the file system ignores letter case, the same folder spelled otherwise.
>>>>>>> replace
```

```rust edit path=tests/store.rs
<<<<<<< find
fn a_project_below_its_repositorys_top_has_only_its_own_changes_not_committed() {
=======
fn a_project_below_the_top_of_its_repository_has_only_its_own_changes_not_committed() {
>>>>>>> replace
```

```rust edit path=tests/stylesheets.rs
<<<<<<< find
fn keeps_a_group_of_rules_accepted_when_a_copys_selectors_change() {
=======
fn keeps_a_group_of_rules_accepted_when_the_selectors_of_a_copy_change() {
>>>>>>> replace
```

```rust edit path=tests/templates.rs
<<<<<<< find
fn keeps_a_group_of_markup_accepted_when_a_copys_classes_change() {
=======
fn keeps_a_group_of_markup_accepted_when_the_classes_of_a_copy_change() {
>>>>>>> replace
```

- [ ] **Step 3: Run the spelling check to see it fail**

Run: `node_modules/.bin/cspell lint --no-progress --exclude tests/life.rs "tests/*.rs"`
Expected: FAIL, naming only words that are right as they are, such as `vitest`.

- [ ] **Step 4: Add those words to the project's list**

```text edit path=.cspell/project-words.txt
<<<<<<< find
clippy
=======
clippy
CPLX
>>>>>>> replace
<<<<<<< find
EDITMSG
=======
EDITMSG
esbuild
>>>>>>> replace
<<<<<<< find
filetime
=======
filetime
FIXT
>>>>>>> replace
<<<<<<< find
gitdir
=======
gitdir
hexdigit
>>>>>>> replace
<<<<<<< find
manylinux
=======
manylinux
modelcontextprotocol
>>>>>>> replace
<<<<<<< find
NTFS
=======
NTFS
NVARCHAR
>>>>>>> replace
<<<<<<< find
precompose
=======
precompose
PTEST
>>>>>>> replace
<<<<<<< find
reftable
=======
reftable
reindented
>>>>>>> replace
<<<<<<< find
serde
=======
serde
setuptools
>>>>>>> replace
<<<<<<< find
stylesheet
=======
stylesheet
subpaths
>>>>>>> replace
<<<<<<< find
usize
=======
usize
vitest
>>>>>>> replace
```

- [ ] **Step 5: Run the spelling check again, and compare every test's result**

```bash
node_modules/.bin/cspell lint --no-progress --exclude tests/life.rs "tests/*.rs"
bash target/results.sh > target/results-spelled.txt
diff target/results-before.txt target/results-spelled.txt
```
Expected: no spelling error; then eight tests removed and eight added, the renamed ones, each `ok`.

- [ ] **Step 6: Commit**

```bash
git add .cspell/project-words.txt tests
git commit -m "test: settle the spelling in the test files"
```
Expected: one commit of 14 files.

### Task 2: The helpers in their new folder

**Implements:** MOVE-1, MOVE-2, MOVE-3, MOVE-4, SHIP-1

**Test:** `cargo clippy --release --all-targets --locked -- -D warnings`

**Files:**
- Rename: `tests/support/mod.rs`, `project.rs`, `python.rs` and `store.rs` to `tests/common/`
- Modify: the 27 test files in `tests/` that take them in

**Interfaces:**
- Consumes: `target/results.sh` and `target/results-spelled.txt` from Task 1, and the test files as it left them.
- Produces: the module `common` with `document`, `folder`, `run` and `written`, as `support` had them. The
  modules `project`, `python` and `stores` keep their names and what they hold.

- [ ] **Step 1: Move the helpers and correct each test file**

```rust edit move from=tests/support/mod.rs path=tests/common/mod.rs
```

```rust edit move from=tests/support/project.rs path=tests/common/project.rs
```

```rust edit move from=tests/support/python.rs path=tests/common/python.rs
```

```rust edit move from=tests/support/store.rs path=tests/common/store.rs
```

```rust edit path=tests/audit.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/complexity.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/declarations.rs
<<<<<<< find
mod support;
=======
mod common;
>>>>>>> replace
<<<<<<< find
use support::{document, folder, run, written};
=======
use common::{document, folder, run, written};
>>>>>>> replace
```

```rust edit path=tests/duplication.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/entries.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/explain.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/file-list.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/hand-off-schema.rs
<<<<<<< find
mod support;
=======
mod common;
>>>>>>> replace
<<<<<<< find
use support::{document, folder, run, written};
=======
use common::{document, folder, run, written};
>>>>>>> replace
```

```rust edit path=tests/hand-off.rs
<<<<<<< find
mod support;
=======
mod common;
>>>>>>> replace
<<<<<<< find
use support::{document, folder, run, written};
=======
use common::{document, folder, run, written};
>>>>>>> replace
```

```rust edit path=tests/imports.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/markup-base.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/packages.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/pages.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/pieces.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/proof.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
<<<<<<< find
#[path = "support/store.rs"]
=======
#[path = "common/store.rs"]
>>>>>>> replace
```

```rust edit path=tests/python-proof.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
<<<<<<< find
#[path = "support/python.rs"]
=======
#[path = "common/python.rs"]
>>>>>>> replace
<<<<<<< find
#[path = "support/store.rs"]
=======
#[path = "common/store.rs"]
>>>>>>> replace
```

```rust edit path=tests/resolve.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/rules-base.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/serve.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/store.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
<<<<<<< find
#[path = "support/store.rs"]
=======
#[path = "common/store.rs"]
>>>>>>> replace
```

```rust edit path=tests/style-blocks.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/stylesheets.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/templates.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/timings.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/tsconfig.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/unreported.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

```rust edit path=tests/working-tree.rs
<<<<<<< find
#[path = "support/project.rs"]
=======
#[path = "common/project.rs"]
>>>>>>> replace
```

- [ ] **Step 2: Check the build and the lints**

Run: `cargo clippy --release --all-targets --locked -- -D warnings`
Expected: exit 0 with no warning.

- [ ] **Step 3: Compare every test's result**

```bash
bash target/results.sh | diff target/results-spelled.txt -
```
Expected: no output.

- [ ] **Step 4: Commit**

```bash
git add -A tests
git commit -m "refactor(tests): move the shared helpers to the common folder"
git show --stat --find-renames=100% HEAD
```
Expected: four renames at 100%, and the 27 edited test files.

### Task 3: The guide names the new folder

**Implements:** DOC-1, SHIP-1

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`
- Test: `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: `tests/common/project.rs`, where Task 2 put it.
- Produces: nothing another task uses.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
    '`tests/support/project.rs`',
=======
    '`tests/common/project.rs`',
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/contributing.test.mjs`
Expected: FAIL, one test, naming `tests/common/project.rs`.

- [ ] **Step 3: Correct the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
test. `tests/support/project.rs` holds the helpers:
=======
test. `tests/common/project.rs` holds the helpers:
>>>>>>> replace
```

- [ ] **Step 4: Run every gate, and look for the old folder's name**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
python3 -m unittest discover -s readers/python/tests -t readers/python
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git grep -nE 'tests/support|"support/|(mod|use) support\b' -- . ':!docs' ':!CHANGELOG.md'
```
Expected: the first four pass, and the last prints nothing. The two other gates, `dotnet test` and
`cargo test`, ran in Tasks 1 and 2, and nothing they read has changed since.

- [ ] **Step 5: Commit**

```bash
git add CONTRIBUTING.md scripts/contributing.test.mjs
git commit -m "docs: name the common folder of the shared test helpers"
```
Expected: one commit of these two files.
