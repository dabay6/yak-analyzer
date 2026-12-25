# Check the spelling of every file, 2: the specs and plans: implementation plan

<!-- The blocks quote the old spellings they replace, and words allowed in one document alone. cspell:ignore aspnets behaviour behaviours cancelled cancelling capitalised colour copys fooo generalise honour honoured honours initialised jsons labelled licence neighbours normalised normalises normalising pnpms recognise recognises repositorys selec spelt suprression tems unlabelled -->

**Goal:** `npm run spell` checks the approved specs and plans too, and every one of them passes, corrected in spelling
alone.

**Architecture:** The first pull request built the check and left out the documents older than it, by five entries in
`cspell.json`. This one removes those entries, allows the correct words the documents use, and corrects the British
spellings in 32 documents. No source file changes.

**Spec:** docs/specs/2026-12-24-spelling-of-every-file-design.md

**Implements:** DOCS-1 to DOCS-5, DONE-1, DONE-5

## Global constraints

- Only spelling changes in an approved document: no meaning, requirement ID, decision or number (DOCS-1).
- A document whose work is still open is not edited (DOCS-3). On 2026-12-25 `yak work list` shows one with a refused
  word: the MCP server item's spec, `docs/specs/2026-12-12-mcp-server-design.md`.
- A misspelling never goes on a list, where it would hide the same mistake elsewhere (DOCS-3).
- Each refused word is read before it is settled (WORD-1).
- Every commit takes a type that releases nothing.
- Nothing committed names a machine, or a private repository other than yakshaver.

## The decisions this plan makes

1. **What was found.** With the five entries removed, the check refuses 1,027 places in 66 documents: 148 British
   spellings and 879 places of 149 unknown words. 137 of the British ones are corrected, on 131 lines. The other 11
   stay, in four documents:
   - the commits spec and its plan name the words themselves (DOCS-2);
   - the MCP server item's first plan names MCP's own `notifications/cancelled` once (DOCS-2), and its 21 other
     uses of the word are corrected. `ignoreWords` allows a word in the whole document, so the check can't name
     those 21; Task 3's comparison shows them;
   - the MCP server item's spec is open (DOCS-3).
2. **The documents' list** gains 137 words, each read in its place. 55 are parts of crate names in `Cargo.lock`. The
   rest are names of tools, people and file formats, identifiers in the quoted code, made-up names in quoted tests,
   and a few plain words cspell does not know, such as `unbuilt` and `retime`.
3. **Nine words stay off the list,** since each would hide a real mistake in a later document. `words` in an entry
   allows them in the documents that use them and nowhere else:
   - `fooo`, `SELEC` and `tems` are misspelled on purpose, as a test's input, and `suprression` is a mistake of the
     SARIF schema's publisher in the copy a plan quotes. It is quoted from someone else, so it stays;
   - `aspnets`, `copys`, `jsons`, `pnpms` and `repositorys` are possessives in the names of tests.
4. **Three documents name other repositories of the owner's.** Two of those names are unknown to cspell. This
   repository is public, so they go on no list: a pattern allows them in those three documents without repeating
   them. Taking the names out of the documents is more than spelling, so it is not done here.
5. **Text between `cspell:disable` and `cspell:enable` is left as it is.** The commits plan has three such stretches,
   which quote the old settings and an old comment.
6. **The order.** The settings change first, so Tasks 2 and 3 can see their documents refused and then pass. Between
   Task 1's commit and Task 3's, `npm run spell` fails on the branch. CI checks the branch's last commit only.
   This plan quotes the documents' list, so it passes the check itself once Task 1's list is in.
7. **One edit in Task 3 is long.** `docs/plans/2026-11-12-reading-2-file-list-packages.md` quotes one test file twice,
   and a find text has to be unique, so the edit of the first copy runs 235 lines to the heading after it. One word
   in it changes.
8. **DOCS-4 needs no change.** The first pull request put its rule in `CONTRIBUTING.md`, under "Spelling", and
   `scripts/contributing.test.mjs` checks that it is there. Task 1's entry for the open spec points to it.

## Review focus

- A correction that changes more than spelling. No test can tell, so Task 3 compares every document with the one on
  `main`, word by word, and lists each different pair (DONE-5).
- A British spelling allowed too widely, in every file or every document. Task 1's second test pins that each is
  allowed in one named file.
- An entry whose document is renamed or misnamed, which would allow nothing and say nothing. The same test pins that
  each file an entry names exists.
- A document that reaches `main` before this pull request does. `npm run spell` checks it like any other.

### Task 1: The settings, and the documents' words

**Implements:** DOCS-2, DOCS-3, DOCS-4, DOCS-5

**Test:** `node --test scripts/spelling.test.mjs`

**Files:** `cspell.json`, `.cspell/document-words.txt`, `scripts/spelling.test.mjs`

**Interfaces:**
- Consumes: `npm run spell`, `cspell.json` and the documents' list, from the first pull request.
- Produces: a check that reads every spec and plan, and refuses only the British spellings Tasks 2 and 3 correct.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/spelling.test.mjs
<<<<<<< find
import { readFileSync } from 'node:fs';
=======
import { existsSync, readFileSync } from 'node:fs';
>>>>>>> replace
<<<<<<< find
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

  assert.deepEqual(documents, [
    '/docs/{plans,specs}/2026-11-*.md',
    '/docs/{plans,specs}/2026-12-0*.md',
    '/docs/{plans,specs}/2026-12-1*.md',
    '/docs/plans/2026-12-24-shared-test-helpers-in-tests-common.md',
    '/docs/specs/2026-12-24-shared-test-helpers-in-tests-common-design.md',
  ]);
});
=======
test('the files left out of the check are the ones the spec names, and no spec or plan (spelling spec FILE-3, DOCS-5)', () => {
  assert.deepEqual(settings.ignorePaths, [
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
  ]);
});

test('a British spelling is allowed in one named file at a time, and every file an entry names exists (spelling spec DOCS-2, DOCS-3)', () => {
  assert.equal(settings.ignoreWords, undefined);

  for (const { filename, ignoreWords } of settings.overrides) {
    const named = [filename].flat().filter((file) => !file.includes('*'));

    if (ignoreWords !== undefined) {
      assert.deepEqual(named, [filename]);
    }

    for (const file of named) {
      assert.ok(existsSync(join(ROOT, file)), file);
    }
  }
});
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/spelling.test.mjs`
Expected: FAIL, one test, the one on the files left out. The test on the entries passes already, and guards the
entries Step 3 adds.

- [ ] **Step 3: Remove the five entries, and allow the words**

```json edit path=cspell.json
<<<<<<< find
    "cspell.json",
    // The specs and plans written before the check. The pull request that corrects them removes these entries
    // (spelling spec FILE-4, DOCS-5).
    "/docs/{plans,specs}/2026-11-*.md",
    "/docs/{plans,specs}/2026-12-0*.md",
    "/docs/{plans,specs}/2026-12-1*.md",
    "/docs/plans/2026-12-24-shared-test-helpers-in-tests-common.md",
    "/docs/specs/2026-12-24-shared-test-helpers-in-tests-common-design.md"
=======
    "cspell.json"
>>>>>>> replace
<<<<<<< find
"npm", "python", "rust", "sql", "typescript", "yak-analyzer-documents"]
    },
=======
"npm", "python", "rust", "sql", "typescript", "yak-analyzer-documents"]
    },
    // The approved documents that keep a British spelling, each allowed its own words alone (spelling spec DOCS-2).
    {
      // It names the spellings the shared list refuses.
      "filename": "/docs/specs/2026-12-14-conventional-commits-check-design.md",
      "ignoreWords": ["cancelled", "colour", "labelled"]
    },
    {
      // It names two spellings found in old commit messages.
      "filename": "/docs/plans/2026-12-15-conventional-commits-check.md",
      "ignoreWords": ["behaviours", "spelt"]
    },
    {
      // `notifications/cancelled` is MCP's own name.
      "filename": "/docs/plans/2026-12-12-mcp-server-1-server-and-four-tools.md",
      "ignoreWords": ["cancelled"]
    },
    {
      // Its work is still open. Once it has merged, the spelling is corrected and this entry goes, but for MCP's own
      // `notifications/cancelled` (spelling spec DOCS-3, DOCS-4).
      "filename": "/docs/specs/2026-12-12-mcp-server-design.md",
      "ignoreWords": ["behaviour", "cancelled", "cancelling"]
    },
    // Words that would hide a real mistake in another document, so they stay off the documents' list.
    {
      // Misspelled on purpose, as a test's input, or by the publisher of the SARIF schema.
      "filename": [
        "/docs/plans/2026-11-12-reading-4-resolve.md",
        "/docs/plans/2026-11-14-dead-code-4-audit.md",
        "/docs/plans/2026-12-01-yak-graph-3-impact.md",
        "/docs/plans/2026-12-03-yak-graph-6-readers.md",
        "/docs/plans/2026-12-04-yak-graph-11-dotnet-readers.md",
        "/docs/specs/2026-11-11-reading-a-project-design.md"
      ],
      "words": ["fooo", "SELEC", "suprression", "tems"]
    },
    {
      // Possessives in the names of tests, which can hold no apostrophe.
      "filename": [
        "/docs/plans/2026-11-12-reading-2-file-list-packages.md",
        "/docs/plans/2026-11-12-reading-3-imports.md",
        "/docs/plans/2026-11-12-reading-5-pages.md",
        "/docs/plans/2026-11-13-dead-code-1-entry-points.md",
        "/docs/plans/2026-11-17-comparison-4-decision.md",
        "/docs/plans/2026-12-01-duplication-vue-templates-and-css-1-css.md",
        "/docs/plans/2026-12-02-duplication-vue-templates-and-css-2-markup.md",
        "/docs/plans/2026-12-04-yak-graph-12-attribute-routes.md",
        "/docs/plans/2026-12-13-read-working-tree-without-git.md"
      ],
      "words": ["aspnets", "copys", "jsons", "pnpms", "repositorys"]
    },
    {
      // Names of other repositories, matched by a pattern so that no list repeats them.
      "filename": [
        "/docs/plans/2026-11-17-comparison-3-run.md",
        "/docs/specs/2026-11-15-dead-code-comparison-design.md",
        "/docs/specs/2026-12-13-entry-points-at-fallow-time-design.md"
      ],
      "ignoreRegExpList": ["/\\b(brick|prj-)[a-z]+\\b/g"]
    },
>>>>>>> replace
```

```text path=.cspell/document-words.txt
# Correct words only the specs and plans use, one on a line (spelling spec FILE-5).
abababababababababababababababab
ababababababababababababababababa
Abouelhoda
acmeshared
ahash
APFS
arraydeque
arrayvec
autocfg
axxb
babababababababababababababababab
branchmatch
bumpalo
bytecount
clru
codegraph
codemod
commitgraph
componentless
Condvar
corasick
cpufeatures
dashmap
Datalog
dedented
defmt
destructures
dioux
displaydoc
dragonbox
dumpbin
eabababababababababababababababa
eabababababababababababababababab
elsewise
fastrand
finalbody
foldhash
frontmatter
FSMN
Gcrsa
getrandom
gitoxide
graphify
Guids
halfbrown
hasconfig
hashbrown
hashlink
hashtable
holderless
Hostx
icase
indexmap
itoa
Kurtz
kwarg
Linq
litemap
matchdupes
Mediat
memchr
memmap
micromap
mkfifo
msvcp
multiformat
myfixtures
newthing
NOLOGO
nonmax
normpath
nosuch
notarget
notcontains
objdump
oddn
Ohlebusch
orelse
otool
outref
packetline
passwordless
pastey
pgid
pnpmfile
prodash
refspec
Remel
repositoryformatversion
retime
retimed
retimes
revwalk
rollups
rsplitn
rustflags
rustix
rustversion
schemars
SCIP
scopeguard
sdir
simdutf
siphasher
smallvec
smawk
sqlproj
SRCROOT
srcx
styl
synstructure
Taildrop
Tarjan
Texter
thiserror
threadflow
tinystr
tinyvec
trepositoryformatversion
typenum
tzdb
ucrtbase
unawaited
unbuilt
unjudged
unrooted
unskipped
UNTR
vcruntime
vsimd
vswhere
walkdir
wasip
xbfx
zerocopy
zerofrom
zerotrie
zerovec
zmij
```

- [ ] **Step 4: Run the test, and see what the check still refuses**

Run: `node --test scripts/spelling.test.mjs`
Expected: PASS, 4 tests.

Run: `npm run spell`
Expected: FAIL, 116 issues in 31 files, each a "Forbidden word" in `docs/specs/` or `docs/plans/`, and no "Unknown
word". The other 21 corrections are in the MCP server item's first plan, whose entry allows the word (decision 1).

- [ ] **Step 5: Commit**

```bash
git add cspell.json .cspell/document-words.txt scripts/spelling.test.mjs
git commit -m "build: check the spelling of the older specs and plans"
```
Expected: one commit of 3 files.

### Task 2: The specs

**Implements:** DOCS-1

**Test:** `git ls-files docs/specs | node_modules/.bin/cspell lint --no-progress --file-list stdin`

**Files:** `docs/specs/2026-11-11-reading-a-project-design.md`, `docs/specs/2026-11-13-dead-code-findings-design.md`, `docs/specs/2026-11-21-complexity-findings-design.md`, `docs/specs/2026-11-27-ignoring-files-design.md`, `docs/specs/2026-11-28-lints-table-and-rustfmt-design.md`, `docs/specs/2026-11-30-yak-graph-first-slice-design.md`, `docs/specs/2026-12-06-yak-graph-python-reader-design.md`, `docs/specs/2026-12-13-entry-points-at-fallow-time-design.md`, `docs/specs/2026-12-14-untagged-release-pull-requests-design.md`

**Interfaces:**
- Consumes: Task 1's settings.
- Produces: specs the check passes. Nothing in the code reads them.

- [ ] **Step 1: Run the check to see it fail**

Run: `git ls-files docs/specs | node_modules/.bin/cspell lint --no-progress --file-list stdin`
Expected: FAIL, 35 issues in 9 files.

- [ ] **Step 2: Correct the spellings**

```markdown edit path=docs/specs/2026-11-11-reading-a-project-design.md
<<<<<<< find
    its neighbours, as the Greek capital sigma's would in a whole-text mapping. A path here is the
=======
    its neighbors, as the Greek capital sigma's would in a whole-text mapping. A path here is the
>>>>>>> replace
<<<<<<< find
  only on a volume that ignores letter case needs the analyzer to know the volume's behaviour, which
=======
  only on a volume that ignores letter case needs the analyzer to know the volume's behavior, which
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-11-13-dead-code-findings-design.md
<<<<<<< find
  the git found is older than the first version that honours the switch, the run stops before the
=======
  the git found is older than the first version that honors the switch, the run stops before the
>>>>>>> replace
<<<<<<< find
  stopped directly, and its behaviour does not change: nothing about it depends on what its
=======
  stopped directly, and its behavior does not change: nothing about it depends on what its
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-11-21-complexity-findings-design.md
<<<<<<< find
  `case` fall-through, labelled jumps, nested functions and JSX are the likely places. The plan's
=======
  `case` fall-through, labeled jumps, nested functions and JSX are the likely places. The plan's
>>>>>>> replace
<<<<<<< find
  removed sibling shifts places too. A wrongly inherited finding passes in silence. FN-6 writes the case down, CASE-1 fixes its behaviour, and VS-5 looks for it on
=======
  removed sibling shifts places too. A wrongly inherited finding passes in silence. FN-6 writes the case down, CASE-1 fixes its behavior, and VS-5 looks for it on
>>>>>>> replace
<<<<<<< find
MIT licence), read and not copied. Every count fallow makes is in one visitor, `ComplexityVisitor`
=======
MIT license), read and not copied. Every count fallow makes is in one visitor, `ComplexityVisitor`
>>>>>>> replace
<<<<<<< find
  `switch`, `default`, `else`, `try`, `finally`, labelled jumps, default parameters, recursion and
=======
  `switch`, `default`, `else`, `try`, `finally`, labeled jumps, default parameters, recursion and
>>>>>>> replace
<<<<<<< find
  first `if` of the chain, so a chain does not deepen. A labelled `break` or `continue` adds 1
  (`visit_break_statement`, `visit_continue_statement`). `try`, `finally`, an unlabelled jump,
=======
  first `if` of the chain, so a chain does not deepen. A labeled `break` or `continue` adds 1
  (`visit_break_statement`, `visit_continue_statement`). `try`, `finally`, an unlabeled jump,
>>>>>>> replace
<<<<<<< find
  asks: among them a class field's value, `React.useState(…)`, a capitalised name taken from a
=======
  asks: among them a class field's value, `React.useState(…)`, a capitalized name taken from a
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-11-27-ignoring-files-design.md
<<<<<<< find
- `generated` (design FIND-10) says a generator wrote the file. Its behaviour is close, but writing
=======
- `generated` (design FIND-10) says a generator wrote the file. Its behavior is close, but writing
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-11-28-lints-table-and-rustfmt-design.md
<<<<<<< find
  most 100 characters), and yak does not recognise the project as a rustfmt project:
=======
  most 100 characters), and yak does not recognize the project as a rustfmt project:
>>>>>>> replace
<<<<<<< find
- `Cargo.toml` and `rustfmt.toml` say exactly what `rust-tool-settings` asks for, and yak recognises
=======
- `Cargo.toml` and `rustfmt.toml` say exactly what `rust-tool-settings` asks for, and yak recognizes
>>>>>>> replace
<<<<<<< find
- A lint fix that changes behaviour. The lints pull request changes a test only where clippy flags the
=======
- A lint fix that changes behavior. The lints pull request changes a test only where clippy flags the
>>>>>>> replace
<<<<<<< find
  builder silences it with `#[expect]`, keeping today's behaviour, and names it in the pull request's
=======
  builder silences it with `#[expect]`, keeping today's behavior, and names it in the pull request's
>>>>>>> replace
<<<<<<< find
- **A lint fix changes behaviour.** Some pedantic fixes alter types or ownership (passing by
  reference, `map_or`, casts). Handled by the test suite on all five targets, and by LINT-2: a fix
  that would change behaviour is not made, and the warning is silenced and named in the pull request.
=======
- **A lint fix changes behavior.** Some pedantic fixes alter types or ownership (passing by
  reference, `map_or`, casts). Handled by the test suite on all five targets, and by LINT-2: a fix
  that would change behavior is not made, and the warning is silenced and named in the pull request.
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-11-30-yak-graph-first-slice-design.md
<<<<<<< find
no framework (RULE-1), so each behaviour below that is ASP.NET's, not every framework's, is a field of
=======
no framework (RULE-1), so each behavior below that is ASP.NET's, not every framework's, is a field of
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-12-06-yak-graph-python-reader-design.md
<<<<<<< find
codegraph recognises Flask and FastAPI route decorators; neither tool has anything for `requests` or
=======
codegraph recognizes Flask and FastAPI route decorators; neither tool has anything for `requests` or
>>>>>>> replace
<<<<<<< find
  UTF-8, with a byte-order mark honoured.
=======
  UTF-8, with a byte-order mark honored.
>>>>>>> replace
<<<<<<< find
  lists as a dependency (PKG-2) of that name, compared after PKG-3's normalising; else with no package
=======
  lists as a dependency (PKG-2) of that name, compared after PKG-3's normalizing; else with no package
>>>>>>> replace
<<<<<<< find
- **PKG-3** Package names are compared as PEP 503 normalises them: lower case, with each run of `-`,
  `_` and `.` as one `-`. LINK-4 links a Python dependency to the project that publishes that
  normalised name, in the ecosystem `python`.
=======
- **PKG-3** Package names are compared as PEP 503 normalizes them: lower case, with each run of `-`,
  `_` and `.` as one `-`. LINK-4 links a Python dependency to the project that publishes that
  normalized name, in the ecosystem `python`.
>>>>>>> replace
<<<<<<< find
  normalised name; a method call on a literal, a built-in's result and an external import's attribute,
=======
  normalized name; a method call on a literal, a built-in's result and an external import's attribute,
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-12-13-entry-points-at-fallow-time-design.md
<<<<<<< find
  `GIT_WORK_TREE` and the rest) are not honoured, so the root decides the repository. The
=======
  `GIT_WORK_TREE` and the rest) are not honored, so the root decides the repository. The
>>>>>>> replace
<<<<<<< find
  `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM` and `GIT_CONFIG_NOSYSTEM` honoured as git honours them.
  Finding the repository from the root honours `GIT_CEILING_DIRECTORIES` and
  `GIT_DISCOVERY_ACROSS_FILESYSTEM` as git does, since today's git, started in the root, honours
=======
  `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM` and `GIT_CONFIG_NOSYSTEM` honored as git honors them.
  Finding the repository from the root honors `GIT_CEILING_DIRECTORIES` and
  `GIT_DISCOVERY_ACROSS_FILESYSTEM` as git does, since today's git, started in the root, honors
>>>>>>> replace
<<<<<<< find
  with the root also reached through a symbolic link to it (Linux and macOS), and spelt in other
=======
  with the root also reached through a symbolic link to it (Linux and macOS), and spelled in other
>>>>>>> replace
<<<<<<< find
  through a link or spelt in other letter case). Handled by SAME-5, which compares with git's own
=======
  through a link or spelled in other letter case). Handled by SAME-5, which compares with git's own
>>>>>>> replace
<<<<<<< find
### 2026-12-14: A tracked name spelt differently on disk is listed once
=======
### 2026-12-14: A tracked name spelled differently on disk is listed once
>>>>>>> replace
```

```markdown edit path=docs/specs/2026-12-14-untagged-release-pull-requests-design.md
<<<<<<< find
  release-please job, and runs when that job failed but not when the run was cancelled. It lists the
=======
  release-please job, and runs when that job failed but not when the run was canceled. It lists the
>>>>>>> replace
<<<<<<< find
  push, after the release-please job when that job passed or failed but not on a cancelled run, with
=======
  push, after the release-please job when that job passed or failed but not on a canceled run, with
>>>>>>> replace
```

- [ ] **Step 3: Run the check to see it pass**

Run: `git ls-files docs/specs | node_modules/.bin/cspell lint --no-progress --file-list stdin`
Expected: PASS, 0 issues.

- [ ] **Step 4: Commit**

```bash
git add docs/specs
git commit -m "docs: correct the spelling in the approved specs"
```
Expected: one commit of 9 files.

### Task 3: The plans, and the comparison

**Implements:** DOCS-1, DOCS-5, DONE-1, DONE-5

**Test:** `npm run spell`

**Files:** `docs/plans/2026-11-11-skeleton-2-release-machinery.md`, `docs/plans/2026-11-12-reading-2-file-list-packages.md`, `docs/plans/2026-11-12-reading-3-imports.md`, `docs/plans/2026-11-12-reading-4-resolve.md`, `docs/plans/2026-11-12-reading-5-pages.md`, `docs/plans/2026-11-14-dead-code-5-base.md`, `docs/plans/2026-11-16-comparison-1-dynamic-reads.md`, `docs/plans/2026-11-22-complexity-1-scores.md`, `docs/plans/2026-11-22-complexity-3-comparison.md`, `docs/plans/2026-11-24-duplication-2-audit.md`, `docs/plans/2026-11-28-lints-table.md`, `docs/plans/2026-11-30-yak-graph-1-hand-off-format-2.md`, `docs/plans/2026-12-03-yak-graph-6-readers.md`, `docs/plans/2026-12-04-published-check-waits-for-npm.md`, `docs/plans/2026-12-04-yak-graph-12-attribute-routes.md`, `docs/plans/2026-12-04-yak-graph-9-readers-release.md`, `docs/plans/2026-12-07-yak-graph-python-1-analyzer.md`, `docs/plans/2026-12-08-yak-graph-python-2-reader.md`, `docs/plans/2026-12-10-yak-graph-python-3-release.md`, `docs/plans/2026-12-12-mcp-server-1-server-and-four-tools.md`, `docs/plans/2026-12-12-reader-reexport-statement-reference.md`, `docs/plans/2026-12-13-read-working-tree-without-git.md`, `docs/plans/2026-12-14-untagged-release-pull-requests.md`

**Interfaces:**
- Consumes: Task 1's settings and Task 2's corrected specs.
- Produces: a repository in which `npm run spell` passes with no spec or plan left out.

- [ ] **Step 1: Run the check to see it fail**

Run: `npm run spell`
Expected: FAIL, 81 issues in 22 files, all in `docs/plans/`. The 23rd file is the MCP server item's first plan.

- [ ] **Step 2: Correct the spellings**

```markdown edit path=docs/plans/2026-11-11-skeleton-2-release-machinery.md
<<<<<<< find
# A pull request's newer run replaces its older one. Runs on main are never cancelled or queued behind each
=======
# A pull request's newer run replaces its older one. Runs on main are never canceled or queued behind each
>>>>>>> replace
```

````markdown edit path=docs/plans/2026-11-12-reading-2-file-list-packages.md
<<<<<<< find
  (7), the root is spelt otherwise than git spells it (7a), a `package.json` cannot be read (8), the
=======
  (7), the root is spelled otherwise than git spells it (7a), a `package.json` cannot be read (8), the
>>>>>>> replace
<<<<<<< find
                "yak-analyzer: the root {} is spelt `apps/web` on disk, and git holds the files under it as \
                 `Apps/web`; rename the folder on disk to git's spelling, or record the disk's with `git mv`, \
                 and run again",
                root.display()
            )
        );
    } else {
        assert_eq!(paths(&printed(&output)), ["b.ts"]);
    }
}

#[test]
fn stops_when_the_root_is_not_a_folder_or_is_not_inside_a_git_work_tree() {
    let project = Project::new("list-no-work-tree");
    let outside = project
        .root
        .parent()
        .expect("the project's home")
        .join("no-repository");
    let absent = project.root.join("not-there");

    fs::create_dir_all(&outside).expect("a folder can be made");

    // The test's own folders lie inside this repository's work tree, so git is told to look no higher.
    let line = stopped(&project.run(|binary| {
        binary.current_dir(&outside).env(
            "GIT_CEILING_DIRECTORIES",
            outside.parent().expect("a parent"),
        );
    }));

    assert!(
        line.starts_with(&format!(
            "yak-analyzer: git cannot read the root {}: ",
            outside.display()
        )),
        "{line}"
    );
    assert!(
        line.ends_with("; run the analyzer inside a git work tree"),
        "{line}"
    );

    let file = project.hand_off(&absent, &["."], json!([]));

    assert_eq!(
        stopped(&project.run(|binary| {
            binary.args(["--hand-off", &file]);
        })),
        format!(
            "yak-analyzer: the root {} is not a folder; run the analyzer in a checkout, or hand it a hand-off \
             file that names one",
            absent.display()
        )
    );
}

#[test]
fn stops_when_git_cannot_be_started() {
    let project = Project::new("list-no-git");

    project.write("src/main.ts", "").commit();

    let empty = project
        .root
        .parent()
        .expect("the project's home")
        .join("empty-path");

    fs::create_dir_all(&empty).expect("a folder can be made");

    let line = stopped(&project.run(|binary| {
        binary.env("PATH", &empty);
    }));

    assert!(
        line.starts_with("yak-analyzer: git cannot be started ("),
        "{line}"
    );
    assert!(
        line.ends_with(
            "); the analyzer reads a project through git 2.15 or newer, which must be on the PATH"
        ),
        "{line}"
    );
}

/// A stand-in for an old git can be put on the `PATH` by a test only where a script is a program.
#[cfg(unix)]
#[test]
fn stops_on_a_git_older_than_the_oldest_it_works_with() {
    use std::os::unix::fs::PermissionsExt;

    let project = Project::new("list-old-git");

    project.write("src/main.ts", "").commit();

    let bin = project
        .root
        .parent()
        .expect("the project's home")
        .join("old-git");
    let git = bin.join("git");

    fs::create_dir_all(&bin).expect("a folder can be made");
    fs::write(
        &git,
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'git version 2.14.6'; exit 0; fi\n\
         echo 'error: unknown option: --no-optional-locks' >&2\nexit 129\n",
    )
    .expect("the stand-in can be written");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755))
        .expect("the stand-in can be made a program");

    assert_eq!(
        stopped(&project.run(|binary| {
            binary.env("PATH", &bin);
        })),
        "yak-analyzer: git 2.14.6 is older than 2.15, the oldest the analyzer works with; update git"
    );
}

/// A name that is not valid UTF-8 can be given to a file only where the file system takes any bytes.
#[cfg(target_os = "linux")]
#[test]
fn leaves_out_a_file_whose_name_is_not_valid_utf8_and_says_so() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let project = Project::new("list-odd-name");

    project.write("src/main.ts", "").commit();
    fs::write(
        project.root.join(OsStr::from_bytes(b"odd-\xFF-name.ts")),
        "",
    )
    .expect("the file can be written");

    let document = project.graph();

    assert_eq!(paths(&document), ["src/main.ts"]);
    assert_eq!(notices(&document), ["names-left-out", "no-hand-off-file"]);
}

#[test]
fn changes_nothing_under_the_root_the_git_folder_included() {
    let project = Project::new("git-untouched");

    project
        .write("src/main.ts", "")
        .write("src/other.ts", "")
        .commit()
        .write("scratch.ts", "");

    // A changed file makes git's index stale, which a plain `git status` would then rewrite.
    fs::write(
        project.root.join("src/other.ts"),
        "export const changed = 1;\n",
    )
    .expect("the file can be written");

    let before = snapshot(&project.root);

    project.graph();

    assert!(
        before == snapshot(&project.root),
        "a file under the root changed"
    );
}

#[test]
fn does_not_obey_a_callers_variables_that_point_git_at_another_repository() {
    let other = Project::new("git-variables-other");

    other.write("other.ts", "").commit();

    let project = Project::new("git-variables");

    project.write("src/main.ts", "").commit();

    let pointed = printed(&project.run(|binary| {
        binary
            .env("GIT_DIR", other.root.join(".git"))
            .env("GIT_WORK_TREE", &other.root)
            .env("GIT_INDEX_FILE", other.root.join(".git/index"));
    }));

    assert_eq!(pointed, project.graph());
    assert_eq!(paths(&pointed), ["src/main.ts"]);
}

#[test]
fn does_not_start_a_program_the_repositorys_own_settings_name() {
    let project = Project::new("git-program");

    project.write("src/main.ts", "").commit();

    let home = project.root.parent().expect("the project's home");
    let marker = home.join("the-program-ran");
    let program = home.join("monitor.sh");
    let unix = |path: &Path| path.to_str().expect("valid UTF-8").replace('\\', "/");

    fs::write(
        &program,
        format!("#!/bin/sh\ntouch \"{}\"\nexit 1\n", unix(&marker)),
    )
    .expect("the program is written");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
            .expect("the program can be started");
    }

    project.git(&["config", "core.fsmonitor", &unix(&program)]);

    // The setting works: a plain git command starts the program.
    project.git(&["status", "--short"]);
    assert!(
        marker.exists(),
        "git did not start the program, so the test proves nothing"
    );
    fs::remove_file(&marker).expect("the marker can be removed");

    let document: Value = project.graph();

    assert_eq!(paths(&document), ["src/main.ts"]);
    assert!(!marker.exists(), "the analyzer's git started the program");
}
```

```rust path=tests/cli.test.rs
=======
                "yak-analyzer: the root {} is spelled `apps/web` on disk, and git holds the files under it as \
                 `Apps/web`; rename the folder on disk to git's spelling, or record the disk's with `git mv`, \
                 and run again",
                root.display()
            )
        );
    } else {
        assert_eq!(paths(&printed(&output)), ["b.ts"]);
    }
}

#[test]
fn stops_when_the_root_is_not_a_folder_or_is_not_inside_a_git_work_tree() {
    let project = Project::new("list-no-work-tree");
    let outside = project
        .root
        .parent()
        .expect("the project's home")
        .join("no-repository");
    let absent = project.root.join("not-there");

    fs::create_dir_all(&outside).expect("a folder can be made");

    // The test's own folders lie inside this repository's work tree, so git is told to look no higher.
    let line = stopped(&project.run(|binary| {
        binary.current_dir(&outside).env(
            "GIT_CEILING_DIRECTORIES",
            outside.parent().expect("a parent"),
        );
    }));

    assert!(
        line.starts_with(&format!(
            "yak-analyzer: git cannot read the root {}: ",
            outside.display()
        )),
        "{line}"
    );
    assert!(
        line.ends_with("; run the analyzer inside a git work tree"),
        "{line}"
    );

    let file = project.hand_off(&absent, &["."], json!([]));

    assert_eq!(
        stopped(&project.run(|binary| {
            binary.args(["--hand-off", &file]);
        })),
        format!(
            "yak-analyzer: the root {} is not a folder; run the analyzer in a checkout, or hand it a hand-off \
             file that names one",
            absent.display()
        )
    );
}

#[test]
fn stops_when_git_cannot_be_started() {
    let project = Project::new("list-no-git");

    project.write("src/main.ts", "").commit();

    let empty = project
        .root
        .parent()
        .expect("the project's home")
        .join("empty-path");

    fs::create_dir_all(&empty).expect("a folder can be made");

    let line = stopped(&project.run(|binary| {
        binary.env("PATH", &empty);
    }));

    assert!(
        line.starts_with("yak-analyzer: git cannot be started ("),
        "{line}"
    );
    assert!(
        line.ends_with(
            "); the analyzer reads a project through git 2.15 or newer, which must be on the PATH"
        ),
        "{line}"
    );
}

/// A stand-in for an old git can be put on the `PATH` by a test only where a script is a program.
#[cfg(unix)]
#[test]
fn stops_on_a_git_older_than_the_oldest_it_works_with() {
    use std::os::unix::fs::PermissionsExt;

    let project = Project::new("list-old-git");

    project.write("src/main.ts", "").commit();

    let bin = project
        .root
        .parent()
        .expect("the project's home")
        .join("old-git");
    let git = bin.join("git");

    fs::create_dir_all(&bin).expect("a folder can be made");
    fs::write(
        &git,
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'git version 2.14.6'; exit 0; fi\n\
         echo 'error: unknown option: --no-optional-locks' >&2\nexit 129\n",
    )
    .expect("the stand-in can be written");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755))
        .expect("the stand-in can be made a program");

    assert_eq!(
        stopped(&project.run(|binary| {
            binary.env("PATH", &bin);
        })),
        "yak-analyzer: git 2.14.6 is older than 2.15, the oldest the analyzer works with; update git"
    );
}

/// A name that is not valid UTF-8 can be given to a file only where the file system takes any bytes.
#[cfg(target_os = "linux")]
#[test]
fn leaves_out_a_file_whose_name_is_not_valid_utf8_and_says_so() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let project = Project::new("list-odd-name");

    project.write("src/main.ts", "").commit();
    fs::write(
        project.root.join(OsStr::from_bytes(b"odd-\xFF-name.ts")),
        "",
    )
    .expect("the file can be written");

    let document = project.graph();

    assert_eq!(paths(&document), ["src/main.ts"]);
    assert_eq!(notices(&document), ["names-left-out", "no-hand-off-file"]);
}

#[test]
fn changes_nothing_under_the_root_the_git_folder_included() {
    let project = Project::new("git-untouched");

    project
        .write("src/main.ts", "")
        .write("src/other.ts", "")
        .commit()
        .write("scratch.ts", "");

    // A changed file makes git's index stale, which a plain `git status` would then rewrite.
    fs::write(
        project.root.join("src/other.ts"),
        "export const changed = 1;\n",
    )
    .expect("the file can be written");

    let before = snapshot(&project.root);

    project.graph();

    assert!(
        before == snapshot(&project.root),
        "a file under the root changed"
    );
}

#[test]
fn does_not_obey_a_callers_variables_that_point_git_at_another_repository() {
    let other = Project::new("git-variables-other");

    other.write("other.ts", "").commit();

    let project = Project::new("git-variables");

    project.write("src/main.ts", "").commit();

    let pointed = printed(&project.run(|binary| {
        binary
            .env("GIT_DIR", other.root.join(".git"))
            .env("GIT_WORK_TREE", &other.root)
            .env("GIT_INDEX_FILE", other.root.join(".git/index"));
    }));

    assert_eq!(pointed, project.graph());
    assert_eq!(paths(&pointed), ["src/main.ts"]);
}

#[test]
fn does_not_start_a_program_the_repositorys_own_settings_name() {
    let project = Project::new("git-program");

    project.write("src/main.ts", "").commit();

    let home = project.root.parent().expect("the project's home");
    let marker = home.join("the-program-ran");
    let program = home.join("monitor.sh");
    let unix = |path: &Path| path.to_str().expect("valid UTF-8").replace('\\', "/");

    fs::write(
        &program,
        format!("#!/bin/sh\ntouch \"{}\"\nexit 1\n", unix(&marker)),
    )
    .expect("the program is written");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
            .expect("the program can be started");
    }

    project.git(&["config", "core.fsmonitor", &unix(&program)]);

    // The setting works: a plain git command starts the program.
    project.git(&["status", "--short"]);
    assert!(
        marker.exists(),
        "git did not start the program, so the test proves nothing"
    );
    fs::remove_file(&marker).expect("the marker can be removed");

    let document: Value = project.graph();

    assert_eq!(paths(&document), ["src/main.ts"]);
    assert!(!marker.exists(), "the analyzer's git started the program");
}
```

```rust path=tests/cli.test.rs
>>>>>>> replace
<<<<<<< find
                "the root {} is spelt `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
=======
                "the root {} is spelled `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
>>>>>>> replace
<<<<<<< find
/// neighbours (spec LIST-10).
=======
/// neighbors (spec LIST-10).
>>>>>>> replace
<<<<<<< find
                "yak-analyzer: the root {} is spelt `apps/web` on disk, and git holds the files under it as \
=======
                "yak-analyzer: the root {} is spelled `apps/web` on disk, and git holds the files under it as \
>>>>>>> replace
````

```markdown edit path=docs/plans/2026-11-12-reading-3-imports.md
<<<<<<< find
                "yak-analyzer: the root {} is spelt `apps/web` on disk, and git holds the files under it as \
=======
                "yak-analyzer: the root {} is spelled `apps/web` on disk, and git holds the files under it as \
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-12-reading-4-resolve.md
<<<<<<< find
                "the root {} is spelt `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
=======
                "the root {} is spelled `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
>>>>>>> replace
<<<<<<< find
/// neighbours (spec LIST-10).
=======
/// neighbors (spec LIST-10).
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-12-reading-5-pages.md
<<<<<<< find
                "yak-analyzer: the root {} is spelt `apps/web` on disk, and git holds the files under it as \
=======
                "yak-analyzer: the root {} is spelled `apps/web` on disk, and git holds the files under it as \
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-14-dead-code-5-base.md
<<<<<<< find
- Lazy fetching is turned off for every start of git; a partial clone with a git too old to honour that
=======
- Lazy fetching is turned off for every start of git; a partial clone with a git too old to honor that
>>>>>>> replace
<<<<<<< find
4. **Lazy fetching.** Every start of git gets `GIT_NO_LAZY_FETCH=1`, which git honours from 2.44. A
=======
4. **Lazy fetching.** Every start of git gets `GIT_NO_LAZY_FETCH=1`, which git honors from 2.44. A
>>>>>>> replace
<<<<<<< find
    // git 2.44 is the first to honour the switch that turns lazy fetching off (spec COMMIT-2, CMD-3
=======
    // git 2.44 is the first to honor the switch that turns lazy fetching off (spec COMMIT-2, CMD-3
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-16-comparison-1-dynamic-reads.md
<<<<<<< find
  not new behaviour: it goes through the same code `import * as x` with `export { x }` does.
=======
  not new behavior: it goes through the same code `import * as x` with `export { x }` does.
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-22-complexity-1-scores.md
<<<<<<< find
   while this plan was written: fallow's licence is MIT, and its source at `v3.39.0` (commit
=======
   while this plan was written: fallow's license is MIT, and its source at `v3.39.0` (commit
>>>>>>> replace
<<<<<<< find
     add nothing, `a?.()` adds 1). `default`, `else`, `try`, `finally`, labelled jumps, default
=======
     add nothing, `a?.()` adds 1). `default`, `else`, `try`, `finally`, labeled jumps, default
>>>>>>> replace
<<<<<<< find
     one level below the first `if`. `try` and `finally` add nothing and open no level. A labelled
=======
     one level below the first `if`. `try` and `finally` add nothing and open no level. A labeled
>>>>>>> replace
<<<<<<< find
  frame. Pinned by `outer`, `builds` and `labelled` in Task 2's test.
=======
  frame. Pinned by `outer`, `builds` and `labeled` in Task 2's test.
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

```markdown edit path=docs/plans/2026-11-22-complexity-3-comparison.md
<<<<<<< find
   SCORE-6 and SCORE-10 say: a class field's value, `React.useState`, a capitalised name from a
=======
   SCORE-6 and SCORE-10 say: a class field's value, `React.useState`, a capitalized name from a
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-24-duplication-2-audit.md
<<<<<<< find
   so groups in one project never meet; `labelled(name, label)` holds a string, for loosening.
=======
   so groups in one project never meet; `labeled(name, label)` holds a string, for loosening.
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
            &labelled("h1", "same").replace(
=======
            &labeled("h1", "same").replace(
>>>>>>> replace
<<<<<<< find
            &labelled("h2", "same").replace(
=======
            &labeled("h2", "same").replace(
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-28-lints-table.md
<<<<<<< find
- The seven case-sensitive extension comparisons keep today's behaviour, each silenced at its site; the
=======
- The seven case-sensitive extension comparisons keep today's behavior, each silenced at its site; the
>>>>>>> replace
<<<<<<< find
5. **No fix changes behaviour.** Every edit keeps what the analyzer reads and reports; the release test
=======
5. **No fix changes behavior.** Every edit keeps what the analyzer reads and reports; the release test
>>>>>>> replace
<<<<<<< find
- **A fix that changes behaviour.** `map_or_default`, the `if let` rewrites and the renamed bindings
=======
- **A fix that changes behavior.** `map_or_default`, the `if let` rewrites and the renamed bindings
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-11-30-yak-graph-1-hand-off-format-2.md
<<<<<<< find
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled \
             checkout, and `acme` is not",
=======
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labeled \
             checkout, and `acme` is not",
>>>>>>> replace
<<<<<<< find
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled \
=======
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labeled \
>>>>>>> replace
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

```markdown edit path=docs/plans/2026-12-03-yak-graph-6-readers.md
<<<<<<< find
  mark honoured; a file in another code page is read as UTF-8. No test writes one.
=======
  mark honored; a file in another code page is read as UTF-8. No test writes one.
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-04-published-check-waits-for-npm.md
<<<<<<< find
- **The real lag on a release.** Nothing but a release shows npmjs.com's behaviour. The first release after this
=======
- **The real lag on a release.** Nothing but a release shows npmjs.com's behavior. The first release after this
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-04-yak-graph-12-attribute-routes.md
<<<<<<< find
  behaviours are rule fields; a rule that sets none reads its attribute routes as before, but for RULE-16,
=======
  behaviors are rule fields; a rule that sets none reads its attribute routes as before, but for RULE-16,
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-04-yak-graph-9-readers-release.md
<<<<<<< find
- **release-please's behaviour is checked only by its settings here.** `initial-version` for a component
=======
- **release-please's behavior is checked only by its settings here.** `initial-version` for a component
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-07-yak-graph-python-1-analyzer.md
<<<<<<< find
- Package names are compared as PEP 503 normalises them: lower case, each run of `-`, `_` and `.` as
=======
- Package names are compared as PEP 503 normalizes them: lower case, each run of `-`, `_` and `.` as
>>>>>>> replace
<<<<<<< find
The protocol's tests read a Python file's and a package's new fields and refuse a decorator that is not true or false; the store reading's test counts no external module use or candidate use; the packages test links by the normalised name; the other test files gain the new fields in their literals.
=======
The protocol's tests read a Python file's and a package's new fields and refuse a decorator that is not true or false; the store reading's test counts no external module use or candidate use; the packages test links by the normalized name; the other test files gain the new fields in their literals.
>>>>>>> replace
<<<<<<< find
fn links_a_python_dependency_to_its_publisher_by_the_name_pep_503_normalises() {
=======
fn links_a_python_dependency_to_its_publisher_by_the_name_pep_503_normalizes() {
>>>>>>> replace
<<<<<<< find
The facts gain the fields, the protocol reads them, the JSON names the ecosystem, `same_name` normalises Python's names, and `unresolved` skips the new uses.
=======
The facts gain the fields, the protocol reads them, the JSON names the ecosystem, `same_name` normalizes Python's names, and `unresolved` skips the new uses.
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
/// `-`.
fn normalised(name: &str) -> String {
=======
/// A Python package's name as PEP 503 normalizes it: in lower case, with each run of `-`, `_` and `.` as one
/// `-`.
fn normalized(name: &str) -> String {
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-08-yak-graph-python-2-reader.md
<<<<<<< find
    def test_honours_a_byte_order_mark(self):
=======
    def test_honors_a_byte_order_mark(self):
>>>>>>> replace
<<<<<<< find
    honoured (yak-graph Python spec PYR-5)."""
=======
    honored (yak-graph Python spec PYR-5)."""
>>>>>>> replace
<<<<<<< find
- Produces: `yak_reader.packages.{Packages, read_packages, is_package_file, normalised}`; a read's `published` and `depends` messages.
=======
- Produces: `yak_reader.packages.{Packages, read_packages, is_package_file, normalized}`; a read's `published` and `depends` messages.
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
<<<<<<< find
from .packages import normalised
=======
from .packages import normalized
>>>>>>> replace
<<<<<<< find
        package = "stdlib" if first in STDLIB else self.depended.get(normalised(first))
=======
        package = "stdlib" if first in STDLIB else self.depended.get(normalized(first))
>>>>>>> replace
<<<<<<< find
- Produces: `Resolver.{local, typed, hinted, initialised, returns, order, lookup, candidates}`; a reference's `candidates` and `overrides` relations.
=======
- Produces: `Resolver.{local, typed, hinted, initialized, returns, order, lookup, candidates}`; a reference's `candidates` and `overrides` relations.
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
```

```markdown edit path=docs/plans/2026-12-10-yak-graph-python-3-release.md
<<<<<<< find
    // `Acme_Catalog>=1` is `acme-catalog` once normalised, and `-r more/base.txt` is followed.
=======
    // `Acme_Catalog>=1` is `acme-catalog` once normalized, and `-r more/base.txt` is followed.
>>>>>>> replace
<<<<<<< find
Generalise the readers' list, pack and check the Python reader, and add its package, its README, its release
=======
Generalize the readers' list, pack and check the Python reader, and add its package, its README, its release
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-12-mcp-server-1-server-and-four-tools.md
<<<<<<< find
    cancelled call is seen through its `RequestContext`'s cancellation token, checked when its turn comes.
=======
    canceled call is seen through its `RequestContext`'s cancellation token, checked when its turn comes.
>>>>>>> replace
<<<<<<< find
  (`runs_the_calls_one_at_a_time_in_their_order_and_drops_a_cancelled_one` in `src/serve/worker/tests.rs`).
=======
  (`runs_the_calls_one_at_a_time_in_their_order_and_drops_a_canceled_one` in `src/serve/worker/tests.rs`).
>>>>>>> replace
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
<<<<<<< find
            .unwrap_or_else(|_| refusal("the call was cancelled, or the server is ending"))
=======
            .unwrap_or_else(|_| refusal("the call was canceled, or the server is ending"))
>>>>>>> replace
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

```markdown edit path=docs/plans/2026-12-12-reader-reexport-statement-reference.md
<<<<<<< find
  `lands_a_use_of_a_vue_components_default_export_on_the_components_star` keeps the existing behaviour.
=======
  `lands_a_use_of_a_vue_components_default_export_on_the_components_star` keeps the existing behavior.
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-13-read-working-tree-without-git.md
<<<<<<< find
  `core.untrackedCache=false`; the `REPOSITORY_VARIABLES` of `src/git.rs` are not honoured; the system
=======
  `core.untrackedCache=false`; the `REPOSITORY_VARIABLES` of `src/git.rs` are not honored; the system
>>>>>>> replace
<<<<<<< find
    // and the like) are not honoured: git is started without them, so the root decides the repository.
=======
    // and the like) are not honored: git is started without them, so the root decides the repository.
>>>>>>> replace
<<<<<<< find
                "the root {} is spelt `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
=======
                "the root {} is spelled `{}` on disk, and git holds the files under it as `{spelling}`; rename the \
>>>>>>> replace
<<<<<<< find
/// neighbours (spec LIST-10).
fn lowered(path: &str) -> String {
=======
/// neighbors (spec LIST-10).
fn lowered(path: &str) -> String {
>>>>>>> replace
<<<<<<< find
/// neighbours (spec LIST-10).
=======
/// neighbors (spec LIST-10).
>>>>>>> replace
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
<<<<<<< find
    // Where the file system ignores letter case, the same folder spelt otherwise.
=======
    // Where the file system ignores letter case, the same folder spelled otherwise.
>>>>>>> replace
```

```markdown edit path=docs/plans/2026-12-14-untagged-release-pull-requests.md
<<<<<<< find
  cancelled run (CATCH-1).
=======
  canceled run (CATCH-1).
>>>>>>> replace
```

- [ ] **Step 3: Run the check to see it pass**

Run: `npm run spell`
Expected: PASS, 0 issues.

- [ ] **Step 4: Compare every document with the one on `main`**

The script splits the old and the new text of each changed document into words and single other characters. It stops
when their numbers differ, and else lists each different pair once, with its count. Its output goes in the evidence
file.

```bash
node --input-type=module - <<'EOF'
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const git = (...args) => execFileSync('git', args, { encoding: 'utf8', maxBuffer: 1 << 28 });
const base = git('merge-base', 'origin/main', 'HEAD').trim();
const folders = ['docs/specs', 'docs/plans'];
const files = git('diff', '--name-only', '--diff-filter=M', base, '--', ...folders).split('\n').filter(Boolean);
const words = (text) => text.match(/[A-Za-z]+|[^A-Za-z]/gu);
const pairs = new Map();

for (const file of files) {
  const [before, after] = [words(git('show', `${base}:${file}`)), words(readFileSync(file, 'utf8'))];

  if (before.length !== after.length) throw new Error(`${file}: more than words changed`);

  before.forEach((word, at) => {
    if (word !== after[at]) pairs.set(`${word} -> ${after[at]}`, (pairs.get(`${word} -> ${after[at]}`) ?? 0) + 1);
  });
}

console.log(`${files.length} files`);
for (const [pair, count] of [...pairs].sort()) console.log(count, pair);
EOF
```
Expected: exactly this list, 137 corrections of 20 pairs, each a word and its corrected spelling:

```text
32 files
1 Generalise -> Generalize
1 NormalisingTests -> NormalizingTests
16 behaviour -> behavior
1 behaviours -> behaviors
25 cancelled -> canceled
2 capitalised -> capitalized
2 honour -> honor
7 honoured -> honored
6 honours -> honors
3 initialised -> initialized
22 labelled -> labeled
2 licence -> license
5 neighbours -> neighbors
16 normalised -> normalized
9 normalises -> normalizes
1 normalising -> normalizing
1 recognise -> recognize
2 recognises -> recognizes
14 spelt -> spelled
1 unlabelled -> unlabeled
```

- [ ] **Step 5: Compare the files the check reads with those git tracks**

```bash
git ls-files | node_modules/.bin/cspell lint --file-list stdin --no-color 2>&1 \
  | grep -oE '^ *[0-9]+/[0-9]+ [^ ]+' | sed -E 's/^ *[^ ]+ //; s/^\.\///' | sort > target/spelling-read.txt
git ls-files | sort | comm -23 - target/spelling-read.txt
```
Expected: 20 files, all of them ones FILE-3 names: the two lockfiles, the four changelogs, the 9 files of
`docs/brand/`, the two copied schemas, `cspell.json` and the two word lists. No spec or plan is among them.

- [ ] **Step 6: Run the gates, and commit**

Run the seven gates `CONTRIBUTING.md` lists, those that do not build into the same folder at the same time.
Expected: PASS. No source file changed, so only the scripts' tests and `npm run spell` can differ from `main`.

```bash
git add docs/plans
git commit -m "docs: correct the spelling in the approved plans"
```
Expected: one commit of 23 files.

### Task 4: Live check

**Implements:** DOCS-5, DONE-5

**Check:** In a checkout with the packages installed, a person runs `npm run spell`: it passes, and the
numbers of files it says it checked and skipped add up to the number git tracks. They then put a
British spelling in an old approved spec, such as `docs/specs/2026-11-27-ignoring-files-design.md`, and run it again:
it fails and names the file, the line and the word, where before this pull request it said nothing. With the word put
back it passes. They read the list of word pairs from Task 3 in the evidence file: every pair is a word and its
American spelling. On the pull request, the `Commit messages` job's step "The spelling of every file" passes.
