# Conventional Commits, checked when a commit is made and on each pull request: implementation plan

**Goal:** Refuse a commit message that breaks the owner's rules when it is written, through a husky
`commit-msg` hook, and refuse a pull request with such a commit, through a required CI job, both
running one commitlint config shaped for reuse.

**Architecture:** A folder of its own, `commit-config/`, holds the shared rules (a commitlint config,
its local plugin and the shared cspell settings) and names nothing of this project; the root holds
what is this project's: `commitlint.config.mjs`, which re-exports the shared config with this
project's help link, `cspell.json` with this project's word list, a private `package.json` with the
pinned packages, and husky's `.husky/commit-msg`. CI gains a `Commit messages` job that installs
with no scripts and checks the pull request's commits; Dependabot, release-please and
`CONTRIBUTING.md` gain what the spec asks of each, and yak's own carry setting gains husky's folder
(amendment 1).

**Spec:** docs/specs/2026-12-14-conventional-commits-check-design.md

**Implements:** RULE-1 to RULE-9, HOOK-1 to HOOK-4, CHECK-1 to CHECK-6, CONF-1 to CONF-5, PIN-1 to PIN-4, NOTE-1, DOC-1, DOC-2, TEST-1, TEST-1a, TEST-1b, TEST-2, TEST-3, HOOK-5, TEST-4, TEST-5, DOC-3

## Global constraints

- Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`, `ci`, `build`,
  `revert`, `wip`, `deps` (RULE-2).
- Scope in kebab-case (RULE-3). Subject 4 to 72 characters after `type(scope)!: `, the header's own
  length unchecked (RULE-4). Subject not PascalCase or upper case, no trailing period or white space
  (RULE-5). Body lines empty or 4 to 80 characters, `#` lines and everything from the scissors line
  skipped (RULE-6).
- cspell on type, scope, subject, header, body and footer, skipping backticks, URLs, paths and
  hashes, with yakshaver's `flagWords` (RULE-7, CONF-3).
- commitlint's default ignores stay on; Dependabot's commits are skipped by
  `Signed-off-by: dependabot[bot] <support@github.com>` (RULE-8).
- Pins, exact: `@commitlint/cli` and `@commitlint/config-conventional` 21.2.0,
  `commitlint-plugin-cspell` 0.9.3, `cspell` 10.3.3, `husky` 9.1.7 (PIN-1). Node 22.18.0 in CI
  (PIN-2, CHECK-3).
- The `Commit messages` job: pull requests only, `ubuntu-24.04`, `fetch-depth: 0`,
  `persist-credentials: false`, `npm ci --ignore-scripts`, from `origin/<base branch>` to
  `github.event.pull_request.head.sha`, no permission beyond the workflow's `contents: read`, no
  secret, no upload (CHECK-1 to CHECK-3, CHECK-6).
- Every action pinned to the hashes `ci.yml` already uses (CHECK-6, CI-4).

**Decisions (the session's calls, unless marked):**

- **The root `cspell.json` (owner, while planning).** CONF-4's cspell file sits at the root, as the
  spec says. The owner chose it knowing a root cspell file is a marker for yak's cspell stack: from
  this plan on, `yak stack check` and every plan's lint spell-check each changed file of this
  repository, not only commit messages. The root file therefore also ignores what is not prose
  (`node_modules`, `target`, `dist`, lockfiles, the word list itself).
- **The folder of CONF-1 is `commit-config/`:** `index.mjs` (the config), `plugin.mjs` (the custom
  rules), `cspell-settings.json` (the shared cspell settings; not named `cspell.json`, which would
  be a second marker), and `index.test.mjs` (TEST-1). The word list of CONF-4 is
  `.cspell/project-words.txt`, as in yakshaver.
- **Which rules are commitlint's own (Left to the builder).** RULE-4's lengths are commitlint's
  `subject-min-length` and `subject-max-length`: commitlint's `subject` is already the text after
  `type(scope)!: `, checked on yakshaver's install. RULE-5's case and period are `subject-case` and
  `subject-full-stop`. The plugin adds two: `subject-trailing-whitespace`, since the parser keeps a
  subject's trailing spaces (checked: `fix: ok  ` parses to the subject `ok  `), and
  `body-line-length`, which reads the raw message so it can skip `#` lines and the scissors.
- **One local plugin.** commitlint keeps a single plugin object, so `index.mjs` merges
  `commitlint-plugin-cspell`'s rules and its own into one, imported by the config file, so the
  plugins resolve from the config's own folder whatever folder commitlint is started in.
- **RULE-9's last lines** are commitlint's `Get help:` line, pointed by the root config at
  `CONTRIBUTING.md`'s commits section, which names the fixes (DOC-2). commitlint already prints each
  rule's name in brackets; its own length rules print the limit, and the plugin's rule prints the
  line's number and the length found. The root config is three lines, not CONF-5's one: it spreads
  the shared config and adds the link, and lifting the folder into a package still changes only its
  import line.
- **The word list,** seeded as CONF-4 says: cspell, with the shared settings, over the 621 commit
  messages on `main` that RULE-8 checks (no merge commits, no Dependabot's) flagged `yakshaver`,
  `untimed`, `unguessed`, `stylesheet`, `sarif`, `rmcp`, `pyproject`, `npmjs`, `fastapi`, `dabay`,
  `clippy` and two British spellings, `spelt` and `behaviours`. The terms go on the list; the two
  spellings do not, being exactly what `flagWords` refuses. `manylinux` and `commitlint`, which the
  check's own files use, are added: `manylinux` to the project's list, `commitlint` to the shared
  settings, since every project that takes them names it.
- **TEST-1 runs commitlint in a scratch git repository** whose `cspell.json` imports only the shared
  settings, so the shared config is tested with no word of this project's. TEST-1a runs it from the
  repository's root with the root config. Both start commitlint's own `cli.js` with Node, so the
  output RULE-9 asks for is what they read.
- **The tests' misspellings** are named in a `cspell:ignore` line at the top of each test file:
  the misspellings are the tests' input, and the line keeps them out of the word list.
- **The hook's test,** `scripts/commit-hook.test.mjs`, runs `.husky/commit-msg` with `sh` in a scratch
  folder, so it needs no npm package and the target jobs run it. It is skipped on Windows, whose
  runner's Node may find no `sh` on the path; git for Windows runs hooks with its own `sh`, which the
  live check of TEST-2 covers.
- **`changelog-sections` goes at the top of `release-please-config.json`,** beside
  `separate-pull-requests`, so every package's notes take it: the analyzer's and each reader's.
- **Dependabot's npm group** is named `commit-check`, with the pattern `*`, since the root package
  holds nothing else.
- **The root `package.json` has no `name` and no `type`.** It is never packed (`"private": true`), and
  every file it runs is `.mjs`.

## Review focus

- **cspell's config is found from the working folder.** commitlint-plugin-cspell checks with no file
  of its own, so cspell searches from the folder commitlint runs in. Checked on yakshaver's install:
  a `cspell.json` in the working folder, or a parent of it, is read. TEST-1a runs from the root, and
  the hook and CI run there too; TEST-1 runs in a scratch folder with its own `cspell.json`.
- **Edit mode strips git's comments and scissors before the parser.** Checked on yakshaver's
  install: a misspelled, overlong `#` line and a diff below the scissors pass with `--edit`. The
  plugin's `body-line-length` does not rely on it, and TEST-1 runs every comment and scissors case
  with `--edit`.
- **The base branch in CI.** With `fetch-depth: 0`, the checkout holds `origin/main`, and git lists
  the commits the head has and `main` has not. Task 4's test pins the command's form; TEST-3 proves
  it on a pull request.
- **The root `package.json` beside the packing.** `pack.mjs` packs from each package's own folder,
  and `dry-run-publish.mjs` publishes packed files, so neither reads the root package; the target
  jobs and the rehearsal prove it on this pull request (PIN-4).
- **A hook in a worktree with the tools missing.** `scripts/commit-hook.test.mjs` runs the hook with
  no `node_modules` and expects the `npm ci` line and a refusal.

### Task 1: The shared commit config, its tests and the packages it runs on

**Implements:** RULE-1, RULE-2, RULE-3, RULE-4, RULE-5, RULE-6, RULE-7, RULE-8, RULE-9, CONF-1, CONF-2, CONF-3, PIN-1, PIN-2, TEST-1

**Test:** `node --test commit-config/index.test.mjs`

**Files:** `commit-config/index.test.mjs`, `commit-config/index.mjs`, `commit-config/plugin.mjs`,
`commit-config/cspell-settings.json`, `package.json`, `package-lock.json` (made by `npm install`)

**Interfaces:**
- Consumes: commitlint 21.2.0's command line (`cli.js --config <file> --edit <file>`), its rule
  shape `(parsed, when, value) => [valid, message]`, and `commitlint-plugin-cspell`'s default
  export `{ rules }`.
- Produces: `commit-config/index.mjs`, whose default export is the commitlint config and which
  exports `TYPES`; `commit-config/cspell-settings.json`, which a cspell file imports; the root
  `package.json`'s script `test:commits` and its `prepare` script, `husky`.

- [ ] **Step 1: Write the failing test**

```js path=commit-config/index.test.mjs
// cspell:ignore chekc qwxzt zorbleflux frobnak colour
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';

/** The folder of the commit config. */
const HERE = import.meta.dirname;

/** commitlint's command line, as the repository installs it. */
const CLI = join(HERE, '..', 'node_modules', '@commitlint', 'cli', 'cli.js');

/** The commit config under test. */
const CONFIG = join(HERE, 'index.mjs');

/** A scratch git repository whose cspell settings are the shared ones alone, with no project's words. */
const FOLDER = mkdtempSync(join(tmpdir(), 'commit-config-'));

writeFileSync(join(FOLDER, 'cspell.json'), JSON.stringify({ version: '0.2', import: [join(HERE, 'cspell-settings.json')] }));
spawnSync('git', ['init', '--quiet'], { cwd: FOLDER });

after(() => rmSync(FOLDER, { recursive: true, force: true }));

/**
 * Runs commitlint on a message as the hook does, from the message file git writes.
 *
 * @param {string} message - The message, as written.
 * @returns {{ passed: boolean, output: string }} Whether it passed, and what commitlint printed.
 */
const lint = (message) => {
  const file = join(FOLDER, 'COMMIT_EDITMSG');

  writeFileSync(file, message);

  const ran = spawnSync(process.execPath, [CLI, '--config', CONFIG, '--edit', file], { cwd: FOLDER, encoding: 'utf8' });

  return { passed: ran.status === 0, output: `${ran.stdout}${ran.stderr}` };
};

/**
 * Asserts a message passes.
 *
 * @param {string} message - The message.
 */
const passes = (message) => {
  const { passed, output } = lint(message);

  assert.ok(passed, output);
};

/**
 * Asserts a message is refused by one rule, named in brackets as commitlint prints it.
 *
 * @param {string} message - The message.
 * @param {string} rule - The rule's name.
 * @returns {string} What commitlint printed.
 */
const refused = (message, rule) => {
  const { passed, output } = lint(message);

  assert.ok(!passed, `${message} passed`);
  assert.ok(output.includes(`[${rule}]`), output);

  return output;
};

/** A subject of exactly 72 characters, of real words. */
const SUBJECT_72 = `${'checks '.repeat(10)}it`;

/** A body line of exactly 80 characters, of real words. */
const LINE_80 = `${'words '.repeat(12)}and some`;

test('a plain conventional message passes (commits spec RULE-1)', () => {
  passes('fix: add the missing check\n');
  passes('feat(reader): read the new files\n\nRead them as the others are read.\n');
});

test('the type is one of the thirteen, wip and deps among them (RULE-2)', () => {
  refused('feature: add the missing check\n', 'type-enum');
  passes('wip: park the work for now\n');
  passes('deps: move the parser pins\n');
  passes('revert: undo the last change\n');
});

test('the scope is in kebab-case (RULE-3)', () => {
  passes('fix(some-scope): add the missing check\n');
  refused('fix(SomeScope): add the missing check\n', 'scope-case');
});

test('the subject is from 4 to 72 characters after the type and scope, however long the scope (RULE-4)', () => {
  assert.equal(SUBJECT_72.length, 72);
  passes(`fix: ${SUBJECT_72}\n`);
  passes(`fix(a-scope-long-enough-to-push-the-header-past-a-hundred): ${SUBJECT_72}\n`);
  refused(`fix: ${SUBJECT_72}s\n`, 'subject-max-length');
  refused('fix: add\n', 'subject-min-length');
});

test('the subject may be in sentence case, but not PascalCase or upper case, and ends in no period or space (RULE-5)', () => {
  passes('fix: Add the missing check\n');
  refused('fix: ADD THE MISSING CHECK\n', 'subject-case');
  refused('fix: AddTheMissingCheck\n', 'subject-case');
  refused('fix: add the missing check.\n', 'subject-full-stop');
  refused('fix: add the missing check \n', 'subject-trailing-whitespace');
});

test("every body line is empty or from 4 to 80 characters, git's comment lines and the scissors left out (RULE-6)", () => {
  assert.equal(LINE_80.length, 80);
  passes(`fix: add the missing check\n\n${LINE_80}\n`);
  refused(`fix: add the missing check\n\n${LINE_80}.\n`, 'body-line-length');
  refused('fix: add the missing check\n\nok\n', 'body-line-length');
  passes(`fix: add the missing check\n\nThe body.\n# ${LINE_80} and more\n#\n`);
  passes(
    `fix: add the missing check\n\nThe body.\n# ------------------------ >8 ------------------------\n${LINE_80} and more\nok\n`,
  );
});

test('cspell checks every part, but not code, links, paths or hashes (RULE-7, CONF-3)', () => {
  refused('fix: add the chekc\n', 'cspell/subject');
  refused('fix(chekc): add the missing check\n', 'cspell/scope');
  refused('fix: add the missing check\n\nThe chekc is added.\n', 'cspell/body');
  refused('fix: fix the colour of the line\n', 'cspell/subject');
  passes('fix: read `qwxzt` before the rest\n');
  passes('fix: read the qwxzt/frobnak file first\n');
  passes('fix: add the missing check\n\nSee https://example.com/qwxzt/frobnak for why.\n');
  passes('fix: restore what 0a1b2c3d changed\n');
});

test("cspell reads no comment line and nothing below the scissors (RULE-7)", () => {
  passes('fix: add the missing check\n\n# zorbleflux frobnak\n');
  passes('fix: add the missing check\n\n# ------------------------ >8 ------------------------\nzorbleflux frobnak\n');
});

test("merge commits and Dependabot's commits are not checked (RULE-8)", () => {
  passes('Merge pull request #12 from someone/some-branch\n\nAdd the check\n');
  passes("Merge remote-tracking branch 'origin/main' into some-branch\n");

  const dependabot = [
    'chore(deps): bump frobnak from 1.2.3 to 1.2.4',
    '',
    'Bumps [frobnak](https://example.com/someone/frobnak) from 1.2.3 to 1.2.4, a line well over eighty characters.',
    '---',
    'updated-dependencies:',
    '- dependency-name: frobnak',
    '...',
    '',
    'Signed-off-by: dependabot[bot] <support@github.com>',
    '',
  ].join('\n');

  passes(dependabot);
  assert.equal(lint(dependabot.replace('Signed-off-by: dependabot[bot] <support@github.com>\n', '')).passed, false);
});

test("a refusal names the rule broken and its limit, and the plugin's rule the line and the length found (RULE-9)", () => {
  const long = refused(`fix: ${SUBJECT_72}s\n`, 'subject-max-length');

  assert.ok(long.includes('72'), long);

  const body = refused(`fix: add the missing check\n\nThe body.\n${LINE_80}.\n`, 'body-line-length');

  assert.ok(body.includes('line 4'), body);
  assert.ok(body.includes('from 4 to 80'), body);
  assert.ok(body.includes('81'), body);
});
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test commit-config/index.test.mjs
```

Expected: FAIL: commitlint is not installed and `commit-config/index.mjs` does not exist, so every
test fails.

- [ ] **Step 3: Write the code**

```json path=package.json
{
  "private": true,
  "description": "The commit check's packages only: the analyzer, its launcher and its scripts need none.",
  "scripts": {
    "prepare": "husky",
    "test:commits": "node --test commit-config/index.test.mjs commitlint.config.test.mjs"
  },
  "devDependencies": {
    "@commitlint/cli": "21.2.0",
    "@commitlint/config-conventional": "21.2.0",
    "commitlint-plugin-cspell": "0.9.3",
    "cspell": "10.3.3",
    "husky": "9.1.7"
  }
}
```

```js path=commit-config/plugin.mjs
/** The line `git commit -v` writes above the diff it adds; git strips it and all below it. */
const SCISSORS = '# ------------------------ >8 ------------------------';

/**
 * The lines after a message's header that a person wrote: git's `#` lines, and everything from the
 * scissors line on, left out.
 *
 * @param {string} raw - The whole message, as written.
 * @returns {{ number: number, text: string }[]} Each line, with its number in the message, from 1.
 */
const writtenLines = (raw) => {
  const lines = raw.replaceAll('\r\n', '\n').split('\n');
  const scissors = lines.indexOf(SCISSORS);

  return lines
    .slice(1, scissors === -1 ? undefined : scissors)
    .map((text, index) => ({ number: index + 2, text }))
    .filter(({ text }) => !text.startsWith('#'));
};

/**
 * Every line after the header is empty, or from the least to the most characters long.
 *
 * @param {{ raw?: string }} parsed - The parsed message.
 * @param {string} [when] - `always`, or `never` to turn the rule around.
 * @param {[number, number]} [value] - The least and the most characters.
 * @returns {[boolean, string?]} Whether the message passes, and why not.
 */
const bodyLineLength = (parsed, when = 'always', value = [4, 80]) => {
  const [least, most] = value;
  const wrong = writtenLines(parsed.raw ?? '').find(
    ({ text }) => text.length > 0 && (text.length < least || text.length > most),
  );
  const valid = when === 'never' ? wrong !== undefined : wrong === undefined;

  if (valid) {
    return [true];
  }

  if (wrong === undefined) {
    return [false, `a body line must be under ${least} or over ${most} characters`];
  }

  return [
    false,
    `body line ${wrong.number} must be from ${least} to ${most} characters, current length is ${wrong.text.length}`,
  ];
};

/**
 * The subject ends, or with `never` does not end, in white space.
 *
 * @param {{ subject?: string | null }} parsed - The parsed message.
 * @param {string} [when] - `always`, or `never`.
 * @returns {[boolean, string?]} Whether the message passes, and why not.
 */
const subjectTrailingWhitespace = (parsed, when = 'always') => {
  const ends = /\s$/u.test(parsed.subject ?? '');
  const valid = when === 'never' ? !ends : ends;

  return valid ? [true] : [false, `subject must ${when === 'never' ? 'not ' : ''}end in white space`];
};

/** The commit config's own rules, as a commitlint plugin. */
const plugin = {
  rules: {
    'body-line-length': bodyLineLength,
    'subject-trailing-whitespace': subjectTrailingWhitespace,
  },
};

export default plugin;
```

```js path=commit-config/index.mjs
import cspell from 'commitlint-plugin-cspell';

import local from './plugin.mjs';

/** The commit types: Conventional Commits' own, and `wip` and `deps`. */
export const TYPES = [
  'feat',
  'fix',
  'docs',
  'style',
  'refactor',
  'perf',
  'test',
  'chore',
  'ci',
  'build',
  'revert',
  'wip',
  'deps',
];

/** The sign-off GitHub writes on every commit Dependabot makes, whose body no one can change. */
const DEPENDABOT = /^Signed-off-by: dependabot\[bot\] <support@github\.com>$/mu;

/**
 * The commit config: Conventional Commits with the owner's rules, spell-checked, for any repository
 * that installs commitlint, its conventional config, commitlint-plugin-cspell and cspell.
 */
const config = {
  extends: ['@commitlint/config-conventional'],
  // commitlint keeps one plugin object, so the spell check's rules and the config's own go in together.
  plugins: [{ rules: { ...cspell.rules, ...local.rules } }],
  ignores: [(message) => DEPENDABOT.test(message)],
  rules: {
    'body-line-length': [2, 'always', [4, 80]],
    'cspell/body': [2, 'always'],
    'cspell/footer': [2, 'always'],
    'cspell/header': [2, 'always'],
    'cspell/scope': [2, 'always'],
    'cspell/subject': [2, 'always'],
    'cspell/type': [2, 'always'],
    'header-max-length': [0, 'always', 100],
    'scope-case': [2, 'always', 'kebab-case'],
    'subject-case': [2, 'never', ['pascal-case', 'upper-case']],
    'subject-full-stop': [2, 'never', '.'],
    'subject-max-length': [2, 'always', 72],
    'subject-min-length': [2, 'always', 4],
    'subject-trailing-whitespace': [2, 'never'],
    'type-enum': [2, 'always', TYPES],
  },
};

export default config;
```

<!-- cspell:disable -->

```json path=commit-config/cspell-settings.json
{
  "$schema": "https://raw.githubusercontent.com/streetsidesoftware/cspell/main/cspell.schema.json",
  "version": "0.2",
  "language": "en",
  "words": ["commitlint"],
  "ignoreRegExpList": [
    "/`[^`\\n]*`/g",
    "/\\bhttps?:\\/\\/\\S+/gi",
    "/(?:\\.{0,2}\\/)?[\\w.@-]+(?:\\/[\\w.@*-]+)+\\/?/g",
    "/\\b[0-9a-f]{7,40}\\b/g"
  ],
  "flagWords": [
    "acknowledgement->acknowledgment",
    "amongst->among",
    "artefact->artifact",
    "artefacts->artifacts",
    "calibre->caliber",
    "cancelled->canceled",
    "cancelling->canceling",
    "catalogue->catalog",
    "centre->center",
    "centred->centered",
    "centres->centers",
    "colour->color",
    "coloured->colored",
    "colours->colors",
    "colourway->colorway",
    "colourways->colorways",
    "dreamt->dreamed",
    "endeavour->endeavor",
    "enrol->enroll",
    "favour->favor",
    "favoured->favored",
    "favourite->favorite",
    "favours->favors",
    "fibre->fiber",
    "flavour->flavor",
    "fulfil->fulfill",
    "grey->gray",
    "harbour->harbor",
    "honour->honor",
    "honoured->honored",
    "honours->honors",
    "instal->install",
    "judgement->judgment",
    "labelled->labeled",
    "labelling->labeling",
    "labour->labor",
    "learnt->learned",
    "litre->liter",
    "metre->meter",
    "metres->meters",
    "modelled->modeled",
    "modelling->modeling",
    "plough->plow",
    "programme->program",
    "rumour->rumor",
    "signalled->signaled",
    "signalling->signaling",
    "spelt->spelled",
    "storey->story",
    "synthesise->synthesize",
    "synthesised->synthesized",
    "theatre->theater",
    "totalling->totaling",
    "tyre->tire",
    "whilst->while"
  ]
}
```

<!-- cspell:enable -->

- [ ] **Step 4: Install the packages and write the lockfile**

```bash
npm install
```

Expected: exits 0, writes `package-lock.json` and `node_modules/`, and husky's `prepare` sets
`core.hooksPath` to `.husky/_` (no hook script exists yet, so commits still pass). `package.json`
is unchanged: its versions are already exact. Commit `package-lock.json` with the task.

```bash
node -e "for (const p of ['@commitlint/cli','@commitlint/config-conventional','commitlint-plugin-cspell','cspell','husky']) { const j = require('./node_modules/' + p + '/package.json'); console.log(p, j.version, JSON.stringify(j.engines ?? null)); }"
```

Expected: the five versions of PIN-1, and no `engines` asking for more than Node 22.18.0 (PIN-2).

- [ ] **Step 5: Run the test to see it pass**

```bash
node --test commit-config/index.test.mjs
```

Expected: PASS, every test.

### Task 2: This project's root config, word list and tests

**Implements:** CONF-4, CONF-5, RULE-7, RULE-8, RULE-9, TEST-1a

**Test:** `node --test commitlint.config.test.mjs`

**Files:** `commitlint.config.test.mjs`, `commitlint.config.mjs`, `cspell.json`,
`.cspell/project-words.txt`

**Interfaces:**
- Consumes: `commit-config/index.mjs`'s default export and `commit-config/cspell-settings.json`
  (Task 1).
- Produces: the root `commitlint.config.mjs`, which commitlint finds by itself from the root and
  which the hook (Task 3) and the CI job (Task 4) run; the root `cspell.json`, which cspell and yak's
  cspell stack find.

- [ ] **Step 1: Write the failing test**

```js path=commitlint.config.test.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { test } from 'node:test';

/** The repository's root, where the hook and CI run commitlint. */
const ROOT = import.meta.dirname;

/** commitlint's command line, as the repository installs it. */
const CLI = join(ROOT, 'node_modules', '@commitlint', 'cli', 'cli.js');

/**
 * Runs commitlint on a message from the root, with this project's config and words.
 *
 * @param {string} message - The message.
 * @returns {{ passed: boolean, output: string }} Whether it passed, and what commitlint printed.
 */
const lint = (message) => {
  const ran = spawnSync(process.execPath, [CLI, '--config', join(ROOT, 'commitlint.config.mjs')], {
    cwd: ROOT,
    encoding: 'utf8',
    input: message,
  });

  return { passed: ran.status === 0, output: `${ran.stdout}${ran.stderr}` };
};

/** A commit Dependabot made on `main`, 600448684f97f3d3d51cbfe08454c1097ccf92c1, as it wrote it. */
const DEPENDABOT = `chore(deps): bump regex from 1.13.1 to 1.13.2

Bumps [regex](https://github.com/rust-lang/regex) from 1.13.1 to 1.13.2.
- [Release notes](https://github.com/rust-lang/regex/releases)
- [Changelog](https://github.com/rust-lang/regex/blob/master/CHANGELOG.md)
- [Commits](https://github.com/rust-lang/regex/compare/1.13.1...1.13.2)

---
updated-dependencies:
- dependency-name: regex
  dependency-version: 1.13.2
  dependency-type: direct:production
  update-type: version-update:semver-patch
...

Signed-off-by: dependabot[bot] <support@github.com>
`;

test("this project's words pass the spell check (commits spec CONF-4, TEST-1a)", () => {
  const { passed, output } = lint('fix(reader): read the sarif report clippy and yakshaver write\n');

  assert.ok(passed, output);
});

test("a Dependabot commit from this repository's history, and release-please's commit, pass (RULE-8)", () => {
  for (const message of [DEPENDABOT, 'chore: release main\n', 'chore(main): release 0.19.0\n']) {
    const { passed, output } = lint(message);

    assert.ok(passed, output);
  }
});

test('three of the untyped commits that reached main are refused (TEST-1a)', () => {
  for (const message of [
    'List every direct use of a change with --direct\n',
    "Expect --direct in the guide's impact line\n",
    'Plan the impact cut by closeness\n',
  ]) {
    const { passed, output } = lint(message);

    assert.ok(!passed, message);
    assert.ok(output.includes('[type-empty]'), output);
  }
});

test("a refusal points to the guide's section on fixing a message (RULE-9)", () => {
  const { output } = lint('Plan the impact cut by closeness\n');

  assert.ok(output.includes('CONTRIBUTING.md#commits-and-pull-requests'), output);
});
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test commitlint.config.test.mjs
```

Expected: FAIL: `commitlint.config.mjs` does not exist, and with no word list `sarif` and
`yakshaver` are unknown.

- [ ] **Step 3: Write the code**

```js path=commitlint.config.mjs
import config from './commit-config/index.mjs';

/** The shared commit config, with this project's help link: the guide's section on fixing a refused message. */
export default { ...config, helpUrl: 'https://github.com/dabay6/yak-analyzer/blob/main/CONTRIBUTING.md#commits-and-pull-requests' };
```

<!-- cspell:disable -->

```json path=cspell.json
{
  "$schema": "https://raw.githubusercontent.com/streetsidesoftware/cspell/main/cspell.schema.json",
  "version": "0.2",
  "import": ["./commit-config/cspell-settings.json"],
  "dictionaries": ["yak-analyzer"],
  "dictionaryDefinitions": [
    {
      "name": "yak-analyzer",
      "path": "./.cspell/project-words.txt",
      "addWords": true
    }
  ],
  "ignorePaths": [
    "**/node_modules/**",
    "/target/**",
    "/dist/**",
    "package-lock.json",
    "Cargo.lock",
    ".cspell/**",
    "cspell.json",
    "commit-config/cspell-settings.json"
  ],
  "ignoreRegExpList": ["/\\bcancelled\\(\\)/g"]
}
```

<!-- cspell:enable -->

```text path=.cspell/project-words.txt
autorelease
clippy
dabay
EDITMSG
fastapi
lockfiles
manylinux
npmjs
pyproject
rmcp
rustup
sarif
stylesheet
tlsv
unguessed
untimed
yakshaver
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test commitlint.config.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Check the seeded list against main's messages**

```bash
git log --no-merges --format='%H' origin/main | while read h; do m=$(git log -1 --format=%B "$h"); printf '%s' "$m" | grep -q 'Signed-off-by: dependabot\[bot\]' && continue; printf '%s\n' "$m" | node node_modules/@commitlint/cli/cli.js --quiet >/dev/null 2>&1 || printf '%s\n' "$h"; done | wc -l
```

Expected: a count of the commits on `main` that break a rule: the 28 untyped ones and those with a
spelling `flagWords` refuses (`spelt`, `behaviours`) or an older rule the owner's rules now add
(such as a body line over 80 characters), none of them refused for a word of this project's. Any
refused for such a word: add the word to `.cspell/project-words.txt`, and the change to this task.

### Task 3: The commit-msg hook, and yak carrying husky's folder

**Implements:** HOOK-1, HOOK-2, HOOK-3, HOOK-4, HOOK-5, PIN-1, TEST-1b

**Test:** `node --test scripts/commit-hook.test.mjs`

**Files:** `scripts/commit-hook.test.mjs`, `.husky/commit-msg`; and yak's carry setting, which is
not a file of the repository (amendment 1)

**Interfaces:**
- Consumes: the root `package.json`'s `prepare` script (Task 1), which makes `.husky/_/`;
  `commitlint.config.mjs` (Task 2), which commitlint finds from the root.
- Produces: `.husky/commit-msg`, which husky's runner in `.husky/_/` starts with the message file
  as `$1`; yak's carry entry `/.husky/_/`.

- [ ] **Step 1: Write the failing test**

```js path=scripts/commit-hook.test.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';

/** The hook's script, which husky's runner starts with the message file. */
const HOOK = join(ROOT, '.husky', 'commit-msg');

/** Why the hook's own runs are skipped on Windows, whose runner's Node may find no `sh` on its path. */
const WINDOWS = process.platform === 'win32' && 'git for Windows runs hooks with its own sh';

/**
 * Runs the hook in a scratch folder standing in for a worktree.
 *
 * @param {(folder: string) => void} [prepare] - Puts what the worktree holds into the folder.
 * @returns {{ status: number | null, stderr: string, folder: string }} How the hook ended.
 */
const run = (prepare) => {
  const folder = mkdtempSync(join(tmpdir(), 'commit-hook-'));

  writeFileSync(join(folder, 'COMMIT_EDITMSG'), 'fix: add the missing check\n');
  prepare?.(folder);

  const ran = spawnSync('sh', ['-e', HOOK, 'COMMIT_EDITMSG'], { cwd: folder, encoding: 'utf8' });

  return { status: ran.status, stderr: ran.stderr, folder };
};

test('the hook refuses the commit and names npm ci where commitlint is not installed (commits spec HOOK-2)', { skip: WINDOWS }, () => {
  const { status, stderr, folder } = run();

  try {
    assert.equal(status, 1);
    assert.match(stderr, /run `npm ci` here/u);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("the hook runs the worktree's own commitlint on the message file, and nothing else (HOOK-1, HOOK-4)", { skip: WINDOWS }, () => {
  const { status, stderr, folder } = run((root) => {
    const bin = join(root, 'node_modules', '.bin');

    mkdirSync(bin, { recursive: true });
    writeFileSync(join(bin, 'commitlint'), '#!/bin/sh\nprintf "%s " "$@" > called.txt\n');
    chmodSync(join(bin, 'commitlint'), 0o755);
  });

  try {
    assert.equal(status, 0, stderr);
    assert.equal(readFileSync(join(folder, 'called.txt'), 'utf8').trim(), '--edit COMMIT_EDITMSG');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('the root package is private, pins each package exactly, and turns the hook on when installed (PIN-1, HOOK-3)', () => {
  const root = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8'));

  assert.equal(root.private, true);
  assert.equal(root.scripts.prepare, 'husky');
  assert.deepEqual(root.devDependencies, {
    '@commitlint/cli': '21.2.0',
    '@commitlint/config-conventional': '21.2.0',
    'commitlint-plugin-cspell': '0.9.3',
    cspell: '10.3.3',
    husky: '9.1.7',
  });
});
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test scripts/commit-hook.test.mjs
```

Expected: FAIL: the two hook tests fail, since `.husky/commit-msg` does not exist; the package test
passes, Task 1 having written `package.json`.

- [ ] **Step 3: Write the code**

```sh path=.husky/commit-msg
# The commit-msg hook (commits spec HOOK-1 to HOOK-4): commitlint checks the message being written,
# with the rules commitlint.config.mjs gives it. Where the tools are not installed, the hook refuses
# the commit rather than let it through unchecked (HOOK-2); never npx, which could fetch a package.
if ! command -v node >/dev/null 2>&1 || [ ! -f node_modules/.bin/commitlint ]; then
  echo "commitlint is not installed in this worktree: run \`npm ci\` here, then commit again." >&2
  exit 1
fi

node_modules/.bin/commitlint --edit "$1"
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/commit-hook.test.mjs
```

Expected: PASS: three tests (the two that run `sh` are skipped on Windows).

- [ ] **Step 5: Have yak carry husky's folder (amendment 1, HOOK-5)**

Call `project_carry-add` with `/.husky/_/`, and again with `!/node_modules/`
(`yak project carry-add /.husky/_/` and `yak project carry-add '!/node_modules/'` at a terminal).
Then read the main checkout's `yak.json`:

```bash
node -e "console.log(JSON.stringify(require(require('node:path').join(require('node:child_process').execSync('git rev-parse --path-format=absolute --git-common-dir').toString().trim(), '..', 'yak.json')).project.carry))"
```

Expected: `["/target/","/.husky/_/","!/node_modules/"]`, in any order. Nothing in the repository
changes: yak keeps `yak.json` out of git.

- [ ] **Step 6: See the hook refuse a commit here**

```bash
git commit --allow-empty -m "Plan the impact cut by closeness"; echo "exit $?"
```

Expected: commitlint's `[type-empty]` refusal and `exit 1`; no commit is made. The task's own
commit, made next with a conventional message, passes the hook.

### Task 4: The Commit messages job, required on main

**Implements:** CHECK-1, CHECK-2, CHECK-3, CHECK-4, CHECK-5, CHECK-6, PIN-4, TEST-1b

**Test:** `node --test scripts/workflow.test.mjs`

**Files:** `scripts/workflow.test.mjs`, `.github/workflows/ci.yml`, `.github/rulesets/main.json`

**Interfaces:**
- Consumes: `npm run test:commits` (Task 1), `commitlint.config.mjs` (Task 2), the actions' hashes
  `ci.yml` already pins.
- Produces: a job keyed `commits`, named `Commit messages`, and that name among `main`'s required
  checks.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
/** The three jobs a pull request runs that are not a target's. */
const NAMED = ['Pack the main package', 'Pack the readers', 'Rehearse the publishing'];
=======
/** The four jobs a pull request runs that are not a target's. */
const NAMED = ['Pack the main package', 'Pack the readers', 'Rehearse the publishing', 'Commit messages'];
>>>>>>> replace
<<<<<<< find
test('the checks required on main are the eight jobs a pull request runs (spec PROT-1, PUB-17)', () => {
=======
test('the checks required on main are the nine jobs a pull request runs (spec PROT-1, PUB-17; commits spec CHECK-5)', () => {
>>>>>>> replace
<<<<<<< find
test('a pull request merges only once it is up to date with main (spec GUARD-1)', () => {
=======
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
    'commitlint --from "origin/$BASE_REF" --to "$HEAD_SHA"',
    'BASE_REF: ${{ github.base_ref }}',
    'HEAD_SHA: ${{ github.event.pull_request.head.sha }}',
  ]) {
    assert.ok(commits.includes(said), said);
  }

  for (const absent of ['upload-artifact', 'permissions:', 'secrets.', 'environment:', 'needs:']) {
    assert.ok(!commits.includes(absent), absent);
  }
});

test('a pull request merges only once it is up to date with main (spec GUARD-1)', () => {
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test scripts/workflow.test.mjs
```

Expected: FAIL: the two changed tests fail, since `ci.yml` has no `commits` job and `main.json`
does not require `Commit messages`; the others pass.

- [ ] **Step 3: Write the code**

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
      - run: node scripts/dry-run-publish.mjs --all

  # From here on the jobs run only on a push to main (spec CI-1).
=======
      - run: node scripts/dry-run-publish.mjs --all

  # Checks each commit a pull request brings, from the base branch as it stands to the pull request's head, with
  # the rules the commit-msg hook runs (commits spec CHECK-1 to CHECK-6). It runs on pull requests only, uploads
  # nothing, and installs with no package's scripts.
  commits:
    name: Commit messages
    if: github.event_name == 'pull_request'
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          fetch-depth: 0
          persist-credentials: false
      - uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - run: npm ci --ignore-scripts
      - name: The commit config's tests
        run: npm run test:commits
      - name: Each commit from the base branch to the head
        run: npx --no-install commitlint --from "origin/$BASE_REF" --to "$HEAD_SHA" --verbose
        env:
          BASE_REF: ${{ github.base_ref }}
          HEAD_SHA: ${{ github.event.pull_request.head.sha }}

  # From here on the jobs run only on a push to main (spec CI-1).
>>>>>>> replace
```

<!-- cspell:disable -->

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
# A pull request's newer run replaces its older one. Runs on main are never cancelled or queued behind each
=======
# A pull request's newer run replaces its older one. Runs on main are never canceled or queued behind each
>>>>>>> replace
```

<!-- cspell:enable -->

```json edit path=.github/rulesets/main.json
<<<<<<< find
          { "context": "Rehearse the publishing", "integration_id": 15368 }
=======
          { "context": "Rehearse the publishing", "integration_id": 15368 },
          { "context": "Commit messages", "integration_id": 15368 }
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/workflow.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Check the gates and the packing are unchanged by the root package**

```bash
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

Expected: PASS. The target jobs and `Rehearse the publishing` on this pull request prove the packing
and the packed install (PIN-4).

### Task 5: Dependabot moves the packages, and release-please lists deps

**Implements:** PIN-3, NOTE-1, TEST-1b

**Test:** `node --test scripts/release-settings.test.mjs`

**Files:** `scripts/release-settings.test.mjs`, `.github/dependabot.yml`,
`release-please-config.json`

**Interfaces:**
- Consumes: the root `package.json` (Task 1), which Dependabot's `npm` entry reads.
- Produces: an `npm` entry in `dependabot.yml`; `changelog-sections` at the top of
  `release-please-config.json`, which every package's notes take.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/release-settings.test.mjs
<<<<<<< find
test('pull requests move the Cargo pins, the actions and the Rust version (spec PUB-7)', () => {
  const dependabot = read('.github/dependabot.yml');

  for (const ecosystem of ['cargo', 'github-actions', 'rust-toolchain']) {
=======
test('pull requests move the Cargo pins, the actions, the Rust version and the commit check (spec PUB-7; commits spec PIN-3)', () => {
  const dependabot = read('.github/dependabot.yml');

  for (const ecosystem of ['cargo', 'github-actions', 'rust-toolchain', 'npm']) {
>>>>>>> replace
<<<<<<< find
    assert.ok(dependabot.includes(`package-ecosystem: ${ecosystem}`), ecosystem);
  }
});
=======
    assert.ok(dependabot.includes(`package-ecosystem: ${ecosystem}`), ecosystem);
  }

  assert.match(
    dependabot.replaceAll('\r\n', '\n'),
    /- package-ecosystem: npm\n {4}directory: \/\n {4}schedule:\n {6}interval: weekly\n(?: {4}#.*\n)* {4}groups:\n {6}commit-check:\n {8}patterns:\n {10}- "\*"\n/u,
  );
});

test("the notes keep release-please's own sections, and list deps under Dependencies (commits spec NOTE-1)", () => {
  assert.deepEqual(JSON.parse(read('release-please-config.json'))['changelog-sections'], [
    { type: 'feat', section: 'Features' },
    { type: 'fix', section: 'Bug Fixes' },
    { type: 'perf', section: 'Performance Improvements' },
    { type: 'revert', section: 'Reverts' },
    { type: 'docs', section: 'Documentation', hidden: true },
    { type: 'style', section: 'Styles', hidden: true },
    { type: 'chore', section: 'Miscellaneous Chores', hidden: true },
    { type: 'refactor', section: 'Code Refactoring', hidden: true },
    { type: 'test', section: 'Tests', hidden: true },
    { type: 'build', section: 'Build System', hidden: true },
    { type: 'ci', section: 'Continuous Integration', hidden: true },
    { type: 'deps', section: 'Dependencies' },
  ]);
});
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test scripts/release-settings.test.mjs
```

Expected: FAIL: the two new and changed tests fail; the others pass.

- [ ] **Step 3: Check release-please's default sections**

Read `DEFAULT_CHANGELOG_SECTIONS` in the release-please version that `release-please-action` v5.0.0
runs (the action's `package.json` names it; the list is in release-please's
`src/changelog-notes.ts`).

Expected: the eleven sections the test lists, in that order, with the same names and the same hidden
ones. Where they differ, the list there wins: change the test and the config below to it, and
record the change as an amendment.

- [ ] **Step 4: Write the code**

```yaml edit path=.github/dependabot.yml
<<<<<<< find
  - package-ecosystem: rust-toolchain
    directory: /
    schedule:
      interval: weekly
=======
  - package-ecosystem: rust-toolchain
    directory: /
    schedule:
      interval: weekly
  - package-ecosystem: npm
    directory: /
    schedule:
      interval: weekly
    # The root package holds the commit check alone, and commitlint's packages are released together
    # (commits spec PIN-3), so they move in one pull request.
    groups:
      commit-check:
        patterns:
          - "*"
>>>>>>> replace
```

```json edit path=release-please-config.json
<<<<<<< find
  "separate-pull-requests": true,
=======
  "separate-pull-requests": true,
  "changelog-sections": [
    { "type": "feat", "section": "Features" },
    { "type": "fix", "section": "Bug Fixes" },
    { "type": "perf", "section": "Performance Improvements" },
    { "type": "revert", "section": "Reverts" },
    { "type": "docs", "section": "Documentation", "hidden": true },
    { "type": "style", "section": "Styles", "hidden": true },
    { "type": "chore", "section": "Miscellaneous Chores", "hidden": true },
    { "type": "refactor", "section": "Code Refactoring", "hidden": true },
    { "type": "test", "section": "Tests", "hidden": true },
    { "type": "build", "section": "Build System", "hidden": true },
    { "type": "ci", "section": "Continuous Integration", "hidden": true },
    { "type": "deps", "section": "Dependencies" }
  ],
>>>>>>> replace
```

- [ ] **Step 5: Run the test to see it pass**

```bash
node --test scripts/release-settings.test.mjs
```

Expected: PASS, every test.

### Task 6: The guide says how commits are checked and how a refused one is fixed

**Implements:** DOC-1, DOC-2, DOC-3, TEST-1b

**Test:** `node --test scripts/contributing.test.mjs`

**Files:** `scripts/contributing.test.mjs`, `CONTRIBUTING.md`

**Interfaces:**
- Consumes: the names Tasks 1 to 5 give: `npm ci`, `npm run test:commits`, `.husky/_/`,
  `.cspell/project-words.txt`, `commitlint.config.mjs`, the job `Commit messages`.
- Produces: `CONTRIBUTING.md`'s toolchain entry for the commit check, and its commits section, whose
  anchor `#commits-and-pull-requests` the root config's help link names.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
=======
test('the guide says how commits are checked, and how a refused one is fixed (commits spec DOC-1, DOC-2)', () => {
  for (const said of [
    'They need no\n  package beyond Node itself.',
    'for the commit check only',
    'Run `npm ci` once in each checkout or',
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
    '`.cspell/project-words.txt`',
    '`npm run test:commits`',
  ]) {
    assert.ok(guide.replaceAll('\r\n', '\n').includes(said), said);
  }
});

test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
>>>>>>> replace
```

- [ ] **Step 2: Run it to see it fail**

```bash
node --test scripts/contributing.test.mjs
```

Expected: FAIL: the new test fails at `for the commit check only`; the others pass.

- [ ] **Step 3: Write the code**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
- Node 22.18 or later, for the launcher, its tests and the scripts in `scripts/`. They need no
  package beyond Node itself.
=======
- Node 22.18 or later, for the launcher, its tests and the scripts in `scripts/`. They need no
  package beyond Node itself.
- npm packages for the commit check only: commitlint, cspell and husky, pinned in the root
  `package.json`, with `package-lock.json` committed. Run `npm ci` once in each checkout or
  worktree: it installs them and, through husky, turns on the `commit-msg` hook. From then on git
  runs this clone's hooks from husky's folder, `.husky/_/`, not from `.git/hooks`. yak carries that
  folder from the main checkout into each worktree it makes, so run `npm ci` in the main checkout
  first. The carry is a setting of yak's in the main checkout's `yak.json`, not a file of the
  repository: on each machine, add it once with `yak project carry-add /.husky/_/` and
  `yak project carry-add '!/node_modules/'`, and check its `carry` list in that `yak.json`. A
  worktree made another way runs no hook until `npm ci` runs in it, and after a husky upgrade, run
  `npm ci` again in each older worktree. When yak offers to carry `.husky/_/`, never decline it:
  a decline turns the hook off on that machine for good. Where the packages are not installed, the hook refuses every commit and says to run
  `npm ci`.
>>>>>>> replace
<<<<<<< find
- Commits follow [Conventional Commits](https://www.conventionalcommits.org/):
  `type(scope): description`, in the imperative, with no trailing period.
=======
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
- release-please writes the notes from the types: `feat`, `fix`, `perf`, `revert` and `deps` are
  listed, and the rest, `wip` among them, are not. A feature committed as `wip` is left out of the
  notes.
- To check a branch's commits before pushing, run `npx commitlint --from origin/main`. When a
  message is refused, write it again before committing; reword the last commit with
  `git commit --amend`; reword commits already pushed, or made on GitHub's website, from a checkout
  with `git rebase -i`, then `git push --force-with-lease`. A word of this project's that cspell
  does not know goes in `.cspell/project-words.txt`, in the same pull request.
- After changing the commit config, run its tests with `npm run test:commits`. They are not among
  the gates, since only a change to the config can break them, and CI runs them on every pull
  request.
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/contributing.test.mjs
```

Expected: PASS, every test.

### Task 7: The live checks

**Implements:** CHECK-5, TEST-2, TEST-3, TEST-4, TEST-5

**Check:** Before review and merge, the owner validates the hook in this item's own worktree (Task 3,
Step 6) and the `Commit messages` job passing on this item's pull request. The rest are checks after
the merge that the record does not gate (amendment 1): where one fails on a machine, the carry
entries are added there and it is run again, with no new pull request.

After this pull request merges, on each of the owner's machines, the clone's main
checkout takes `main` in (`git pull`) and `npm ci` runs there, before any worktree check below,
since yak copies `.husky/_/` from there (TEST-5); the main checkout's `yak.json` carries `/.husky/_/`
and `!/node_modules/`, or `project_carry-add` adds them there (HOOK-5, TEST-4).
The owner adds `Commit messages` to the live ruleset
"required checks on main" on GitHub and reads it back (CHECK-5, PROT-3). In a worktree yak makes
(`worktree_create`) from `main` after the merge, `.husky/_/` is there and a commit is refused with
the `npm ci` line until `npm ci` runs in it; then a bad message is refused and a good one committed
(TEST-2). That check is run on each of the owner's machines, which proves yak's carry setting there
(TEST-4), and a bad message is refused in each main checkout too. A throwaway pull request with one
untyped commit fails the `Commit messages` check and GitHub shows it cannot be merged; the commit is reworded on the branch
and the check passes (TEST-3); the pull request is then closed.
