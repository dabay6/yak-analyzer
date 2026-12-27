# Move to commit-config 2.0.0: implementation plan

<!-- The blocks quote words the check refuses. cspell:ignore cancelled cancelling colour labelled behaviour behaviours spelt -->
<!-- cspell:ignore fooo SELEC suprression tems aspnets copys jsons pnpms repositorys -->

**Goal:** this repository checks its commits and its spelling with `@dabay6/commit-config` 2.0.0, set up as the
package's README says, and names no private repository but yakshaver outside `docs/brand/`.

**Architecture:** the names go first, while the old check still runs, since 2.0.0 refuses two of them. Then one commit
swaps the package, its settings and its hooks for this repository's own copies. CI, Dependabot and the guide follow.
Nothing the analyzer or its readers do changes.

**Spec:** docs/specs/2026-12-26-move-to-commit-config-2-design.md

**Implements:** SETUP-1 to SETUP-4, HOOK-1, WORD-1 to WORD-6, NAME-1, NAME-2, NAME-2a, NAME-3, NAME-4, CI-1, CI-2, TEST-1, TEST-2, GUIDE-1 to GUIDE-4, DONE-1 to DONE-6

## Global constraints

- `@dabay6/commit-config` is pinned to exactly `2.0.0`, and is the root package's one dependency (SETUP-1).
- Nothing of this repository's own configures the package outside `commit-config.jsonc` (anti-goal).
- No file, commit, branch or pull request of this work holds one of the five names, or a line that held one (NAME-2a).
- No commit is `feat`, `fix`, `deps`, `perf` or `revert`, or is marked as breaking (DONE-6).
- An approved spec or plan from before this work changes only where it held a name (DONE-4).

## The decisions this plan makes

1. **Order:** names, package, CI, guide, one commit each. Each commit passes the hooks in force when it is made: the
   first passes the old one, the others the package's.
2. **The documents are changed by line number,** with `sed`, since an edit block would have to quote the old line. The
   numbers are the lines' at 8efc1e7. No commit of this branch has touched those files. Each command replaces whole
   lines and adds or removes none.
3. **The words put in a name's place:** "yakshaver's content pack" for that repository, "a third private repository" in
   the comparison spec, which already speaks of "the two private repositories", and "a repository's name" where a name
   was only an example. The two tests cite "brand spec LIC-3", the spec they already named by its repository.
4. **The files `setup` writes are blocks here,** copied from the trial, so that they are approved with the rest. Running
   `setup` afterward changes nothing in them, and marks the two hooks as executable. `package-lock.json` is npm's.
5. **`scripts/commit-hook.test.mjs` keeps its name.** What is left in it still tests what turns the hooks on.
6. **The settings file keeps one word a line** in its two long lists, so a pull request shows each word added.
7. **The pull request's description** gives the owner's steps after the merge: `npm ci` in the main checkout on each
   machine, then a commit with a bad message there, which must be refused; the text of the brand files and the title of
   the sync's pull requests, changed at their source; and, if they like, `yak project carry-remove /.husky/_/` on
   each machine.

## Review focus

- A name left behind that the check accepts. No test can hold the names, so Task 1's search looks for them, typed from
  the work item's record. It is run again in Task 5, on the commits and the pull request's text too.
- A word dropped from the lists that only a commit message needs, which `check` does not show. Task 2 moves every word
  but one, which the trial tried in a message.
- More files skipped than meant. Task 2 compares the number the check prints with the files the spec names.
- CI passing where it should fail. No test here can show that, so the live check does.

### Task 1: The names of private repositories

**Implements:** NAME-1, NAME-2, NAME-2a, NAME-3, DONE-4, GUIDE-3

**Test:** `node --test scripts/publishing.test.mjs scripts/readme.test.mjs scripts/contributing.test.mjs`

**Files:** `scripts/publishing.test.mjs`, `scripts/readme.test.mjs`, `scripts/contributing.test.mjs`,
`CONTRIBUTING.md`, and the nine specs and plans of Step 4

**Interfaces:**
- Consumes: nothing from another task.
- Produces: a tree in which 2.0.0 refuses no word, which Task 2's check needs.

- [ ] **Step 1: Write the failing test**

The first two files are given whole, and differ from today's in one test's title each.

```js path=scripts/publishing.test.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { test } from 'node:test';

import { READERS } from './lib/readers.mjs';
import {
  MAIN_DIR,
  manifest,
  npm,
  PACKAGE_DIRS,
  PUBLISHER,
  publishFailed,
  REGISTRY,
  releaseLines,
  RELEASES,
  ROOT,
  TARGETS,
} from './lib/run.mjs';

/** The script that publishes, and tries the publishing. */
const SCRIPT = join(ROOT, 'scripts', 'dry-run-publish.mjs');

/**
 * Runs the script with the environment given, and no marker of the publishing job unless it is given one.
 *
 * @param {readonly string[]} args - The script's arguments.
 * @param {Record<string, string>} [env] - What to add to the environment.
 * @returns {import('node:child_process').SpawnSyncReturns<string>} How it ended.
 */
const script = (args, env = {}) => {
  const { YAK_ANALYZER_PUBLISHING_JOB: _marker, ...rest } = process.env;

  return spawnSync(process.execPath, [SCRIPT, ...args], { encoding: 'utf8', env: { ...rest, ...env } });
};

test('a failed publish points at npm\'s reason, the token a new package needs, and a refusal as already published (spec LAG-5)', () => {
  const message = publishFailed('@dabay6/yak-reader-python@0.1.0');

  for (const said of [
    'npm could not publish @dabay6/yak-reader-python@0.1.0;',
    'npm\'s reason is in the lines above',
    'the usual cause is a token not allowed to publish it',
    'under "The readers\' releases" in CONTRIBUTING.md',
    'already published',
    'run the job again some minutes later',
    'fix the release in the next version',
    'put it right and run the job again',
  ]) {
    assert.ok(message.includes(said), said);
  }

  assert.ok(readFileSync(join(ROOT, 'CONTRIBUTING.md'), 'utf8').includes('\n### The readers\' releases'));
});

test('the publishing way is refused outside the publishing job, before anything is read or sent (spec CI-5)', () => {
  const refused = script(['--all', '--publish']);

  assert.equal(refused.status, 1);
  assert.equal(refused.stdout, '');
  assert.equal(refused.stderr, 'only the publishing job of the workflow publishes; run this script without --publish for a dry run\n');
});

test('a marker that is not exactly the publishing job\'s is refused too', () => {
  assert.equal(script(['--publish'], { YAK_ANALYZER_PUBLISHING_JOB: '1' }).status, 1);
});

test('an argument the script does not know stops it', () => {
  const stopped = script(['--force']);

  assert.equal(stopped.status, 1);
  assert.match(stopped.stderr, /^unknown argument --force; /u);
});

test('the packages are published platform packages first and the main package last (spec PUB-4)', () => {
  assert.equal(PACKAGE_DIRS.length, 6);
  assert.equal(PACKAGE_DIRS.at(-1), MAIN_DIR);
  assert.deepEqual(PACKAGE_DIRS.slice(0, 5).map((dir) => basename(dir)), TARGETS);
});

test("the analyzer's release is published first, then each reader's on its own, each tagged with its name and version (yak-graph spec VERS-2)", () => {
  assert.deepEqual(
    RELEASES.map(({ dirs, tag }) => ({ dirs, tag })),
    [
      { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
      ...READERS.map(({ component, dir }) => ({ dirs: [dir], tag: `${component}-v${manifest(dir).version}` })),
    ]
  );
});

test("each release's line names only the packages of that release the run published (spec PUB-13)", () => {
  const published = new Map([
    ['v1.2.0', ['@dabay6/yak-analyzer-linux-x64', '@dabay6/yak-analyzer']],
    ['yak-reader-csharp-v0.3.0', ['@dabay6/yak-reader-csharp']],
  ]);

  assert.deepEqual(releaseLines(published, false), {
    'v1.2.0':
      'Published to npm by one run of the job: @dabay6/yak-analyzer-linux-x64, @dabay6/yak-analyzer. No token was stored for this run, so they were published by trusted publishing.',
    'yak-reader-csharp-v0.3.0':
      'Published to npm by one run of the job: @dabay6/yak-reader-csharp. No token was stored for this run, so they were published by trusted publishing.',
  });
  assert.equal(
    releaseLines(published, true)['yak-reader-csharp-v0.3.0'],
    'Published to npm by one run of the job: @dabay6/yak-reader-csharp. A token was stored for this run, so it does not show which way npm took.'
  );
  assert.deepEqual(releaseLines(new Map(), false), {});
});

test('no package ships a brand file: no image, nothing from docs/brand and no brand notice (brand spec LIC-3)', () => {
  for (const dir of PACKAGE_DIRS) {
    const packed = npm('npm', ['pack', '--dry-run', '--json', '--ignore-scripts'], { cwd: dir });

    assert.equal(packed.status, 0, `${basename(dir)}: ${packed.stderr}`);

    const paths = JSON.parse(packed.stdout)[0].files.map(({ path }) => path);

    assert.ok(paths.includes('package.json'), basename(dir));

    for (const path of paths) {
      assert.doesNotMatch(path, /(?:^|\/)(?:docs|brand)\/|\.(?:svg|png|ico)$|NOTICE/iu, `${basename(dir)} ships ${path}`);
    }
  }
});

test('the targets are the folders under npm/platforms', () => {
  assert.deepEqual([...TARGETS].sort(), readdirSync(join(ROOT, 'npm', 'platforms')).sort());
});

test('the npm that publishes is one exact version of 11.5.1 or later that runs on Node 22.18 (spec CI-5)', () => {
  const [, major, minor, patch] = /^npm@(\d+)\.(\d+)\.(\d+)$/u.exec(PUBLISHER).map(Number);

  assert.equal(major, 11);
  assert.ok(minor > 5 || (minor === 5 && patch >= 1));
});

test('every command names npmjs.com as the registry of the scope', () => {
  assert.equal(REGISTRY, '--@dabay6:registry=https://registry.npmjs.org/');
});
```

```js path=scripts/readme.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { MAIN_DIR, manifest, ROOT } from './lib/run.mjs';

/** The README's text. */
const readme = readFileSync(join(ROOT, 'README.md'), 'utf8').replaceAll('\r\n', '\n');

test('the README says how to install and run the released binary (spec DOC-1)', () => {
  assert.ok(readme.includes('\n## Install\n'));
  assert.ok(readme.includes(`npm install ${manifest(MAIN_DIR).name}\n`));
  assert.ok(readme.includes('npx yak-analyzer --version\n'));
});

test('its status says the analyzer reports the five dead-code kinds, new or inherited (dead-code spec DOC-1)', () => {
  assert.ok(readme.includes('`yak-analyzer audit` reports the five dead-code kinds'));
  assert.ok(readme.includes('marks each finding new or unchanged'));
  assert.ok(readme.includes('`yak-analyzer graph` prints what it read'));
  assert.ok(!readme.includes('no findings yet'));
});

test('it says that duplication reads Vue template markup and plain CSS besides TypeScript and JavaScript (Vue templates and CSS spec TELL-6)', () => {
  assert.ok(readme.includes('**TypeScript and JavaScript,** and for duplication Vue template markup and plain CSS'));
  assert.ok(!readme.includes('TypeScript and JavaScript only'));
});

test('it names the oldest git the analyzer reads a project with, and a base in a partial clone (spec DEP-2, dead-code COMMIT-2)', () => {
  assert.ok(readme.includes('`git` 2.15 or later on the `PATH`'));
  assert.ok(readme.includes('a partial clone needs git 2.44 or later'));
});

test('it says a run that reads only the working tree starts no git, when it reads through git, and the system file it does not read (entry points at fallow\'s time spec WT-4, WT-8, WT-11)', () => {
  assert.ok(readme.includes('MCP tools that answer them) starts no git and needs none.'));
  assert.ok(readme.includes('`YAK_ANALYZER_READ_THROUGH_GIT=1`\nmakes every run read through git.'));
  assert.ok(readme.includes('One known limit: the system settings file is read only where'));
});

test('it says what to remove on a machine that maps the scope to another registry (spec NAME-2a)', () => {
  assert.ok(readme.includes('npm config delete @dabay6:registry --location=user\n'));
});

test('it says the analyzer reads other languages through readers, and what it trusts them with (yak-graph spec AMD-1)', () => {
  assert.ok(readme.includes('through reader programs for other\nlanguages'));
  assert.ok(readme.includes('The programs it may start are `git` and the reader programs a store\'s hand-off file\n  names.'));
  assert.ok(readme.includes('A reader it starts is trusted not to run the project\'s code or use the network'));
  assert.ok(readme.includes('the file is trusted as yakshaver\'s tool installs are'));
  assert.ok(!readme.includes('- Analyze other languages.'));
  assert.ok(!readme.includes('The one program it may start is `git`.'));
});

test('it names Python among the languages a store is read in, through a reader (yak-graph Python spec DOC-1)', () => {
  assert.ok(readme.includes('in C#, SQL\nand Python as well as TypeScript and JavaScript'));
  assert.ok(readme.includes('such as the C#, SQL and Python readers in `readers/`'));
});

test('it opens with the logo, light or dark to match the reader\'s theme, from the synced brand files (brand-assets item)', () => {
  const top = readme.slice(0, readme.indexOf('\n## '));

  assert.ok(top.includes('<picture>'));
  assert.ok(top.includes('<source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo/yak-mark-dark.svg">'));
  assert.ok(top.includes('src="docs/brand/logo/yak-mark-light.svg"'));
  assert.match(top, /<img [^>]*alt="[^"]+"/u);
});

test('its license section says the brand files are not under the MIT license and points to their notice (brand spec LIC-3)', () => {
  const license = readme.slice(readme.indexOf('\n## License\n'));

  assert.ok(license.includes('[docs/brand/NOTICE.md](docs/brand/NOTICE.md)'));
});
```

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
    'correct the spelling alone, in an ordinary commit',
=======
    'in an ordinary commit that changes nothing else in it: to correct the spelling alone',
    'to take out the name of a private repository, which a description replaces',
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/publishing.test.mjs scripts/readme.test.mjs scripts/contributing.test.mjs`
Expected: FAIL, one test, the one on the spelling gate: the guide does not name the second case yet.

- [ ] **Step 3: Say when an approved document may change**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
Check a new spec or plan before asking for its approval. When the check comes to refuse a misspelling or
a British spelling in an approved one whose work has merged, correct the spelling alone, in an ordinary
commit, and change nothing else in it. One whose work is still open needs the owner's correction
instead, which `yak work correct` asks for.
=======
Check a new spec or plan before asking for its approval. An approved one whose work has merged changes in
two cases only, each in an ordinary commit that changes nothing else in it: to correct the spelling alone,
when the check comes to refuse a misspelling or a British spelling, and to take out the name of a private
repository, which a description replaces. One whose work is still open needs the owner's correction
instead, which `yak work correct` asks for.
>>>>>>> replace
```

- [ ] **Step 4: Replace the lines in the specs and plans**

```bash
sed -i -f /dev/stdin docs/plans/2026-11-17-comparison-3-run.md <<'EOF'
31c\
- Every run is on the pinned commits: yakshaver `2a5406ff`, and three private repositories at `5a7e747a`,
32c\
  `bacfb9db` and `677cb740` (CMP-1).
1512c\
Expected: each run exits 0. The second private repository's `scripts/check-ci-gates.mjs` is no longer reported; no
EOF
sed -i -f /dev/stdin docs/plans/2026-12-04-yak-graph-12-attribute-routes.md <<'EOF'
68c\
11. **The generic pack's rules for ASP.NET (RULE-15)** belong to yakshaver's content pack, through the work item this
EOF
sed -i -f /dev/stdin docs/plans/2026-12-04-yak-graph-9-readers-release.md <<'EOF'
6c\
and its content pack is filed there.
34c\
- What is owed goes to yakshaver and its content pack through a work item this item opens in each, and not
78c\
    yakshaver's content pack for OWED-2, each listing what the spec says goes there, and naming the published
1851c\
### Task 5: What is owed, filed in yakshaver and its content pack
1860c\
yakshaver's content pack listing OWED-2's (the readers as pinned tools, `@dabay6/yak-reader-csharp` and
1876c\
- [ ] **Step 2: File the content pack's item**
1878c\
From a checkout of yakshaver's content pack:
1884c\
Expected: a new item in the content pack's queue, whose description lists OWED-2's three parts, the two
EOF
sed -i -f /dev/stdin docs/plans/2026-12-10-yak-graph-python-3-release.md <<'EOF'
5c\
engine and the pack owe to yakshaver and its content pack.
71c\
10. **OWE-1 and OWE-2 are opened as queued work items** in yakshaver and its content pack, from their
2614c\
**Check:** the owner reads the two queued work items, in yakshaver and its content pack, and runs `impact` on
2623c\
- Produces: a queued work item in yakshaver and one in its content pack; a ruling on this task with TST-5's
2638c\
- [ ] **Step 2: Open OWE-2 in yakshaver's content pack**
2641c\
cd ../<the content pack's checkout>
EOF
sed -i -f /dev/stdin docs/specs/2026-11-15-dead-code-comparison-design.md <<'EOF'
132c\
- **CMP-2** The named repositories and roots are the live check's: yakshaver, a third private repository with its web
193c\
  of the same root. The live check set fallow's root counts for the third private repository and the smaller private
224c\
  repository and the sub-folder, as `<repository>-web` is). A repository's `judged.md` covers all its
256c\
    and 2 store members in the third private repository, among others). Each is listed by kind and count, so the owner
EOF
sed -i -f /dev/stdin docs/specs/2026-11-30-yak-graph-first-slice-design.md <<'EOF'
70c\
pack once yak-graph is proven against them (yakshaver's content pack).
726c\
- **OWED-2** These go to yakshaver's content pack, through a work item this item opens there: the readers as
EOF
sed -i -f /dev/stdin docs/specs/2026-12-06-yak-graph-python-reader-design.md <<'EOF'
515c\
- **OWE-2** These go to yakshaver's content pack, through a work item this item opens there: the Python reader as a
EOF
sed -i -f /dev/stdin docs/specs/2026-12-13-entry-points-at-fallow-time-design.md <<'EOF'
503c\
and the split are in `judged-pace-pr2-windows.md` and in the notes on one root's miss, in the item's report
EOF
sed -i -f /dev/stdin docs/specs/2026-12-14-conventional-commits-check-design.md <<'EOF'
240c\
  scope, a repository's name) goes on the list. A misspelling found that way does not; the plan lists them.
EOF
git diff --stat -- docs
```
Expected: 9 files, 27 insertions and 27 deletions.

- [ ] **Step 5: Search for the names**

`NAMES` is typed at the terminal, from the owner's decisions on the work item's record, joined by `|`. It is written
in no file.

```bash
git grep -niE "$NAMES" -- ':!docs/brand'
git ls-files -- ':!docs/brand' | grep -iE "$NAMES"
```
Expected: nothing from either.

- [ ] **Step 6: Check, and commit**

```bash
node --test scripts/publishing.test.mjs scripts/readme.test.mjs scripts/contributing.test.mjs
npm run spell
git add CONTRIBUTING.md docs scripts
git commit -m "docs: take out the names of private repositories"
```
Expected: every test passes, 0 spelling issues, and one commit of 13 files.

### Task 2: The package, its settings and its hooks

**Implements:** SETUP-1, SETUP-2, SETUP-3, SETUP-4, HOOK-1, WORD-1, WORD-2, WORD-3, WORD-4, WORD-5, WORD-6, TEST-1, TEST-2, DONE-2, DONE-3

**Test:** `node --test scripts/commit-hook.test.mjs && npx --no-install dabay6-commit-config check`

**Files:** `package.json`, `package-lock.json` (written by npm), `commit-config.jsonc`, `cspell.config.mjs`,
`.githooks/`, `scripts/commit-hook.test.mjs`; deleted: `commitlint.config.mjs`, `commitlint.config.test.mjs`,
`cspell.json`, `.cspell/`, `.husky/commit-msg`, `scripts/spelling.test.mjs`

**Interfaces:**
- Consumes: Task 1's tree, which holds none of the names.
- Produces: `npx --no-install dabay6-commit-config check`, which Tasks 3 to 5 run, and the two hooks, which check
  every later commit.

- [ ] **Step 1: Write the failing test, and delete the tests of what goes**

```js path=scripts/commit-hook.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

test('the root package is private, depends on the commit config alone, pinned exactly, and turns its hooks on when installed (commit-config spec SETUP-1, SETUP-2, HOOK-1)', () => {
  const root = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8'));

  assert.equal(root.private, true);
  assert.equal(root.scripts.prepare, 'dabay6-commit-config hooks');
  assert.equal(root.dependencies, undefined);
  assert.deepEqual(Object.keys(root.devDependencies), ['@dabay6/commit-config']);
  assert.match(root.devDependencies['@dabay6/commit-config'], /^\d+\.\d+\.\d+$/u);
});
```

```js edit delete path=commitlint.config.test.mjs
```

```js edit delete path=scripts/spelling.test.mjs
```

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/commit-hook.test.mjs && npx --no-install dabay6-commit-config check`
Expected: FAIL: `prepare` is `husky`.

- [ ] **Step 3: Put the package's setup in the old one's place**

```json path=package.json
{
  "private": true,
  "description": "The package that checks the commits and the spelling: the analyzer, its launcher and its scripts need none.",
  "scripts": {
    "prepare": "dabay6-commit-config hooks"
  },
  "devDependencies": {
    "@dabay6/commit-config": "2.0.0"
  }
}
```

```jsonc path=commit-config.jsonc
{
  "$schema": "./node_modules/@dabay6/commit-config/settings.schema.json",
  // Words more than one file uses, or a commit message is likely to. No `britishWords` goes beside this list, since it
  // would allow a British spelling everywhere: one is allowed below, for the file that needs it (CONTRIBUTING.md).
  "words": [
    "asname",
    "autorelease",
    "autotests",
    "bstr",
    "cacheinfo",
    "callees",
    "clippy",
    "CPLX",
    "Deque",
    "dirwalk",
    "EDITMSG",
    "elts",
    "esbuild",
    "ETARGET",
    "executesql",
    "fastapi",
    "feff",
    "filetime",
    "FIXT",
    "fract",
    "fsmonitor",
    "gitdir",
    "hexdigit",
    "hostless",
    "ignorecase",
    "jsonschema",
    "kwonlyargs",
    "libc",
    "lockfiles",
    "manylinux",
    "modelcontextprotocol",
    "msvc",
    "NOSYSTEM",
    "npmjs",
    "NTFS",
    "NVARCHAR",
    "objectformat",
    "onbranch",
    "oneshot",
    "partialclone",
    "pathspec",
    "peekable",
    "posonlyargs",
    "preciousobjects",
    "precompose",
    "PTEST",
    "pycache",
    "pypa",
    "pypi",
    "pyproject",
    "pytest",
    "PYTHONPATH",
    "quasis",
    "refstorage",
    "reftable",
    "reindented",
    "rela",
    "replacen",
    "rgignore",
    "rmcp",
    "rposition",
    "rsplit",
    "rustup",
    "sarif",
    "serde",
    "setuptools",
    "slnx",
    "stylesheet",
    "subpaths",
    "tlsv",
    "unguessed",
    "unsubscripted",
    "untimed",
    "UPTODATE",
    "USERPROFILE",
    "usize",
    "vararg",
    "vitest",
    "worktreeconfig",
    "xunit",
    "yakshaver"
  ],
  // Copied from elsewhere, and corrected only there.
  "skip": ["docs/brand/**", "tests/hand-off/hand-off-1.schema.json", "tests/sarif/sarif-schema-2.1.0.json"],
  "exceptions": [
    // The documents quote code of every language here, and name crates no other file does. Commit messages are not
    // checked against these words.
    {
      "files": ["docs/plans/**", "docs/specs/**"],
      "dictionaries": ["csharp", "css", "node", "python", "rust", "sql"],
      "words": [
        "abababababababababababababababab",
        "ababababababababababababababababa",
        "Abouelhoda",
        "acmeshared",
        "ahash",
        "APFS",
        "arraydeque",
        "arrayvec",
        "autocfg",
        "axxb",
        "babababababababababababababababab",
        "branchmatch",
        "bumpalo",
        "bytecount",
        "clru",
        "codegraph",
        "codemod",
        "commitgraph",
        "componentless",
        "Condvar",
        "corasick",
        "cpufeatures",
        "dashmap",
        "Datalog",
        "dedented",
        "defmt",
        "destructures",
        "dioux",
        "displaydoc",
        "dragonbox",
        "dumpbin",
        "eabababababababababababababababa",
        "eabababababababababababababababab",
        "elsewise",
        "fastrand",
        "finalbody",
        "foldhash",
        "frontmatter",
        "FSMN",
        "Gcrsa",
        "getrandom",
        "gitoxide",
        "graphify",
        "Guids",
        "halfbrown",
        "hasconfig",
        "hashbrown",
        "hashlink",
        "hashtable",
        "holderless",
        "Hostx",
        "icase",
        "indexmap",
        "itoa",
        "Kurtz",
        "kwarg",
        "Linq",
        "litemap",
        "matchdupes",
        "Mediat",
        "memchr",
        "memmap",
        "micromap",
        "mkfifo",
        "msvcp",
        "multiformat",
        "myfixtures",
        "newthing",
        "NOLOGO",
        "nonmax",
        "normpath",
        "nosuch",
        "notarget",
        "notcontains",
        "objdump",
        "oddn",
        "Ohlebusch",
        "orelse",
        "otool",
        "outref",
        "packetline",
        "passwordless",
        "pastey",
        "pgid",
        "pnpmfile",
        "prodash",
        "refspec",
        "Remel",
        "repositoryformatversion",
        "retime",
        "retimed",
        "retimes",
        "revwalk",
        "rollups",
        "rsplitn",
        "rustflags",
        "rustix",
        "rustversion",
        "schemars",
        "SCIP",
        "scopeguard",
        "sdir",
        "simdutf",
        "siphasher",
        "smallvec",
        "smawk",
        "sqlproj",
        "SRCROOT",
        "srcx",
        "styl",
        "synstructure",
        "Taildrop",
        "Tarjan",
        "Texter",
        "thiserror",
        "threadflow",
        "tinystr",
        "tinyvec",
        "trepositoryformatversion",
        "typenum",
        "tzdb",
        "ucrtbase",
        "unawaited",
        "unbuilt",
        "unjudged",
        "unrooted",
        "unskipped",
        "UNTR",
        "vcruntime",
        "vsimd",
        "vswhere",
        "walkdir",
        "wasip",
        "xbfx",
        "zerocopy",
        "zerofrom",
        "zerotrie",
        "zerovec",
        "zmij"
      ]
    },
    // It names the spellings the British list refuses.
    {
      "files": ["docs/specs/2026-12-14-conventional-commits-check-design.md"],
      "britishWords": ["cancelled", "colour", "labelled"]
    },
    // It names two spellings found in old commit messages.
    {
      "files": ["docs/plans/2026-12-15-conventional-commits-check.md"],
      "britishWords": ["behaviours", "spelt"]
    },
    // `notifications/cancelled` is MCP's own name.
    {
      "files": ["docs/plans/2026-12-12-mcp-server-1-server-and-four-tools.md"],
      "britishWords": ["cancelled"]
    },
    // Its work is still open. Once it has merged, the spelling is corrected and this entry goes, but for MCP's own
    // `notifications/cancelled` (commit-config spec WORD-4).
    {
      "files": ["docs/specs/2026-12-12-mcp-server-design.md"],
      "britishWords": ["behaviour", "cancelled", "cancelling"]
    },
    // The words of the next two entries would hide a real mistake in another document, so the documents' list does not
    // hold them. These are misspelled on purpose, as a test's input, or by the publisher of the SARIF schema.
    {
      "files": [
        "docs/plans/2026-11-12-reading-4-resolve.md",
        "docs/plans/2026-11-14-dead-code-4-audit.md",
        "docs/plans/2026-12-01-yak-graph-3-impact.md",
        "docs/plans/2026-12-03-yak-graph-6-readers.md",
        "docs/plans/2026-12-04-yak-graph-11-dotnet-readers.md",
        "docs/specs/2026-11-11-reading-a-project-design.md"
      ],
      "words": ["fooo", "SELEC", "suprression", "tems"]
    },
    // Possessives in the names of tests, which can hold no apostrophe.
    {
      "files": [
        "docs/plans/2026-11-12-reading-2-file-list-packages.md",
        "docs/plans/2026-11-12-reading-3-imports.md",
        "docs/plans/2026-11-12-reading-5-pages.md",
        "docs/plans/2026-11-13-dead-code-1-entry-points.md",
        "docs/plans/2026-11-17-comparison-4-decision.md",
        "docs/plans/2026-12-01-duplication-vue-templates-and-css-1-css.md",
        "docs/plans/2026-12-02-duplication-vue-templates-and-css-2-markup.md",
        "docs/plans/2026-12-04-yak-graph-12-attribute-routes.md",
        "docs/plans/2026-12-13-read-working-tree-without-git.md"
      ],
      "words": ["aspnets", "copys", "jsons", "pnpms", "repositorys"]
    },
    {
      "files": ["LICENSE"],
      "words": ["Remel"]
    },
    {
      "files": ["scripts/fixtures/npm-etarget.json"],
      "words": ["notarget"]
    }
  ]
}
```

```js path=cspell.config.mjs
// Written by @dabay6/commit-config, which replaces any change made here. Settings go in commit-config.jsonc.
import { cspellConfig } from '@dabay6/commit-config/cspell';

export default await cspellConfig(import.meta.dirname);
```

```sh path=.githooks/commit-msg
#!/bin/sh
# Written by @dabay6/commit-config, which replaces any change made here. Settings go in commit-config.jsonc.
check=node_modules/@dabay6/commit-config/bin/dabay6-commit-config.mjs

if ! command -v node >/dev/null 2>&1; then
  echo "Node is needed to check this commit: install Node, then commit again." >&2
  exit 1
fi

if [ ! -f "$check" ]; then
  echo "@dabay6/commit-config is not installed in this checkout: run \`npm ci\` in its root, then commit again." >&2
  exit 1
fi

exec node "$check" message "$1"
```

```sh path=.githooks/pre-commit
#!/bin/sh
# Written by @dabay6/commit-config, which replaces any change made here. Settings go in commit-config.jsonc.
check=node_modules/@dabay6/commit-config/bin/dabay6-commit-config.mjs

if ! command -v node >/dev/null 2>&1; then
  echo "Node is needed to check this commit: install Node, then commit again." >&2
  exit 1
fi

if [ ! -f "$check" ]; then
  echo "@dabay6/commit-config is not installed in this checkout: run \`npm ci\` in its root, then commit again." >&2
  exit 1
fi

exec node "$check" staged
```

```text path=.githooks/.gitattributes
# Written by @dabay6/commit-config, which replaces any change made here. Settings go in commit-config.jsonc.
commit-msg text eol=lf
pre-commit text eol=lf
```

```js edit delete path=commitlint.config.mjs
```

```json edit delete path=cspell.json
```

```text edit delete path=.cspell/project-words.txt
```

```text edit delete path=.cspell/document-words.txt
```

```sh edit delete path=.husky/commit-msg
```

- [ ] **Step 4: Install it, and run its setup**

```bash
npm install
npx --no-install dabay6-commit-config setup
git status --short
grep '"resolved"' package-lock.json | grep -vc 'https://registry.npmjs.org/'
git config core.hooksPath
```
Expected: `setup` writes none of the files again and marks both hooks as executable. What it lists as left to do is
this task's commit and Task 3's, and an old `.husky/`, of which only husky's ignored folder is left. The status shows
only this task's files, then `0` packages from another registry, then `.githooks`.

- [ ] **Step 5: Run the test, and count what is skipped**

```bash
git add -A
node --test scripts/commit-hook.test.mjs && npx --no-install dabay6-commit-config check
git ls-files | grep -cE '^docs/brand/|^tests/hand-off/hand-off-1\.schema\.json$|^tests/sarif/sarif-schema-2\.1\.0\.json$|(^|/)(package-lock\.json|Cargo\.lock|CHANGELOG\.md|\.gitignore)$|^commit-config\.jsonc$'
```
Expected: the test passes, the check says `Setup problems: 0.` and `problems: 0`, and the number it skipped is the
number the last command prints, 19.

- [ ] **Step 6: Commit, through the new hooks**

```bash
git commit -m "build: move to version 2 of the commit config"
```
Expected: one commit.

- [ ] **Step 7: See both hooks refuse**

```bash
printf 'The colour is wrong.\n' > notes.md && git add notes.md && git commit -m "docs: add a note"
git rm -q --cached notes.md && rm notes.md
git commit --allow-empty -m "Add a note"
git status --short && git log -1 --format=%s
```
Expected: the first commit is refused, naming `notes.md`, `colour` and `color`. The last is refused for its type. Then
a clean tree, and Step 6's commit is still the newest.

### Task 3: CI and Dependabot

**Implements:** CI-1, CI-2, TEST-1, TEST-2

**Test:** `node --test scripts/workflow.test.mjs scripts/release-settings.test.mjs scripts/dependabot.test.mjs`

**Files:** `.github/workflows/ci.yml`, `.github/dependabot.yml`, `scripts/workflow.test.mjs`,
`scripts/release-settings.test.mjs`, `scripts/dependabot.test.mjs`

**Interfaces:**
- Consumes: Task 2's package.
- Produces: the `Commit messages` job with one check, which the live check reads on the pull request.

- [ ] **Step 1: Write the failing tests**

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
test("the commit messages job checks a pull request's commits from the base branch, and publishes nothing (commits spec CHECK-1 to CHECK-4, CHECK-6)", () => {
  const commits = job('commits').replaceAll('\r\n', '\n');

  for (const said of [
    '\n    name: Commit messages\n',
    "\n    if: github.event_name == 'pull_request'\n",
    '\n    runs-on: ubuntu-24.04\n',
    '\n          fetch-depth: 0\n',
    '\n          persist-credentials: false\n',
    '\n          node-version: 22.18.0\n',
    '\n          package-manager-cache: false\n',
    'npm ci --ignore-scripts',
    'npm run test:commits',
    'npx --no-install dabay6-commit-check',
  ]) {
    assert.ok(commits.includes(said), said);
  }

  for (const absent of ['upload-artifact', 'permissions:', 'secrets.', 'environment:', 'needs:']) {
    assert.ok(!commits.includes(absent), absent);
  }
});

test('the commit messages job checks the spelling too, and each of its checks runs once the packages are installed, whatever another found (spelling spec CI-1, CI-2)', () => {
  const commits = job('commits').replaceAll('\r\n', '\n');
  const installed = commits.indexOf('\n      - id: packages\n        run: npm ci --ignore-scripts\n');

  assert.ok(installed >= 0, 'the step that installs the packages has an id');

  for (const command of ['npm run spell', 'npm run test:commits', 'npx --no-install dabay6-commit-check']) {
    const step = commits.indexOf(
      `\n        if: \${{ !cancelled() && steps.packages.outcome == 'success' }}\n        run: ${command}\n`
    );

    assert.ok(step > installed, command);
  }
});
=======
test("the commit messages job runs the commit config's one check on a pull request's whole history, and publishes nothing (commits spec CHECK-2, CHECK-3, CHECK-6; commit-config spec CI-1)", () => {
  const commits = job('commits').replaceAll('\r\n', '\n');

  for (const said of [
    '\n    name: Commit messages\n',
    "\n    if: github.event_name == 'pull_request'\n",
    '\n    runs-on: ubuntu-24.04\n',
    '\n          fetch-depth: 0\n',
    '\n          persist-credentials: false\n',
    '\n          node-version: 22.18.0\n',
    '\n          package-manager-cache: false\n',
    '\n      - run: npm ci --ignore-scripts\n',
    '\n        run: npx --no-install dabay6-commit-config check\n',
  ]) {
    assert.ok(commits.includes(said), said);
  }

  for (const absent of ['upload-artifact', 'permissions:', 'secrets.', 'environment:', 'needs:', 'npm run ']) {
    assert.ok(!commits.includes(absent), absent);
  }
});
>>>>>>> replace
```

```js edit path=scripts/release-settings.test.mjs
<<<<<<< find
test('pull requests move the Cargo pins, the actions, the Rust version and the commit check (spec PUB-7; commits spec PIN-3)', () => {
  const dependabot = read('.github/dependabot.yml');

  for (const ecosystem of ['cargo', 'github-actions', 'rust-toolchain', 'npm']) {
    assert.ok(dependabot.includes(`package-ecosystem: ${ecosystem}`), ecosystem);
  }

  assert.match(
    dependabot.replaceAll('\r\n', '\n'),
    /- package-ecosystem: npm\n {4}directory: \/\n {4}schedule:\n {6}interval: weekly\n(?: {4}#.*\n)* {4}groups:\n {6}commit-check:\n {8}patterns:\n {10}- "\*"\n/u,
  );
});
=======
test('pull requests move the Cargo pins, the actions, the Rust version and the commit config (spec PUB-7; commit-config spec CI-2)', () => {
  const dependabot = read('.github/dependabot.yml');

  for (const ecosystem of ['cargo', 'github-actions', 'rust-toolchain', 'npm']) {
    assert.ok(dependabot.includes(`package-ecosystem: ${ecosystem}`), ecosystem);
  }

  assert.match(
    dependabot.replaceAll('\r\n', '\n'),
    /- package-ecosystem: npm\n {4}directory: \/\n {4}schedule:\n {6}interval: weekly\n$/u,
  );
});
>>>>>>> replace
```

```js edit path=scripts/dependabot.test.mjs
<<<<<<< find
test('Dependabot moves the oxc crates together, in one pull request, and the resolver alone (spec DEP-3)', () => {
  const dependabot = read('.github/dependabot.yml');

  assert.match(
    dependabot,
    /- package-ecosystem: cargo\n(?: {4}.*\n)* {4}groups:\n {6}oxc:\n {8}patterns:\n {10}- "oxc_\*"\n {8}exclude-patterns:\n {10}- "oxc_resolver"\n/u,
  );
});

test('Dependabot proposes no new major version of cspell or commitlint (spelling spec PKG-3)', () => {
  const npm = read('.github/dependabot.yml').split('- package-ecosystem: npm\n')[1];

  assert.match(
    npm,
    /\n {4}ignore:\n {6}- dependency-name: "cspell"\n {8}update-types: \["version-update:semver-major"\]\n {6}- dependency-name: "@commitlint\/cli"\n {8}update-types: \["version-update:semver-major"\]\n/u,
  );
});
=======
test('Dependabot moves the oxc crates together, in one pull request, and the resolver alone (spec DEP-3)', () => {
  const dependabot = read('.github/dependabot.yml');

  assert.match(
    dependabot,
    /- package-ecosystem: cargo\n(?: {4}.*\n)* {4}groups:\n {6}oxc:\n {8}patterns:\n {10}- "oxc_\*"\n {8}exclude-patterns:\n {10}- "oxc_resolver"\n/u,
  );
});
>>>>>>> replace
```

- [ ] **Step 2: Run them to see them fail**

Run: `node --test scripts/workflow.test.mjs scripts/release-settings.test.mjs scripts/dependabot.test.mjs`
Expected: FAIL, two tests: the one on the commit messages job, and the one on what pull requests move.

- [ ] **Step 3: Run the one check, and drop the group and the exceptions**

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
  # Checks each commit a pull request brings, from the base branch as it stands to the pull request's head, with
  # the rules the commit-msg hook runs (commits spec CHECK-1 to CHECK-6), and the spelling of every file, here since
  # the packages are installed here and main already requires this job (spelling spec CI-1). It runs on pull
  # requests only, uploads nothing, and installs with no package's scripts. Once they are installed, each check
  # runs even when another failed, so one push shows every problem (spelling spec CI-2).
=======
  # Runs the commit config's check (commit-config spec CI-1): its setup, the spelling of every file, and the message of
  # each commit a pull request brings, from the base branch as it stands to the pull request's head. main already
  # requires this job by its name. It runs on pull requests only, uploads nothing, and installs with no package's
  # scripts. The check runs all three parts even when one fails, so one push shows every problem.
>>>>>>> replace
<<<<<<< find
      - id: packages
        run: npm ci --ignore-scripts
      - name: The spelling of every file
        if: ${{ !cancelled() && steps.packages.outcome == 'success' }}
        run: npm run spell
      - name: The commit config's tests
        if: ${{ !cancelled() && steps.packages.outcome == 'success' }}
        run: npm run test:commits
      - name: Each commit from the base branch to the head
        if: ${{ !cancelled() && steps.packages.outcome == 'success' }}
        run: npx --no-install dabay6-commit-check
=======
      - run: npm ci --ignore-scripts
      - name: The setup, the spelling of every file, and each commit from the base branch to the head
        run: npx --no-install dabay6-commit-config check
>>>>>>> replace
```

```yaml edit path=.github/dependabot.yml
<<<<<<< find
  - package-ecosystem: npm
    directory: /
    schedule:
      interval: weekly
    # The root package holds the commit check and the spelling check, and commitlint's packages are released
    # together (commits spec PIN-3), so they move in one pull request.
    groups:
      commit-check:
        patterns:
          - "*"
    # `@dabay6/commit-config` names the major versions it works with, so a person moves these two to a new one
    # with the release of it that asks for them (spelling spec PKG-3).
    ignore:
      - dependency-name: "cspell"
        update-types: ["version-update:semver-major"]
      - dependency-name: "@commitlint/cli"
        update-types: ["version-update:semver-major"]
=======
  # The root package holds the commit config alone, which checks the commits and the spelling.
  - package-ecosystem: npm
    directory: /
    schedule:
      interval: weekly
>>>>>>> replace
```

- [ ] **Step 4: Run them to see them pass, and commit**

```bash
node --test scripts/workflow.test.mjs scripts/release-settings.test.mjs scripts/dependabot.test.mjs
git add .github scripts
git commit -m "ci: run the commit config's one check"
```
Expected: every test passes, and one commit of 5 files.

### Task 4: The guide

**Implements:** GUIDE-1, GUIDE-2, GUIDE-3, GUIDE-4, TEST-2, DONE-1

**Test:** `node --test scripts/contributing.test.mjs`

**Files:** `CONTRIBUTING.md`, `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: Task 1's paragraph on approved documents, and Task 2's settings file and commands.
- Produces: nothing another task needs.

- [ ] **Step 1: Write the failing test**

````js edit path=scripts/contributing.test.mjs
<<<<<<< find
test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2)', () => {
=======
test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2; commit-config spec GUIDE-2, GUIDE-3)', () => {
>>>>>>> replace
<<<<<<< find
  for (const said of [
    'They need no\n  package beyond Node itself.',
    'for the commit check and the spelling check only',
    '`npm ci` once in each checkout or',
    'not from `.git/hooks`',
    '`.husky/_/`',
    '`yak project carry-add /.husky/_/`',
    "`yak project carry-add '!/node_modules/'`",
    'never decline',
    'from the main checkout into each worktree',
    '## Commits and pull requests',
    'in the imperative',
    '`build`, `revert`, `wip` and `deps`',
    'from 4 to 72 characters',
    'from 4 to 80 characters',
    'below the scissors line',
    'URLs, paths or commit',
    "Dependabot's commits are not checked",
    '`npx commitlint --from origin/main`',
    '`git commit --amend`',
    '`git push --force-with-lease`',
    'is under [Spelling](#spelling)',
    '`npm run test:commits`',
  ]) {
=======
  for (const said of [
    'They need no\n  package beyond Node itself.',
    'for the commit check\n  and the spelling check only',
    '`npm ci` once in each checkout and each new worktree',
    'a fresh clone checks no\n  commit, and a new worktree refuses every one',
    'before the move to version 2, which otherwise checks no commit',
    "`yak project carry-add '!/node_modules/'`",
    '## Commits and pull requests',
    'in the imperative',
    'https://github.com/dabay6/commit-config#a-commit-message',
    'The `pre-commit` hook checks the spelling of the files in each commit.',
    '`npx --no-install dabay6-commit-config check --from origin/main --to HEAD`',
    'https://github.com/dabay6/commit-config#fixing-a-refused-message',
    'is under [Spelling](#spelling)',
  ]) {
>>>>>>> replace
<<<<<<< find
test('the guide names the spelling gate, the last and the only one that needs npm ci, and says how a refused word is settled (spelling spec GATE-1, GUIDE-1, GUIDE-2)', () => {
=======
test('the guide names the spelling gate, the last and the only one that needs npm ci, and says how a refused word is settled (commit-config spec GUIDE-1, GUIDE-3, GUIDE-4)', () => {
>>>>>>> replace
<<<<<<< find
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
=======
    '"scripts/**/*.test.mjs" npx --no-install dabay6-commit-config check ```',
    'The last needs the npm packages, so run `npm ci` first; the others need none.',
    'CI runs the first six on all five targets',
    '`npx --no-install dabay6-commit-config check` once, on Linux, in the `Commit messages` job',
    'checks the spelling of every file git tracks',
    'A new file is checked only once `git add` has added it.',
    'has no `britishWords` of its own outside the exceptions',
    'goes in `words`, on a line of its own, in alphabetical order',
    'in the exception for `docs/plans` and `docs/specs`',
    'a `cspell:ignore` comment near the top of that file',
    'yak refuses an edit to any file that is not Markdown',
    'also needs `npx --no-install dabay6-commit-config setup`',
>>>>>>> replace
````

- [ ] **Step 2: Run it to see it fail**

Run: `node --test scripts/contributing.test.mjs`
Expected: FAIL, two tests: the one on how commits are checked, and the one on the spelling gate.

- [ ] **Step 3: Write the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
- npm packages for the commit check and the spelling check only: `@dabay6/commit-config`, commitlint,
  cspell and husky, pinned in the root `package.json`, with `package-lock.json` committed. Run
  `npm ci` once in each checkout or worktree: it installs them and, through husky, turns on the
  `commit-msg` hook. From then on git runs this clone's hooks from husky's folder,
  `.husky/_/`, not from `.git/hooks`. yak carries that
  folder from the main checkout into each worktree it makes, so run `npm ci` in the main checkout
  first. The carry is a setting of yak's in the main checkout's `yak.json`, not a file of the
  repository: on each machine, add it once with `yak project carry-add /.husky/_/` and
  `yak project carry-add '!/node_modules/'`, and check its `carry` list in that `yak.json`. A
  worktree made another way runs no hook until `npm ci` runs in it, and after a husky upgrade, run
  `npm ci` again in each older worktree. When yak offers to carry `.husky/_/`, never decline it:
  a decline turns the hook off on that machine for good. Where the packages are not installed, the hook refuses every commit and says to run
  `npm ci`.
=======
- The npm package [`@dabay6/commit-config`](https://github.com/dabay6/commit-config), for the commit check
  and the spelling check only, pinned in the root `package.json`, with `package-lock.json` committed. Run
  `npm ci` once in each checkout and each new worktree: it installs the package and turns on its two hooks,
  `commit-msg` and `pre-commit`, which git runs from `.githooks/`. Until it has run, a fresh clone checks no
  commit, and a new worktree refuses every one and says to run it. Run it once more in a checkout from
  before the move to version 2, which otherwise checks no commit. What happens on a branch from before the
  move is in [the package's README](https://github.com/dabay6/commit-config#moving-onto-the-package). On each
  machine, `yak project carry-add '!/node_modules/'`, run once, keeps yak from offering to copy that folder
  into the worktrees it makes.
>>>>>>> replace
<<<<<<< find
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
npm run spell
=======
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
npx --no-install dabay6-commit-config check
>>>>>>> replace
<<<<<<< find
processor, and `npm run spell` once, on Linux, in the `Commit messages` job. On each target it then
packs the npm packages, installs the packed files into a new folder with no registry to reach, and
runs the launcher there. The same steps run locally:
=======
processor, and `npx --no-install dabay6-commit-config check` once, on Linux, in the
`Commit messages` job. On each target it then packs the npm packages, installs the packed files into a
new folder with no registry to reach, and runs the launcher there. The same steps run locally:
>>>>>>> replace
<<<<<<< find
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
=======
`npx --no-install dabay6-commit-config check` checks the spelling of every file git tracks, in American
English, and that the package's setup is as it wrote it. The rules, and the words always allowed, are the
package's: [its README](https://github.com/dabay6/commit-config#what-it-checks) says them.
`commit-config.jsonc` adds the words that belong to this repository, and names the few files left out. A new
file is checked only once `git add` has added it.

A refused word is read, then settled:

- A misspelling or a British spelling is corrected. A British spelling stays only where it is a name someone
  else controls, where the text is about the word itself, or where it quotes someone else. It is then allowed
  for that file alone, by a `cspell:ignore` comment in it, or by `britishWords` in an exception for the file
  where the file cannot hold a comment or is an approved spec or plan. `commit-config.jsonc` has no
  `britishWords` of its own outside the exceptions, though the README and the refusal suggest one: it would
  allow the word in every file and every commit message.
- A correct word that more than one file uses, or that a commit message is likely to use, goes in `words`, on
  a line of its own, in alphabetical order.
- A correct word that only one file uses, such as a made-up name in a test, goes in a `cspell:ignore`
  comment near the top of that file, or, where the file cannot hold a comment, in `words` in an exception
  for it.
- A correct word in a spec or a plan goes in `words` in the exception for `docs/plans` and `docs/specs`, unless
  the repository's own `words` holds it. Commit messages are not checked against that exception. While a spec
  or a plan is being written, yak refuses an edit to any file that is not Markdown, so the word goes in a
  `cspell:ignore` comment in the document instead.
>>>>>>> replace
<<<<<<< find
An update of the package can refuse text that passed before. The update's own pull request settles it.
Where that text is an approved document whose work is still open, the update waits until the owner's
correction has merged.
=======
An update of the package can refuse text that passed before. The update's own pull request settles it.
Where that text is an approved document whose work is still open, the update waits until the owner's
correction has merged. A new major version also needs `npx --no-install dabay6-commit-config setup`, and the
files that writes committed in the same pull request.
>>>>>>> replace
<<<<<<< find
- Commits follow [Conventional Commits](https://www.conventionalcommits.org/):
  `type(scope): description`, in the imperative, with no trailing period. The `commit-msg` hook
  checks each message as it is written, and the `Commit messages` job checks each commit a pull
  request brings, both with `commitlint.config.mjs`:
  - the type is one of `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`, `ci`,
    `build`, `revert`, `wip` and `deps`;
  - the scope, when there is one, is in kebab-case;
  - the subject, after `type(scope): `, is from 4 to 72 characters, is not in PascalCase or upper
    case, and ends in neither a period nor white space;
  - every line after the first is empty or from 4 to 80 characters; git's `#` lines and
    everything below the scissors line are not checked;
  - cspell checks the spelling of every part, but not text in backticks, URLs, paths or commit
    hashes, and refuses British spellings;
  - merge commits, `fixup!`, `squash!` and `amend!` commits, git's own `Revert "…"` messages and
    Dependabot's commits are not checked.
=======
- Commits follow [Conventional Commits](https://www.conventionalcommits.org/):
  `type(scope): description`, in the imperative, with no trailing period. The `commit-msg` hook checks
  each message as it is written, and the `Commit messages` job checks each commit a pull request brings.
  The types, the limits and what is not checked are in
  [the package's README](https://github.com/dabay6/commit-config#a-commit-message), and change there.
- The `pre-commit` hook checks the spelling of the files in each commit.
>>>>>>> replace
<<<<<<< find
- To check a branch's commits before pushing, run `npx commitlint --from origin/main`. When a
  message is refused, write it again before committing; reword the last commit with
  `git commit --amend`; reword commits already pushed, or made on GitHub's website, from a checkout
  with `git rebase -i`, then `git push --force-with-lease`. What to do with a word
  cspell refuses is under [Spelling](#spelling); a word added to a list goes in the same pull request.
- The rules and the British spellings come from
  [`@dabay6/commit-config`](https://github.com/dabay6/commit-config), and change there. After moving
  its version or changing `commitlint.config.mjs`, run `npm run test:commits`. These tests are not
  among the gates, since only such a change can break them, and CI runs them on every pull request.
=======
- To check a branch's commits before pushing, run
  `npx --no-install dabay6-commit-config check --from origin/main --to HEAD`. The README says
  [how to fix a refused message](https://github.com/dabay6/commit-config#fixing-a-refused-message), one
  already pushed too. What to do with a refused word is under [Spelling](#spelling); a word added to
  `commit-config.jsonc` goes in the same pull request.
>>>>>>> replace
```

- [ ] **Step 4: Run every gate**

```bash
node --test scripts/contributing.test.mjs
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/dotnet/Readers.slnx
python -m unittest discover -s readers/python/tests -t readers/python
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
npx --no-install dabay6-commit-config check
```
Expected: all pass, the seven gates among them.

- [ ] **Step 5: Commit**

```bash
git add CONTRIBUTING.md scripts/contributing.test.mjs
git commit -m "docs: say how the commit config is used here"
```
Expected: one commit of 2 files.

### Task 5: Live check

**Implements:** NAME-3, NAME-4, DONE-1, DONE-3, DONE-4, DONE-5, DONE-6

**Check:** In a fresh clone of the branch where `npm ci` has run, a person makes three commits. One with the message
"Add a note" is refused, and the refusal names the missing type and links to the package's README. One that adds a file
with a British spelling is refused, and the refusal names the file, the line and the American spelling. The same file
with the spelling corrected, under a message with a type, is committed. They run the check, which says 0 setup problems
and 0 problems in the files, and run it again with `--from origin/main --to HEAD`, which passes every message of the
branch. Task 1's search, typed again from the record, finds none of the five names in the tracked files outside
`docs/brand/`, in the branch's name and commit messages before the push, or in the pull request's title and description
before it is opened. The description gives the owner's steps after the merge (decision 7) and names no private
repository. On the pull request, the `Commit messages` job passes, and its log shows the setup, the files and each
commit checked. No commit on the branch is of a type that releases anything.
