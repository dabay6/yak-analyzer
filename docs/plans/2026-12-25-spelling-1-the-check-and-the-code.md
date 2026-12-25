# Check the spelling of every file, 1: the check and every file outside the specs and plans: implementation plan

<!-- The blocks quote the old spellings they replace. cspell:ignore spelt labelled cancelled normalised normalises normalising honoured honours initialised neighbours colour qzword -->

**Goal:** `npm run spell` checks every file git tracks, CI stops a merge on a refused word, and every file outside
the specs and plans passes it.

**Architecture:** The newer packages come first, then the check's settings and script, then the corrections it asks
for, then the CI step and the guide. The check is cspell with the shared package's British list, run on git's own
list of files. The step sits in the `Commit messages` job, which installs the packages and which `main` already
requires.

**Spec:** docs/specs/2026-12-24-spelling-of-every-file-design.md

**Implements:** PKG-1 to PKG-3, FILE-1 to FILE-5, WORD-1 to WORD-5, GATE-1, CI-1 to CI-3, GUIDE-1, GUIDE-2, DONE-1 to DONE-4

The spec's DOCS-1 to DOCS-5 and DONE-5 belong to the second pull request, which has a plan of its own.

## Global constraints

- `@dabay6/commit-config` 1.2.2, `cspell` 10.7.0 and `@commitlint/cli` 21.3.0, each pinned exactly (PKG-1).
- Only the wording of three messages changes in what the analyzer prints or sends (WORD-3, WORD-5).
- Each refused word is read before it is settled. None is added to a list in bulk (WORD-1).
- No approved spec or plan is edited in this pull request.
- `fix` is only for the three messages. Every other commit takes a type that releases nothing.
- Nothing committed names a machine, or a private repository other than yakshaver.

## The decisions this plan makes

1. **The script** pipes `git ls-files` into cspell, which npm runs the same way through `sh` and through Windows'
   `cmd`. `core.quotePath=false` keeps a file name with other letters readable to cspell. When git lists nothing,
   cspell finds no files and fails, so a broken list never passes.
2. **The two caps are lifted in `cspell.json`,** since cspell's command line has no option for them.
3. **Today's documents are left out by date:** the globs for November and for December 1 to 19, and the two of
   December 24 that are on `main`, by name. Every document dated later is checked, this plan and its spec among
   them. If another document reaches `main` before this pull request is built, its name joins them.
4. **Words:** 23 go in the project's list, since more than one file uses each or a commit message is likely to
   (`msvc`, `pypi`, `pytest`, `PYTHONPATH`). The rest go in a comment in the one file that uses them, and two in
   an `overrides` entry, for `LICENSE` and an npm fixture. `feff` joins the list, so two older comments that
   allowed it go.
5. **The documents' own list starts with two words,** `notarget` and `Remel`, which this plan quotes and no other
   checked file has without an entry of its own. The second pull request fills it.
6. **Every check step in CI has the same condition,** that the run was not canceled and the packages were
   installed. So all three run after a failure of another, and none runs after a failed `npm ci`.
7. **The test names in WORD-5's comparison** also differ for the tests of the `normalized` and `honors` names,
   which are corrected British spellings.

## Review focus

- A check that always passes, since its list of files is empty or its settings leave too much out. Task 2's tests
  pin what is left out. Task 5 compares what cspell reads with what git tracks, and plants three mistakes.
- A renamed name missed in one place. The compiler finds it in Rust. In the Python reader the 75 tests do, and
  Task 5 compares every test's result with the one before.
- CI's step passing where it should fail. No test here can show that, so the live check does.

### Task 1: The newer packages, and their pins

**Implements:** PKG-1, PKG-2, PKG-3, CI-3, GUIDE-2, DONE-4

**Test:** `node --test scripts/commit-hook.test.mjs scripts/dependabot.test.mjs`

**Files:** `package.json`, `package-lock.json` (written by npm), `.github/dependabot.yml`,
`scripts/commit-hook.test.mjs`, `scripts/dependabot.test.mjs`

**Interfaces:**
- Consumes: nothing from another task.
- Produces: cspell 10.7.0 and commit-config 1.2.2 in `node_modules/`, which every later task's check runs with.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/commit-hook.test.mjs
<<<<<<< find
test('the root package is private, pins each package exactly, and turns the hook on when installed (PIN-1, HOOK-3)', () => {
=======
test('the root package is private, pins each package exactly, and turns the hook on when installed (PIN-1, HOOK-3; spelling spec PKG-2)', () => {
>>>>>>> replace
<<<<<<< find
  assert.deepEqual(root.devDependencies, {
    '@commitlint/cli': '21.2.0',
    '@dabay6/commit-config': '1.0.0',
    cspell: '10.3.3',
    husky: '9.1.7',
  });
=======
  assert.deepEqual(Object.keys(root.devDependencies).sort(), [
    '@commitlint/cli',
    '@dabay6/commit-config',
    'cspell',
    'husky',
  ]);

  for (const [name, version] of Object.entries(root.devDependencies)) {
    assert.match(version, /^\d+\.\d+\.\d+$/u, name);
  }
>>>>>>> replace
```

```js edit path=scripts/dependabot.test.mjs
<<<<<<< find
  );
});

=======
  );
});

test('Dependabot proposes no new major version of cspell or commitlint (spelling spec PKG-3)', () => {
  const npm = read('.github/dependabot.yml').split('- package-ecosystem: npm\n')[1];

  assert.match(
    npm,
    /\n {4}ignore:\n {6}- dependency-name: "cspell"\n {8}update-types: \["version-update:semver-major"\]\n {6}- dependency-name: "@commitlint\/cli"\n {8}update-types: \["version-update:semver-major"\]\n/u,
  );
});

>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/commit-hook.test.mjs scripts/dependabot.test.mjs`
Expected: FAIL, one test, the one on Dependabot's major versions. The test on the pins passes already: it now
accepts any exact version, and Step 5 shows what it refuses.

- [ ] **Step 3: Move the pins, and tell Dependabot what to leave**

```json edit path=package.json
<<<<<<< find
    "@commitlint/cli": "21.2.0",
    "@dabay6/commit-config": "1.0.0",
    "cspell": "10.3.3",
=======
    "@commitlint/cli": "21.3.0",
    "@dabay6/commit-config": "1.2.2",
    "cspell": "10.7.0",
>>>>>>> replace
```

```yaml edit path=.github/dependabot.yml
<<<<<<< find
    # The root package holds the commit check alone, and commitlint's packages are released together
    # (commits spec PIN-3), so they move in one pull request.
=======
    # The root package holds the commit check and the spelling check, and commitlint's packages are released
    # together (commits spec PIN-3), so they move in one pull request.
>>>>>>> replace
<<<<<<< find
          - "*"
=======
          - "*"
    # `@dabay6/commit-config` names the major versions it works with, so a person moves these two to a new one
    # with the release of it that asks for them (spelling spec PKG-3).
    ignore:
      - dependency-name: "cspell"
        update-types: ["version-update:semver-major"]
      - dependency-name: "@commitlint/cli"
        update-types: ["version-update:semver-major"]
>>>>>>> replace
```

- [ ] **Step 4: Install them, and write the lockfile**

```bash
npm install
git diff --stat
npm run test:commits
```
Expected: `package-lock.json` changes and `package.json` holds only the three new versions; then 4 tests pass.

- [ ] **Step 5: See the pin test pass at another exact version, and fail at a range**

```bash
node --test scripts/commit-hook.test.mjs scripts/dependabot.test.mjs
copy=$(mktemp -d) && git ls-files -z package.json scripts .husky/commit-msg | xargs -0 cp --parents -t "$copy"
(cd "$copy" && sed -i 's/"cspell": "10.7.0"/"cspell": "10.6.0"/' package.json && node --test scripts/commit-hook.test.mjs | grep -E '^# (pass|fail)')
(cd "$copy" && sed -i 's/"1.2.2"/"^1.2.2"/' package.json && node --test scripts/commit-hook.test.mjs | grep -E '^# (pass|fail)')
rm -r "$copy"
```
Expected: every test passes; then 3 pass and 0 fail; then 2 pass and 1 fails (DONE-4).

- [ ] **Step 6: Commit**

```bash
git add package.json package-lock.json .github/dependabot.yml scripts/commit-hook.test.mjs scripts/dependabot.test.mjs
git commit -m "build: move the commit check to its newest packages"
```
Expected: one commit of 5 files.

### Task 2: The spelling check

**Implements:** FILE-1, FILE-2, FILE-3, FILE-4, FILE-5, WORD-1, WORD-4, GUIDE-2

**Test:** `node --test scripts/spelling.test.mjs`

**Files:** `package.json`, `cspell.json`, `.cspell/project-words.txt`, `.cspell/document-words.txt`,
`scripts/spelling.test.mjs`

**Interfaces:**
- Consumes: Task 1's packages.
- Produces: `npm run spell`, which Tasks 5 and 6 run, and the project's list with the words Tasks 4 and 5 leave to it.

- [ ] **Step 1: Write the failing test**

```js path=scripts/spelling.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

/**
 * Reads a JSON file of the repository's root, whose comments each have a line of their own.
 *
 * @param {string} name - The file's name.
 * @returns {Record<string, any>} What it holds.
 */
const read = (name) => JSON.parse(readFileSync(join(ROOT, name), 'utf8').replaceAll(/^\s*\/\/.*$/gmu, ''));

/** cspell's settings for this repository. */
const settings = read('cspell.json');

test("the spelling check reads git's own list of tracked files, and names every place (spelling spec FILE-1, FILE-2)", () => {
  assert.equal(
    read('package.json').scripts.spell,
    'git -c core.quotePath=false ls-files | cspell lint --no-progress --file-list stdin',
  );
  assert.ok(settings.maxDuplicateProblems >= 100_000);
  assert.ok(settings.maxNumberOfProblems >= 100_000);
});

test('the files left out of the check are the ones the spec names, and the documents older than the check (spelling spec FILE-3, FILE-4)', () => {
  const documents = settings.ignorePaths.filter((path) => path.startsWith('/docs/') && !path.startsWith('/docs/brand/'));

  assert.deepEqual(
    settings.ignorePaths.filter((path) => !documents.includes(path)),
    [
      '**/node_modules/**',
      '/target/**',
      '/dist/**',
      'package-lock.json',
      'Cargo.lock',
      '**/CHANGELOG.md',
      '/docs/brand/**',
      '/tests/hand-off/hand-off-1.schema.json',
      '/tests/sarif/sarif-schema-2.1.0.json',
      '.cspell/**',
      'cspell.json',
    ],
  );

  for (const path of documents) {
    assert.match(path, /^\/docs\/(?:\{plans,specs\}|plans|specs)\/2026-1[12]-/u);
  }
});

test("only the specs and plans use the documents' own word list, which commit messages are not checked against (spelling spec FILE-5)", () => {
  const using = settings.overrides.filter(({ dictionaries }) => dictionaries?.includes('yak-analyzer-documents'));

  assert.deepEqual(
    using.map(({ filename }) => filename),
    ['/docs/{plans,specs}/**'],
  );
  assert.deepEqual(settings.dictionaries, ['yak-analyzer']);
  assert.ok(settings.dictionaryDefinitions.some(({ path }) => path === './.cspell/document-words.txt'));
});
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/spelling.test.mjs`
Expected: FAIL, since `cspell.json` has comments, caps and entries it lacks today.

- [ ] **Step 3: Write the script, the settings and the lists**

```json edit path=package.json
<<<<<<< find
  "description": "The commit check's packages only: the analyzer, its launcher and its scripts need none.",
=======
  "description": "The packages of the commit check and the spelling check: the analyzer, its launcher and its scripts need none.",
>>>>>>> replace
<<<<<<< find
    "prepare": "husky",
=======
    "prepare": "husky",
    "spell": "git -c core.quotePath=false ls-files | cspell lint --no-progress --file-list stdin",
>>>>>>> replace
```

```json path=cspell.json
{
  "$schema": "https://raw.githubusercontent.com/streetsidesoftware/cspell/main/cspell.schema.json",
  "version": "0.2",
  "import": ["@dabay6/commit-config/cspell-base.json"],
  // Every place is named, not cspell's first five of a word and first hundred of a file (spelling spec FILE-1).
  "maxDuplicateProblems": 100000,
  "maxNumberOfProblems": 100000,
  "dictionaries": ["yak-analyzer"],
  "dictionaryDefinitions": [
    {
      "name": "yak-analyzer",
      "path": "./.cspell/project-words.txt",
      "addWords": true
    },
    {
      "name": "yak-analyzer-documents",
      "path": "./.cspell/document-words.txt"
    }
  ],
  "ignorePaths": [
    // Folders git does not track.
    "**/node_modules/**",
    "/target/**",
    "/dist/**",
    // Written by tools.
    "package-lock.json",
    "Cargo.lock",
    "**/CHANGELOG.md",
    // Copied from elsewhere, and corrected only there.
    "/docs/brand/**",
    "/tests/hand-off/hand-off-1.schema.json",
    "/tests/sarif/sarif-schema-2.1.0.json",
    // The allowed words themselves.
    ".cspell/**",
    "cspell.json",
    // The specs and plans written before the check. The pull request that corrects them removes these entries
    // (spelling spec FILE-4, DOCS-5).
    "/docs/{plans,specs}/2026-11-*.md",
    "/docs/{plans,specs}/2026-12-0*.md",
    "/docs/{plans,specs}/2026-12-1*.md",
    "/docs/plans/2026-12-24-shared-test-helpers-in-tests-common.md",
    "/docs/specs/2026-12-24-shared-test-helpers-in-tests-common-design.md"
  ],
  // Names that rmcp and GitHub control.
  "ignoreRegExpList": ["/\\b(is_)?cancelled\\(\\)/g"],
  "overrides": [
    {
      // The documents quote code of every language here, and name crates no other file does.
      "filename": "/docs/{plans,specs}/**",
      "dictionaries": ["bash", "csharp", "css", "html", "node", "npm", "python", "rust", "sql", "typescript", "yak-analyzer-documents"]
    },
    {
      "filename": "/LICENSE",
      "words": ["Remel"]
    },
    {
      "filename": "/scripts/fixtures/npm-etarget.json",
      "words": ["notarget"]
    }
  ]
}
```

```text edit path=.cspell/project-words.txt
<<<<<<< find
autorelease
=======
asname
autorelease
>>>>>>> replace
<<<<<<< find
dabay
=======
dabay
Deque
>>>>>>> replace
<<<<<<< find
EDITMSG
=======
EDITMSG
elts
>>>>>>> replace
<<<<<<< find
ETARGET
fastapi
=======
ETARGET
executesql
fastapi
feff
>>>>>>> replace
<<<<<<< find
FIXT
=======
FIXT
fract
>>>>>>> replace
<<<<<<< find
hexdigit
=======
hexdigit
hostless
>>>>>>> replace
<<<<<<< find
jsonschema
=======
jsonschema
kwonlyargs
libc
>>>>>>> replace
<<<<<<< find
modelcontextprotocol
=======
modelcontextprotocol
msvc
>>>>>>> replace
<<<<<<< find
onbranch
=======
onbranch
oneshot
>>>>>>> replace
<<<<<<< find
pathspec
=======
pathspec
peekable
posonlyargs
>>>>>>> replace
<<<<<<< find
PTEST
pypa
pyproject
=======
PTEST
pycache
pypa
pypi
pyproject
pytest
PYTHONPATH
quasis
>>>>>>> replace
<<<<<<< find
rela
=======
rela
replacen
>>>>>>> replace
<<<<<<< find
rmcp
=======
rmcp
rposition
>>>>>>> replace
<<<<<<< find
unguessed
=======
unguessed
unsubscripted
>>>>>>> replace
<<<<<<< find
usize
=======
usize
vararg
>>>>>>> replace
<<<<<<< find
worktreeconfig
=======
worktreeconfig
xunit
>>>>>>> replace
```

```text path=.cspell/document-words.txt
# Correct words only the specs and plans use, one on a line (spelling spec FILE-5).
notarget
Remel
```

- [ ] **Step 4: Run the test, and the check**

```bash
node --test scripts/spelling.test.mjs
git add -A . && npm run spell
```
Expected: 3 tests pass. The check fails, naming only files under `src/`, `tests/`, `readers/`, `scripts/` and
`.cargo/`, which Tasks 3 to 5 settle.

- [ ] **Step 5: Commit**

```bash
git add package.json cspell.json .cspell scripts/spelling.test.mjs
git commit -m "build: add a spelling check of every file git tracks"
```
Expected: one commit of 5 files.

### Task 3: The three messages

**Implements:** WORD-3

**Test:** `cargo test --release --locked --bin yak-analyzer hand_off::store`

**Files:** `src/files.rs`, `src/hand_off/store.rs`, `src/serve.rs`, `src/hand_off/store/tests.rs`,
`tests/file-list.rs`

**Interfaces:**
- Consumes: nothing from another task.
- Produces: `target/results.sh`, which prints every test's result, and `target/results-before.txt`, which Task 5
  compares with.

- [ ] **Step 1: Save what every test gives now,** before `plan_apply` writes this task's tests

```bash
mkdir -p target
cat > target/results.sh <<'EOF'
# Prints every test's result, one on a line, named by its suite: `bash target/results.sh > <file>`.
out=$(mktemp -d)
dotnet test --solution readers/dotnet/Readers.slnx --output Detailed 2>&1 |
  sed -nE 's/^ *(passed|failed|skipped) ([^(]+) \(.*/dotnet: \2 ... \1/p' > "$out/dotnet"
cargo test --release --locked --no-fail-fast 2>&1 | awk '
  $1 == "Running" { file = $2 ~ /^tests/ ? $2 : $3 }
  /^test / && !/^test result:/ { print file ": " $0 }' > "$out/cargo" &
python3 -m unittest discover -v -s readers/python/tests -t readers/python 2>&1 |
  sed -nE 's/^(test_.* \.\.\. .*)$/python: \1/p' > "$out/python" &
node --test --test-reporter=tap "npm/**/*.test.mjs" "scripts/**/*.test.mjs" 2>&1 |
  sed -nE 's/^(ok|not ok) [0-9]+ - (.*)$/node: \2 ... \1/p' > "$out/node" &
wait
wc -l "$out"/* >&2
sort "$out"/*
rm -r "$out"
EOF
bash target/results.sh > target/results-before.txt
grep -vcE ' (ok|passed|ignored.*)$' target/results-before.txt
```
Expected: the number of results of each suite, then 0 that neither passed nor were ignored. Python 3.11 or later
must be on the `PATH`.

- [ ] **Step 2: Write the failing test**

```rust edit path=src/hand_off/store/tests.rs
<<<<<<< find
            |handed| handed["projects"][0]["id"] = json!("acme"),
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled \
=======
            |handed| handed["projects"][0]["id"] = json!("acme"),
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labeled \
>>>>>>> replace
<<<<<<< find
            |handed| handed["projects"][0]["id"] = json!("acme/api#"),
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled \
=======
            |handed| handed["projects"][0]["id"] = json!("acme/api#"),
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labeled \
>>>>>>> replace
```

```rust edit path=tests/file-list.rs
<<<<<<< find
//! FIX-1, FIX-6, FIX-7).

// cspell:ignore spelt
=======
//! FIX-1, FIX-6, FIX-7).
>>>>>>> replace
<<<<<<< find
                "yak-analyzer: the root {} is spelt `apps/web` on disk, and git holds the files under it as \
=======
                "yak-analyzer: the root {} is spelled `apps/web` on disk, and git holds the files under it as \
>>>>>>> replace
```

- [ ] **Step 3: Run it to see it fail**

Run: `cargo test --release --locked --bin yak-analyzer hand_off::store`
Expected: FAIL, one test, on the message for a project's `id`. The message in `tests/file-list.rs` is compared only
on a disk that takes two letter cases as one name, as on macOS and Windows, so CI's jobs there run it. No test
compares the message in `src/serve.rs`.

- [ ] **Step 4: Correct the messages**

```rust edit path=src/files.rs
<<<<<<< find
/// The stop for a root spelt on disk otherwise than git holds the files under it (spec LIST-11).
=======
/// The stop for a root spelled on disk otherwise than git holds the files under it (spec LIST-11).
>>>>>>> replace
<<<<<<< find
        "the root {} is spelt `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
=======
        "the root {} is spelled `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
>>>>>>> replace
```

```rust edit path=src/hand_off/store.rs
<<<<<<< find
    /// `<owner>/<repository>`, with `#<label>` after it for a labelled checkout.
=======
    /// `<owner>/<repository>`, with `#<label>` after it for a labeled checkout.
>>>>>>> replace
<<<<<<< find
                "`id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled checkout, and \
=======
                "`id` must be `<owner>/<repository>`, with `#<label>` after it for a labeled checkout, and \
>>>>>>> replace
<<<<<<< find
/// Whether text is a project's id: `<owner>/<repository>`, with `#<label>` after it for a labelled
=======
/// Whether text is a project's id: `<owner>/<repository>`, with `#<label>` after it for a labeled
>>>>>>> replace
```

```rust edit path=src/serve.rs
<<<<<<< find
            .unwrap_or_else(|_| refusal("the call was cancelled, or the server is ending"))
=======
            .unwrap_or_else(|_| refusal("the call was canceled, or the server is ending"))
>>>>>>> replace
```

- [ ] **Step 5: Run the tests to see them pass**

```bash
cargo test --release --locked --bin yak-analyzer hand_off::store
cargo test --release --locked --test file-list
```
Expected: PASS, every test of both.

- [ ] **Step 6: Commit**

```bash
git add src/files.rs src/hand_off/store.rs src/hand_off/store/tests.rs src/serve.rs tests/file-list.rs
git commit -m "fix: write three messages in American spelling"
```
Expected: one commit of 5 files.

### Task 4: The Rust code

**Implements:** WORD-1, WORD-2, WORD-4

**Test:** `git ls-files src tests | node_modules/.bin/cspell lint --no-progress --file-list stdin`

**Files:** `src/audit.rs`, `src/duplication.rs`, `src/files.rs`, `src/findings.rs`, `src/git.rs`, `src/glob.rs`, `src/impact/question/tests.rs`, `src/impact/tests.rs`, `src/inherit.rs`, `src/linking/json/tests.rs`, `src/linking/packages.rs`, `src/linking/packages/tests.rs`, `src/linking/routes.rs`, `src/pages.rs`, `src/readers/built_in/tests.rs`, `src/readers/external.rs`, `src/resolve.rs`, `src/serve.rs`, `src/serve/worker.rs`, `src/serve/worker/tests.rs`, `tests/imports.rs`, `tests/life.rs`, `tests/packages.rs`

**Interfaces:**
- Consumes: Task 2's settings and list, and Task 3's text of `src/files.rs` and `src/serve.rs`.
- Produces: `Job::canceled` in `src/serve/worker.rs`, which `src/serve.rs` fills, and `normalized` in
  `src/linking/packages.rs`, used only there.

- [ ] **Step 1: Run the check to see it fail**

Run: `git ls-files src tests | node_modules/.bin/cspell lint --no-progress --file-list stdin`
Expected: FAIL, naming British spellings and words that only one file uses.

- [ ] **Step 2: Correct the spellings, and name the words where they are used**

```rust edit path=src/audit.rs
<<<<<<< find
//! The run names the tool and lists its rules, the findings and the notices.
=======
//! The run names the tool and lists its rules, the findings and the notices.

// cspell:ignore SRCROOT
>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
//! BIG-4, TELL-6).
=======
//! BIG-4, TELL-6).

// cspell:ignore Abouelhoda Kurtz Ohlebusch
>>>>>>> replace
```

```rust edit path=src/files.rs
<<<<<<< find
//! that git does not ignore (spec LIST-1 to LIST-4, LIST-6, LIST-7, LIST-10, LIST-11).
=======
//! that git does not ignore (spec LIST-1 to LIST-4, LIST-6, LIST-7, LIST-10, LIST-11).

// cspell:ignore icase
>>>>>>> replace
<<<<<<< find
/// neighbours (spec LIST-10).
=======
/// neighbors (spec LIST-10).
>>>>>>> replace
```

```rust edit path=src/findings.rs
<<<<<<< find
//! KIND-5, ENTRY-8 to ENTRY-10, REPORT-2, REPORT-3; duplication spec DUP-1, DUP-2).
=======
//! KIND-5, ENTRY-8 to ENTRY-10, REPORT-2, REPORT-3; duplication spec DUP-1, DUP-2).

// cspell:ignore Tarjan's
>>>>>>> replace
```

```rust edit path=src/git.rs
<<<<<<< find
//! point git at another repository.
=======
//! point git at another repository.

// cspell:ignore rsplitn
>>>>>>> replace
```

```rust edit path=src/glob.rs
<<<<<<< find
//! folder, written with forward slashes, with exact letter case.
=======
//! folder, written with forward slashes, with exact letter case.

// cspell:ignore myfixtures srcx axxb oddn
>>>>>>> replace
```

```rust edit path=src/impact/question/tests.rs
<<<<<<< find
//! What a question changes, and the questions refused (yak-graph spec IMP-1, IMP-2).
=======
//! What a question changes, and the questions refused (yak-graph spec IMP-1, IMP-2).

// cspell:ignore tems
>>>>>>> replace
```

```rust edit path=src/impact/tests.rs
<<<<<<< find
//! PROOF-6).
=======
//! PROOF-6).

// cspell:ignore destructures
>>>>>>> replace
```

```rust edit path=src/inherit.rs
<<<<<<< find
//! NEW-5); a duplication finding by its group's copies there (duplication spec FRESH-1 to FRESH-4).
=======
//! NEW-5); a duplication finding by its group's copies there (duplication spec FRESH-1 to FRESH-4).

// cspell:ignore uncompared
>>>>>>> replace
```

```rust edit path=src/linking/json/tests.rs
<<<<<<< find
//! (yak-graph spec CMD-1, CMD-2, CMD-4).
=======
//! (yak-graph spec CMD-1, CMD-2, CMD-4).

// cspell:ignore getitem
>>>>>>> replace
```

```rust edit path=src/linking/packages.rs
<<<<<<< find
//! own reference is the link (yak-graph spec LINK-1).
=======
//! own reference is the link (yak-graph spec LINK-1).

// cspell:ignore rfind
>>>>>>> replace
<<<<<<< find
/// Whether two package names are one, as the ecosystem compares them: Python's as PEP 503 normalises them
=======
/// Whether two package names are one, as the ecosystem compares them: Python's as PEP 503 normalizes them
>>>>>>> replace
<<<<<<< find
        Ecosystem::Python => normalised(one) == normalised(other),
=======
        Ecosystem::Python => normalized(one) == normalized(other),
>>>>>>> replace
<<<<<<< find
/// A Python package's name as PEP 503 normalises it: in lower case, with each run of `-`, `_` and `.` as one
=======
/// A Python package's name as PEP 503 normalizes it: in lower case, with each run of `-`, `_` and `.` as one
>>>>>>> replace
<<<<<<< find
fn normalised(name: &str) -> String {
=======
fn normalized(name: &str) -> String {
>>>>>>> replace
```

```rust edit path=src/linking/packages/tests.rs
<<<<<<< find
fn links_a_python_dependency_to_its_publisher_by_the_name_pep_503_normalises() {
=======
fn links_a_python_dependency_to_its_publisher_by_the_name_pep_503_normalizes() {
>>>>>>> replace
```

```rust edit path=src/linking/routes.rs
<<<<<<< find
//! receiver, the symbol they are in and the line, which a reader gives as the call's own.
=======
//! receiver, the symbol they are in and the line, which a reader gives as the call's own.

// cspell:ignore unrooted
>>>>>>> replace
```

```rust edit path=src/pages.rs
<<<<<<< find
//! and the scripts it finds are parsed as any script is.
=======
//! and the scripts it finds are parsed as any script is.

// cspell:ignore noembed noframes noscript
>>>>>>> replace
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
//! READ-3, FACT-1 to FACT-6).
=======
//! READ-3, FACT-1 to FACT-6).

// cspell:ignore ababababababababababababababababa babababababababababababababababab abababababababababababababababab eabababababababababababababababa eabababababababababababababababab
>>>>>>> replace
```

```rust edit path=src/readers/external.rs
<<<<<<< find
//! answer skips only the project it was reading.
=======
//! answer skips only the project it was reading.

// cspell:ignore Condvar
>>>>>>> replace
```

```rust edit path=src/resolve.rs
<<<<<<< find
//! one.
=======
//! one.

// cspell:ignore dgram wasi
>>>>>>> replace
```

```rust edit path=src/serve.rs
<<<<<<< find
        let cancelled = context.ct.clone();
=======
        let canceled = context.ct.clone();
>>>>>>> replace
<<<<<<< find
            cancelled: Box::new(move || cancelled.is_cancelled()),
=======
            canceled: Box::new(move || canceled.is_cancelled()),
>>>>>>> replace
<<<<<<< find
        // A call skipped as cancelled, or dropped as the server ends, has no answer to send.
=======
        // A call skipped as canceled, or dropped as the server ends, has no answer to send.
>>>>>>> replace
```

```rust edit path=src/serve/worker.rs
<<<<<<< find
    /// Whether the host has cancelled the call (spec SRV-6).
    pub cancelled: Box<dyn Fn() -> bool + Send>,
=======
    /// Whether the host has canceled the call (spec SRV-6).
    pub canceled: Box<dyn Fn() -> bool + Send>,
>>>>>>> replace
<<<<<<< find
/// waiting is dropped. A call the host cancelled before its turn is dropped too. A call that runs over
=======
/// waiting is dropped. A call the host canceled before its turn is dropped too. A call that runs over
>>>>>>> replace
<<<<<<< find
        if closing.load(Ordering::SeqCst) || (job.cancelled)() {
=======
        if closing.load(Ordering::SeqCst) || (job.canceled)() {
>>>>>>> replace
<<<<<<< find
        // A cancelled call's answer is dropped by the protocol's side; the next call starts either way.
=======
        // A canceled call's answer is dropped by the protocol's side; the next call starts either way.
>>>>>>> replace
```

```rust edit path=src/serve/worker/tests.rs
<<<<<<< find
//! How the worker takes calls: one at a time in their order, a cancelled one dropped, a fault answered,
=======
//! How the worker takes calls: one at a time in their order, a canceled one dropped, a fault answered,
>>>>>>> replace
<<<<<<< find
/// A job that runs the call given, cancelled when `cancelled` is, and the answer's receiver.
=======
/// A job that runs the call given, canceled when `canceled` is, and the answer's receiver.
>>>>>>> replace
<<<<<<< find
    cancelled: bool,
=======
    canceled: bool,
>>>>>>> replace
<<<<<<< find
            cancelled: Box::new(move || cancelled),
=======
            canceled: Box::new(move || canceled),
>>>>>>> replace
<<<<<<< find
fn runs_the_calls_one_at_a_time_in_their_order_and_drops_a_cancelled_one() {
=======
fn runs_the_calls_one_at_a_time_in_their_order_and_drops_a_canceled_one() {
>>>>>>> replace
<<<<<<< find
    for (index, cancelled) in [(0, false), (1, true), (2, false)] {
=======
    for (index, canceled) in [(0, false), (1, true), (2, false)] {
>>>>>>> replace
<<<<<<< find
            cancelled,
=======
            canceled,
>>>>>>> replace
```

```rust edit path=tests/imports.rs
<<<<<<< find
//! USE-2, USE-2a, FIX-1, FIX-2; comparison spec DYN-1 to DYN-4).

// cspell:ignore feff
=======
//! USE-2, USE-2a, FIX-1, FIX-2; comparison spec DYN-1 to DYN-4).
>>>>>>> replace
```

```rust edit path=tests/life.rs
<<<<<<< find
//! to LIFE-3).
=======
//! to LIFE-3).

// cspell:ignore mkfifo notcontains pgid
>>>>>>> replace
```

```rust edit path=tests/packages.rs
<<<<<<< find
//! PACK-1 to PACK-6, RUN-4).

// cspell:ignore feff
=======
//! PACK-1 to PACK-6, RUN-4).
>>>>>>> replace
```

- [ ] **Step 3: Run the check, the formatter and the lints**

```bash
git ls-files src tests | node_modules/.bin/cspell lint --no-progress --file-list stdin
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```
Expected: 0 issues, and the two others exit 0.

- [ ] **Step 4: Commit**

```bash
git add src tests
git commit -m "refactor: settle the spelling in the Rust code"
```
Expected: one commit of the files named above.

### Task 5: The readers, the scripts and the build settings

**Implements:** WORD-1, WORD-2, WORD-5, DONE-1, DONE-2

**Test:** `npm run spell`

**Files:** `.cargo/config.toml`, `readers/dotnet/Tests/CSharpReaderTests.cs`, `readers/dotnet/Tests/SqlReaderTests.cs`, `readers/python/tests/projects.py`, `readers/python/tests/test_packages.py`, `readers/python/tests/test_source.py`, `readers/python/yak_reader/packages.py`, `readers/python/yak_reader/resolve.py`, `readers/python/yak_reader/scopes.py`, `readers/python/yak_reader/source.py`, `readers/python/yak_reader/values.py`, `scripts/check-floor.mjs`, `scripts/measure.mjs`

**Interfaces:**
- Consumes: Task 2's `npm run spell`, and Task 3's `target/results.sh` and `target/results-before.txt`.
- Produces: `normalized` in `readers/python/yak_reader/packages.py`, imported by `resolve.py` and the tests, and a
  repository in which `npm run spell` passes.

- [ ] **Step 1: Run the check to see it fail**

Run: `npm run spell`
Expected: FAIL, naming only files under `readers/`, `scripts/` and `.cargo/`.

- [ ] **Step 2: Correct the spellings, and name the words where they are used**

```toml edit path=.cargo/config.toml
<<<<<<< find
# The Windows binary carries its C runtime inside it, so no separate runtime has to be installed (spec PKG-2a).
=======
# cspell:ignore rustflags

# The Windows binary carries its C runtime inside it, so no separate runtime has to be installed (spec PKG-2a).
>>>>>>> replace
```

```csharp edit path=readers/dotnet/Tests/CSharpReaderTests.cs
<<<<<<< find
// The C# reader on made-up projects (yak-graph spec CS-1 to CS-4, FACT-1 to FACT-7, TEST-6).
=======
// The C# reader on made-up projects (yak-graph spec CS-1 to CS-4, FACT-1 to FACT-7, TEST-6).

// cspell:ignore Mediat
>>>>>>> replace
```

```csharp edit path=readers/dotnet/Tests/SqlReaderTests.cs
<<<<<<< find
// The SQL reader on made-up database projects (yak-graph spec SQL-1 to SQL-3, FACT-5, TEST-6).
=======
// The SQL reader on made-up database projects (yak-graph spec SQL-1 to SQL-3, FACT-5, TEST-6).

// cspell:ignore SELEC SYSNAME
>>>>>>> replace
```

```python edit path=readers/python/tests/projects.py
<<<<<<< find
"""Made-up projects for the tests: each written to a new temporary folder, read, and checked unchanged."""
=======
"""Made-up projects for the tests: each written to a new temporary folder, read, and checked unchanged."""

# cspell:ignore dedented
>>>>>>> replace
```

```python edit path=readers/python/tests/test_packages.py
<<<<<<< find
depend on (yak-graph Python spec PKG-1, PKG-2, PKG-2a, PKG-2b, PKG-3)."""
=======
depend on (yak-graph Python spec PKG-1, PKG-2, PKG-2a, PKG-2b, PKG-3)."""

# cspell:ignore acmeshared
>>>>>>> replace
<<<<<<< find
from yak_reader.packages import normalised
=======
from yak_reader.packages import normalized
>>>>>>> replace
<<<<<<< find
class NormalisingTests(unittest.TestCase):
    def test_normalises_a_name_as_pep_503_does(self):
        self.assertEqual(normalised("Acme_Shared..Models"), "acme-shared-models")
        self.assertNotEqual(normalised("acme-shared"), normalised("acmeshared"))
=======
class NormalizingTests(unittest.TestCase):
    def test_normalizes_a_name_as_pep_503_does(self):
        self.assertEqual(normalized("Acme_Shared..Models"), "acme-shared-models")
        self.assertNotEqual(normalized("acme-shared"), normalized("acmeshared"))
>>>>>>> replace
```

```python edit path=readers/python/tests/test_source.py
<<<<<<< find
be read named with why while the rest is read (yak-graph Python spec PYR-2, PYR-4, PYR-5, PYF-1a, PKG-2b)."""
=======
be read named with why while the rest is read (yak-graph Python spec PYR-2, PYR-4, PYR-5, PYF-1a, PKG-2b)."""

# cspell:ignore xbfx
>>>>>>> replace
<<<<<<< find
    def test_honours_a_byte_order_mark(self):
=======
    def test_honors_a_byte_order_mark(self):
>>>>>>> replace
```

```python edit path=readers/python/yak_reader/packages.py
<<<<<<< find
    """Each package depended on, by its name as PEP 503 normalises it, with its name as first listed."""
=======
    """Each package depended on, by its name as PEP 503 normalizes it, with its name as first listed."""
>>>>>>> replace
<<<<<<< find
def normalised(name: str) -> str:
    """A package's name as PEP 503 normalises it: lower case, each run of `-`, `_` and `.` one `-` (yak-graph
=======
def normalized(name: str) -> str:
    """A package's name as PEP 503 normalizes it: lower case, each run of `-`, `_` and `.` one `-` (yak-graph
>>>>>>> replace
<<<<<<< find
    packages.depended.setdefault(normalised(name), name)
=======
    packages.depended.setdefault(normalized(name), name)
>>>>>>> replace
```

```python edit path=readers/python/yak_reader/resolve.py
<<<<<<< find
from .packages import normalised
=======
from .packages import normalized
>>>>>>> replace
<<<<<<< find
            found = self.initialised(symbol)
=======
            found = self.initialized(symbol)
>>>>>>> replace
<<<<<<< find
    def initialised(self, symbol: Symbol) -> Value | None:
=======
    def initialized(self, symbol: Symbol) -> Value | None:
>>>>>>> replace
<<<<<<< find
        package = "stdlib" if first in STDLIB else self.depended.get(normalised(first))
=======
        package = "stdlib" if first in STDLIB else self.depended.get(normalized(first))
>>>>>>> replace
```

```python edit path=readers/python/yak_reader/scopes.py
<<<<<<< find
project's index applies.
"""

=======
project's index applies.
"""

# cspell:ignore finalbody orelse

>>>>>>> replace
```

```python edit path=readers/python/yak_reader/source.py
<<<<<<< find
    honoured (yak-graph Python spec PYR-5)."""
=======
    honored (yak-graph Python spec PYR-5)."""
>>>>>>> replace
```

```python edit path=readers/python/yak_reader/values.py
<<<<<<< find
at all, as a number or a function.
"""

=======
at all, as a number or a function.
"""

# cspell:ignore dioux Gcrsa

>>>>>>> replace
```

```js edit path=scripts/check-floor.mjs
<<<<<<< find
 */
import { spawnSync } from 'node:child_process';
=======
 */
// cspell:ignore dumpbin Hostx msvcp NOLOGO objdump otool ucrtbase vcruntime vswhere
import { spawnSync } from 'node:child_process';
>>>>>>> replace
```

```js edit path=scripts/measure.mjs
<<<<<<< find
 */
import { spawnSync } from 'node:child_process';
=======
 */
// cspell:ignore passwordless
import { spawnSync } from 'node:child_process';
>>>>>>> replace
```

- [ ] **Step 3: Run the check, and compare every test's result**

```bash
npm run spell
bash target/results.sh > target/results-after.txt
diff target/results-before.txt target/results-after.txt
```
Expected: 0 issues. Then only four tests differ, each once with its old name and once with its new one, passing
both times: `…drops_a_canceled_one` and `…pep_503_normalizes` in Rust, and `test_normalizes_a_name_as_pep_503_does`
and `test_honors_a_byte_order_mark` in Python (WORD-5).

- [ ] **Step 4: Commit**

```bash
git add readers scripts .cargo
git commit -m "refactor: settle the spelling in the readers and the scripts"
```
Expected: one commit of the files named above.

- [ ] **Step 5: Compare the files cspell reads with those git tracks**

```bash
git -c core.quotePath=false ls-files | node_modules/.bin/cspell lint --no-color --file-list stdin 2>&1 |
  sed -nE 's/^ *[0-9]+\/[0-9]+ (\S+).*/\1/p' | LC_ALL=C sort > target/read.txt
git ls-files | LC_ALL=C sort | LC_ALL=C comm -13 target/read.txt -
```
Expected: only `Cargo.lock`, `package-lock.json`, the four `CHANGELOG.md` files, `docs/brand/`, the two schemas,
`cspell.json`, `.cspell/`, and the specs and plans that are on `main` (DONE-1).

- [ ] **Step 6: Plant three mistakes in a scratch copy**

```bash
copy=$(mktemp -d) && git clone -q . "$copy/c" && ln -s "$PWD/node_modules" "$copy/c/node_modules"
(cd "$copy/c" && echo '// The colour of it.' >> src/stop.rs && echo '# qzword' >> .github/dependabot.yml &&
  echo 'A qzword.' > docs/specs/2027-01-01-new-design.md && git add -A && npm run spell; echo "exit $?")
rm -rf "$copy"
```
Expected: exactly three problems, each with its file and line, `colour` with `color` as its fix, and `exit 1`
(DONE-2).

### Task 6: The step in CI

**Implements:** CI-1, CI-2, CI-3, GUIDE-2

**Test:** `node --test scripts/workflow.test.mjs`

**Files:** `.github/workflows/ci.yml`, `scripts/workflow.test.mjs`

**Interfaces:**
- Consumes: Task 2's `npm run spell`.
- Produces: the step the guide names in Task 7.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
    assert.ok(!commits.includes(absent), absent);
=======
    assert.ok(!commits.includes(absent), absent);
  }
});

test('the commit messages job checks the spelling too, and each of its checks runs once the packages are installed, whatever another found (spelling spec CI-1, CI-2)', () => {
  const commits = job('commits').replaceAll('\r\n', '\n');
  const installed = commits.indexOf('\n      - id: packages\n        run: npm ci --ignore-scripts\n');

  assert.ok(installed >= 0, 'the step that installs the packages has an id');

  for (const command of ['npm run spell', 'npm run test:commits', 'npx --no-install dabay6-commit-check']) {
    const step = commits.indexOf(
      `\n        if: \${{ !cancelled() && steps.packages.outcome == 'success' }}\n        run: ${command}\n`,
    );

    assert.ok(step > installed, command);
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/workflow.test.mjs`
Expected: FAIL, one test: the step that installs the packages has no id.

- [ ] **Step 3: Add the step, and let each check run whatever another found**

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
  # the rules the commit-msg hook runs (commits spec CHECK-1 to CHECK-6). It runs on pull requests only, uploads
  # nothing, and installs with no package's scripts.
=======
  # the rules the commit-msg hook runs (commits spec CHECK-1 to CHECK-6), and the spelling of every file, here since
  # the packages are installed here and main already requires this job (spelling spec CI-1). It runs on pull
  # requests only, uploads nothing, and installs with no package's scripts. Once they are installed, each check
  # runs even when another failed, so one push shows every problem (spelling spec CI-2).
>>>>>>> replace
<<<<<<< find
      - run: npm ci --ignore-scripts
      - name: The commit config's tests
=======
      - id: packages
        run: npm ci --ignore-scripts
      - name: The spelling of every file
        if: ${{ !cancelled() && steps.packages.outcome == 'success' }}
        run: npm run spell
      - name: The commit config's tests
        if: ${{ !cancelled() && steps.packages.outcome == 'success' }}
>>>>>>> replace
<<<<<<< find
      - name: Each commit from the base branch to the head
=======
      - name: Each commit from the base branch to the head
        if: ${{ !cancelled() && steps.packages.outcome == 'success' }}
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

Run: `node --test scripts/workflow.test.mjs`
Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/ci.yml scripts/workflow.test.mjs
git commit -m "ci: check the spelling of every file on each pull request"
```
Expected: one commit of 2 files.

### Task 7: The guide

**Implements:** GATE-1, CI-3, GUIDE-1, GUIDE-2

**Test:** `node --test scripts/contributing.test.mjs`

**Files:** `CONTRIBUTING.md`, `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: Task 2's command and lists, and Task 6's step.
- Produces: nothing another task uses.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
    'for the commit check only',
    'Run `npm ci` once in each checkout or',
=======
    'for the commit check and the spelling check only',
    '`npm ci` once in each checkout or',
>>>>>>> replace
<<<<<<< find
    '`.cspell/project-words.txt`',
    '`npm run test:commits`',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});
=======
    'is under [Spelling](#spelling)',
    '`npm run test:commits`',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test('the guide names the spelling gate, the last and the only one that needs npm ci, and says how a refused word is settled (spelling spec GATE-1, GUIDE-1, GUIDE-2)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  for (const said of [
    '"scripts/**/*.test.mjs" npm run spell ```',
    'The last needs the npm packages, so run `npm ci` first; the others need none.',
    'CI runs the first six on all five targets',
    '`npm run spell` once, on Linux, in the `Commit messages` job',
    '`npm run spell` checks every file git tracks',
    'A new file is checked only once `git add` has added it.',
    'No word list can allow a word on the British list.',
    '`.cspell/project-words.txt`',
    '`.cspell/document-words.txt`',
    'a `cspell:ignore` comment near the top of that file',
    'Check a new spec or plan before asking for its approval.',
    'correct the spelling alone, in an ordinary commit',
    "needs the owner's correction instead, which `yak work correct` asks for",
    "The update's own pull request settles it.",
  ]) {
    assert.ok(text.includes(said), said);
  }
});
>>>>>>> replace
<<<<<<< find
  assert.ok(text.includes('Six commands. All six pass'));
=======
  assert.ok(text.includes('Seven commands. All seven pass'));
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/contributing.test.mjs`
Expected: FAIL, three tests: the commits, the spelling gate, and the number of gates.

- [ ] **Step 3: Write the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
- npm packages for the commit check only: `@dabay6/commit-config`, commitlint, cspell and husky,
  pinned in the root `package.json`, with `package-lock.json` committed. Run `npm ci` once in each checkout or
  worktree: it installs them and, through husky, turns on the `commit-msg` hook. From then on git
  runs this clone's hooks from husky's folder, `.husky/_/`, not from `.git/hooks`. yak carries that
=======
- npm packages for the commit check and the spelling check only: `@dabay6/commit-config`, commitlint,
  cspell and husky, pinned in the root `package.json`, with `package-lock.json` committed. Run
  `npm ci` once in each checkout or worktree: it installs them and, through husky, turns on the
  `commit-msg` hook. From then on git runs this clone's hooks from husky's folder,
  `.husky/_/`, not from `.git/hooks`. yak carries that
>>>>>>> replace
<<<<<<< find
Six commands. All six pass before a change is reviewable.
=======
Seven commands. All seven pass before a change is reviewable. The last needs the npm packages, so run
`npm ci` first; the others need none.
>>>>>>> replace
<<<<<<< find
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
=======
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
npm run spell
>>>>>>> replace
<<<<<<< find
CI runs them on all five targets, each on a runner of its own operating system and processor. It
then packs the npm packages, installs the packed files into a new folder with no registry to
reach, and runs the launcher there. The same steps run locally:
=======
CI runs the first six on all five targets, each on a runner of its own operating system and
processor, and `npm run spell` once, on Linux, in the `Commit messages` job. On each target it then
packs the npm packages, installs the packed files into a new folder with no registry to reach, and
runs the launcher there. The same steps run locally:
>>>>>>> replace
<<<<<<< find
`git add` and `git rebase --continue`.
=======
`git add` and `git rebase --continue`.

### Spelling

`npm run spell` checks every file git tracks, in American English, with cspell. Its rules come from
[`@dabay6/commit-config`](https://github.com/dabay6/commit-config), the package the commit messages are
checked with, which lists British spellings and the American one to use for each. `cspell.json` adds
what belongs to this repository, and names the few files left out. A new file is checked only once
`git add` has added it.

A refused word is read, then settled:

- A misspelling or a British spelling is corrected. No word list can allow a word on the British list.
  One stays only where it is a name someone else controls, where the text is about the word itself, or
  where it quotes someone else. It is then allowed for that file alone, by a `cspell:ignore` comment in
  it, or by `ignoreWords` in an entry for the file under `overrides` in `cspell.json` where the file
  cannot hold a comment or is an approved spec or plan.
- A correct word that more than one file uses, or that a commit message is likely to use, goes in
  `.cspell/project-words.txt`, on a line of its own, in alphabetical order.
- A correct word that only one file uses, such as a made-up name in a test, goes in a `cspell:ignore`
  comment near the top of that file, or, where the file cannot hold a comment, in `words` in an entry
  for it under `overrides`.
- A correct word in a spec or a plan goes in `.cspell/document-words.txt`, unless the project's list
  holds it. Commit messages are not checked against that list.

Check a new spec or plan before asking for its approval. When the check comes to refuse a misspelling or
a British spelling in an approved one whose work has merged, correct the spelling alone, in an ordinary
commit, and change nothing else in it. One whose work is still open needs the owner's correction
instead, which `yak work correct` asks for.

An update of the package can refuse text that passed before. The update's own pull request settles it.
Where that text is an approved document whose work is still open, the update waits until the owner's
correction has merged.
>>>>>>> replace
<<<<<<< find
  with `git rebase -i`, then `git push --force-with-lease`. A word of this project's that cspell
  does not know goes in `.cspell/project-words.txt`, in the same pull request.
=======
  with `git rebase -i`, then `git push --force-with-lease`. What to do with a word
  cspell refuses is under [Spelling](#spelling); a word added to a list goes in the same pull request.
>>>>>>> replace
```

- [ ] **Step 4: Run every gate**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/dotnet/Readers.slnx
python3 -m unittest discover -s readers/python/tests -t readers/python
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
npm run spell
```
Expected: all seven pass.

- [ ] **Step 5: Commit**

```bash
git add CONTRIBUTING.md scripts/contributing.test.mjs
git commit -m "docs: make the spelling check the seventh gate"
```
Expected: one commit of 2 files.

### Task 8: Live check

**Implements:** DONE-3

**Check:** In a checkout with the packages installed, a person misspells a word in any tracked file and runs
`npm run spell`: it fails and names the file, the line and the word; with the word put right, it passes. On the
pull request, the `Commit messages` job shows a step named "The spelling of every file", which passes. A second,
throwaway pull request holds one British spelling in a Rust file: there the same step fails and names the word, the
job's two other checks still run, and GitHub shows the required check `Commit messages` as failed, so it cannot be
merged. That pull request is then closed without merging and its branch deleted. Opening it is a push to the
owner's repository, so it is done by the owner, or by the session once the owner says so.
