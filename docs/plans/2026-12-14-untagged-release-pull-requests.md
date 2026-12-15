# Untagged release pull requests: separate release pull requests, a red run, the written fix: implementation plan

**Goal:** release-please opens one release pull request per package, every run on `main` goes red while a
merged release pull request is still waiting for its tag, and `CONTRIBUTING.md` and `CHANGELOG.md` say how
to fix one and what 0.18.1 holds.

**Architecture:** one setting in `release-please-config.json`. A new job in `ci.yml`, after the release-please
job, runs `scripts/check-untagged.mjs`, which lists merged pull requests labeled `autorelease: pending` with
`gh`, asks git which merge commits are in this run's history, reads each candidate again, and fails with a
message from `scripts/lib/untagged.mjs`; that module holds the rule and the messages, and is tested without
GitHub. The guide's new entry takes its title from the same module, so the message and the guide cannot
drift apart.

**Spec:** docs/specs/2026-12-14-untagged-release-pull-requests-design.md

**Implements:** SPLIT-1, SPLIT-2, CATCH-1, CATCH-2, CATCH-3, CATCH-3a, CATCH-4, CATCH-5, CATCH-6, CATCH-7, DOCS-1, DOCS-2, DOCS-3, UNBLOCK-1, UNBLOCK-2

## Global constraints

- The analyzer's tag stays `v` and the version: no package's settings change (SPLIT-1).
- The new job uses `github.token` with `contents: read` and `pull-requests: read` and nothing else, in no
  environment, and never `RELEASE_PLEASE_TOKEN` (CATCH-2, pipeline spec PUB-1a).
- It runs on a push only, after the release-please job, when that job passed or failed, never on a
  cancelled run (CATCH-1).
- A pull request's title reaches the message only from `gh`'s output at run time, never through a `${{ }}`
  expression (CATCH-5).
- No time-based rule decides what counts (spec, Left to the builder).
- Scripts are plain `.mjs` run by Node 22.18.0 with no build step, tested with `node --test`.

## The decisions this plan makes

1. **The rule and the messages live in `scripts/lib/untagged.mjs`,** pure functions over a list of pull
   requests and a function saying whether a commit is in this run's history (CATCH-4). The script
   `scripts/check-untagged.mjs` does the talking to `gh` and git. Tests are in `scripts/untagged.test.mjs`,
   which the gates' `node --test "scripts/**/*.test.mjs"` already runs.
2. **History by `git merge-base --is-ancestor <merge commit> <this commit>`** in a checkout with the whole
   history (`fetch-depth: 0`). Exit 0 is in history, 1 is not; any other exit stops the job with git's
   message, so a checkout too shallow fails loudly instead of hiding a pull request.
3. **The re-read (CATCH-3a) runs each candidate through the same rule again,** from
   `gh pr view <number> --json number,title,mergeCommit,labels`, so a pull request relabeled since the list
   drops out.
4. **The release-please job's result reaches the script as `RELEASE_PLEASE_RESULT`,** from
   `needs.release-please.result`, a word GitHub writes (`success`, `failure`), not text anyone types.
5. **The job's key is `untagged`, its name "No merged release pull request left untagged".** It is not a
   required check: it never runs on a pull request.
6. **The guide's entry title is the exported constant `ENTRY`,** which the message quotes and
   `scripts/contributing.test.mjs` imports (CATCH-7).
7. **`gh pr list --limit 100`.** More than 100 merged pull requests still pending is not a state this
   repository reaches; the count is printed either way.
8. **DOCS-3 is checked with `grep`,** since no test reads `CHANGELOG.md` and one line needs no test file.
9. **UNBLOCK-1 and UNBLOCK-2 are a live check (Task 6):** the pull request's description carries the steps
   after the merge, and the owner does them. No code does any of it.

## Review focus

- `gh pr list --json mergeCommit` gives `{ "oid": "<sha>" }` and `labels` gives `[{ "name": … }]`: the
  test fixtures assume these shapes; the first run on `main` after the merge shows them for real (#97 is
  listed there and must count).
- `!cancelled()` in the job's `if`: a YAML scalar starting with `github.` needs no quoting; the workflow test
  pins the exact line.
- The merge's own run is red by design (#97 is still pending); its message must name #97 and say the
  release-please job passed. That run is the first real check of CATCH-5.
- After UNBLOCK-1 step 3, release-please's first run with `separate-pull-requests` is the first real check
  of SPLIT-1: the analyzer's pull request must be on `release-please--branches--main--components--yak-analyzer`.

### Task 1: One release pull request per package

**Implements:** SPLIT-1, SPLIT-2

**Test:** `node --test scripts/release-settings.test.mjs`

**Files:**
- Modify: `release-please-config.json`
- Test: `scripts/release-settings.test.mjs`

**Interfaces:**
- Consumes: nothing new.
- Produces: the top-level `separate-pull-requests` setting.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/release-settings.test.mjs
<<<<<<< find
test('the tag of a release is `v` and the version, with no name before it (spec PUB-2a)', () => {
=======
test('release-please opens a release pull request of its own for each package, so each is read back by its component (untagged spec SPLIT-1)', () => {
  assert.equal(JSON.parse(read('release-please-config.json'))['separate-pull-requests'], true);
});

test('the tag of a release is `v` and the version, with no name before it (spec PUB-2a)', () => {
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
node --test scripts/release-settings.test.mjs
```

Expected: FAIL, `undefined !== true` in the new test.

- [ ] **Step 3: Write the setting**

```json edit path=release-please-config.json
<<<<<<< find
  "$schema": "https://raw.githubusercontent.com/googleapis/release-please/main/schemas/config.json",
=======
  "$schema": "https://raw.githubusercontent.com/googleapis/release-please/main/schemas/config.json",
  "separate-pull-requests": true,
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/release-settings.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add release-please-config.json scripts/release-settings.test.mjs
git commit -m "ci(release): open a release pull request for each package"
```

Expected: one commit.

### Task 2: The rule that finds a merged release pull request left untagged

**Implements:** CATCH-3, CATCH-3a, CATCH-4, CATCH-5

**Test:** `node --test scripts/untagged.test.mjs`

**Files:**
- Create: `scripts/lib/untagged.mjs`
- Create: `scripts/check-untagged.mjs`
- Test: `scripts/untagged.test.mjs`

**Interfaces:**
- Consumes: `fail`, `thisCommit` from `scripts/lib/run.mjs`; `gh` and git on the runner; `GH_TOKEN`,
  `GH_REPO` and `RELEASE_PLEASE_RESULT` in the environment.
- Produces: `PENDING`, `ENTRY`, `untagged(pulls, isInHistory)`, `failure(counted, result)` and
  `passed(listed, later)` from `scripts/lib/untagged.mjs`; the script `scripts/check-untagged.mjs`, which
  exits 1 with `failure`'s message when a pull request counts, and prints `passed`'s lines otherwise.

- [ ] **Step 1: Write the failing tests**

```js path=scripts/untagged.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ENTRY, failure, passed, PENDING, untagged } from './lib/untagged.mjs';

/** The commits in a run's history, in these tests: #97's merge and the one before it. */
const history = new Set(['e423a71c01c652fbeb18d067c7364e47e655d29b', 'fc6ee7813a8216b47215d8b3c8e79485d6540655']);

/**
 * Whether a commit is in the run's history, as the script asks git.
 *
 * @param {string} commit - The commit.
 * @returns {boolean} True when it is.
 */
const isInHistory = (commit) => {
  return history.has(commit);
};

/**
 * A merged pull request, as `gh` gives it.
 *
 * @param {number} number - Its number.
 * @param {string} oid - Its merge commit.
 * @param {string[]} labels - Its labels.
 * @returns {import('./lib/untagged.mjs').PullRequest} The pull request.
 */
const pull = (number, oid, labels) => {
  return {
    labels: labels.map((name) => {
      return { name };
    }),
    mergeCommit: { oid },
    number,
    title: `chore(main): release ${number}`,
  };
};

test('a pull request still pending and merged on this commit or before it counts (untagged spec CATCH-3)', () => {
  const stuck = pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING]);

  assert.deepEqual(untagged([stuck], isInHistory), { counted: [stuck], later: [] });
});

test('a pull request merged after this commit is left out, for a later run (untagged spec CATCH-3)', () => {
  const later = pull(102, 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', [PENDING]);

  assert.deepEqual(untagged([later], isInHistory), { counted: [], later: [later] });
});

test('a pull request relabeled tagged by the time it is read again is left out (untagged spec CATCH-3a)', () => {
  const tagged = pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', ['autorelease: tagged']);

  assert.deepEqual(untagged([tagged], isInHistory), { counted: [], later: [] });
});

test('the failure names each pull request, says the release-please job passed, and points to the guide (untagged spec CATCH-5)', () => {
  const message = failure([pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING])], 'success');

  assert.ok(message.includes('#97 chore(main): release 97'));
  assert.ok(message.includes('merge commit e423a71c01c652fbeb18d067c7364e47e655d29b'));
  assert.ok(message.includes('was merged and never tagged'));
  assert.ok(message.includes("This run's release-please job passed"));
  assert.ok(message.includes(`"${ENTRY}" under "When a release fails" in CONTRIBUTING.md`));
});

test('when the release-please job failed, the failure says to run it again (untagged spec CATCH-5)', () => {
  const message = failure([pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING])], 'failure');

  assert.ok(message.includes("This run's release-please job failed: run it again"));
});

test('when the release-please job neither passed nor failed, the failure says how it ended (untagged spec CATCH-5)', () => {
  const message = failure([pull(97, 'e423a71c01c652fbeb18d067c7364e47e655d29b', [PENDING])], 'unknown');

  assert.ok(message.includes("This run's release-please job ended as unknown, and left them untagged."));
});

test('a passing run says what it checked, and what it left out (untagged spec CATCH-5)', () => {
  const lines = passed(1, [pull(102, 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', [PENDING])]);

  assert.ok(lines.includes('Checked 1 merged release pull request still marked pending'));
  assert.ok(lines.includes('Left out #102 chore(main): release 102: merged after this commit'));
  assert.ok(passed(0, []).includes('Checked 0 merged release pull requests still marked pending'));
});
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
node --test scripts/untagged.test.mjs
```

Expected: FAIL, `Cannot find module` for `scripts/lib/untagged.mjs`.

- [ ] **Step 3: Write the rule and the script**

```js path=scripts/lib/untagged.mjs
/**
 * Which merged release pull requests release-please has left untagged (untagged spec CATCH-3 to CATCH-5).
 * release-please labels a release pull request `autorelease: pending` until, on a run after its merge, it makes
 * the tag and relabels it `autorelease: tagged`. Each run's release-please job tags every merged pull request it
 * finds pending, not only the one its own commit merged, so one still pending after that job, and merged on this
 * run's commit or before it, is one release-please had its chance at and left.
 */

/** The label release-please gives a release pull request until it has tagged it. */
export const PENDING = 'autorelease: pending';

/** The title of the guide's entry that says how to fix one, under "When a release fails" (untagged spec DOCS-2). */
export const ENTRY = 'A merged release pull request is not tagged';

/**
 * A merged pull request, as `gh pr list` and `gh pr view` give it with `--json number,title,mergeCommit,labels`.
 *
 * @typedef {object} PullRequest
 * @property {number} number - Its number.
 * @property {string} title - Its title.
 * @property {{ oid: string }} mergeCommit - Its merge commit.
 * @property {{ name: string }[]} labels - Its labels.
 */

/**
 * Sorts the merged pull requests still labeled pending: those that count, merged on this run's commit or in its
 * history, and those left out, merged after it, which a later run's release-please has yet to see.
 *
 * @param {readonly PullRequest[]} pulls - The merged pull requests.
 * @param {(commit: string) => boolean} isInHistory - Whether a commit is this run's commit or in its history.
 * @returns {{ counted: PullRequest[], later: PullRequest[] }} Those that count, and those left out.
 */
export function untagged(pulls, isInHistory) {
  const pending = pulls.filter(({ labels }) => {
    return labels.some(({ name }) => {
      return name === PENDING;
    });
  });

  return {
    counted: pending.filter(({ mergeCommit }) => {
      return isInHistory(mergeCommit.oid);
    }),
    later: pending.filter(({ mergeCommit }) => {
      return !isInHistory(mergeCommit.oid);
    }),
  };
}

/**
 * The message of a failing run: each pull request that counts, what this run's release-please job did, and where
 * the fix is written.
 *
 * @param {readonly PullRequest[]} counted - The pull requests that count.
 * @param {string} result - How this run's release-please job ended, as GitHub says it, or `unknown`.
 * @returns {string} The message.
 */
export function failure(counted, result) {
  const ended = result === 'success' ? 'passed' : `ended as ${result}`;
  const next =
    result === 'failure'
      ? "This run's release-please job failed: run it again, and it tags them as usual."
      : `This run's release-please job ${ended}, and left them untagged.`;

  return [
    ...counted.map(({ mergeCommit, number, title }) => {
      return `#${number} ${title} (merge commit ${mergeCommit.oid}) was merged and never tagged.`;
    }),
    next,
    `See "${ENTRY}" under "When a release fails" in CONTRIBUTING.md.`,
  ].join('\n');
}

/**
 * What a passing run prints, so a run that checked nothing can be told from one that found nothing.
 *
 * @param {number} listed - How many merged pull requests the list held still marked pending.
 * @param {readonly PullRequest[]} later - Those left out, merged after this run's commit.
 * @returns {string} The lines.
 */
export function passed(listed, later) {
  return [
    `Checked ${listed} merged release pull request${listed === 1 ? '' : 's'} still marked pending: none is left untagged.`,
    ...later.map(({ number, title }) => {
      return `Left out #${number} ${title}: merged after this commit, for a later run's release-please.`;
    }),
  ].join('\n');
}
```

```js path=scripts/check-untagged.mjs
/**
 * Fails while a merged release pull request is still waiting for its tag (untagged spec CATCH-1 to CATCH-5). It
 * runs after this run's release-please job, lists the merged pull requests still labeled pending, keeps those
 * merged on this run's commit or before it, reads each of them again, and fails naming those still pending.
 */
import { spawnSync } from 'node:child_process';

import { fail, thisCommit } from './lib/run.mjs';
import { failure, passed, PENDING, untagged } from './lib/untagged.mjs';

/** The fields asked of each pull request. */
const FIELDS = 'number,title,mergeCommit,labels';

/**
 * Runs gh and reads what it printed as JSON.
 *
 * @param {readonly string[]} args - gh's arguments.
 * @returns {any} What it printed.
 */
const gh = (args) => {
  const ended = spawnSync('gh', args, { encoding: 'utf8' });

  if (ended.status !== 0) {
    fail(`gh ${args.join(' ')} failed: ${ended.error?.message ?? ended.stderr}`);
  }

  return JSON.parse(ended.stdout);
};

/** The commit this run built. */
const commit = thisCommit();

/**
 * Whether a commit is this run's commit or in its history. git answers 0 for yes and 1 for no; anything else,
 * such as a commit a shallow checkout lacks, stops the job rather than hide a pull request.
 *
 * @param {string} merged - The commit.
 * @returns {boolean} True when it is.
 */
const isInHistory = (merged) => {
  const ended = spawnSync('git', ['merge-base', '--is-ancestor', merged, commit], { encoding: 'utf8' });

  if (ended.status !== 0 && ended.status !== 1) {
    fail(`git merge-base --is-ancestor ${merged} ${commit} failed: ${ended.error?.message ?? ended.stderr}`);
  }

  return ended.status === 0;
};

/** The merged pull requests still labeled pending, as the list has them. */
const listed = gh(['pr', 'list', '--state', 'merged', '--label', PENDING, '--limit', '100', '--json', FIELDS]);

/** Those that count, and those left out, from the list. */
const first = untagged(listed, isInHistory);

/** Those that count once each is read again from the pull request itself (untagged spec CATCH-3a). */
const { counted } = untagged(
  first.counted.map(({ number }) => {
    return gh(['pr', 'view', String(number), '--json', FIELDS]);
  }),
  isInHistory
);

if (counted.length > 0) {
  fail(failure(counted, process.env.RELEASE_PLEASE_RESULT ?? 'unknown'));
}

console.log(passed(listed.length, first.later));
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
node --test scripts/untagged.test.mjs
```

Expected: PASS, seven tests.

- [ ] **Step 5: Commit**

```bash
git add scripts/lib/untagged.mjs scripts/check-untagged.mjs scripts/untagged.test.mjs
git commit -m "ci(release): find merged release pull requests left untagged"
```

Expected: one commit.

### Task 3: The job that turns main red

**Implements:** CATCH-1, CATCH-2, CATCH-6

**Test:** `node --test scripts/workflow.test.mjs`

**Files:**
- Modify: `.github/workflows/ci.yml`
- Test: `scripts/workflow.test.mjs`

**Interfaces:**
- Consumes: `scripts/check-untagged.mjs` from Task 2; the `release-please` job's result.
- Produces: the job `untagged`, named "No merged release pull request left untagged".

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
test('only administrators can make, move or delete a release tag (spec PROT-1a)', () => {
=======
test('a job turns every run on main red while a merged release pull request waits for its tag, reading and nothing more (untagged spec CATCH-1, CATCH-2, CATCH-6)', () => {
  const untagged = job('untagged');

  assert.ok(untagged.includes('name: No merged release pull request left untagged'));
  assert.ok(untagged.includes("if: github.event_name == 'push' && !cancelled()"));
  assert.ok(untagged.includes('needs: release-please'));
  assert.match(untagged, /\n {4}permissions:\r?\n {6}contents: read\r?\n {6}pull-requests: read\r?\n {4}steps:/u);
  assert.ok(untagged.includes('fetch-depth: 0'));
  assert.ok(untagged.includes('run: node scripts/check-untagged.mjs'));
  assert.ok(untagged.includes('GH_TOKEN: ${{ github.token }}'));
  assert.ok(untagged.includes('RELEASE_PLEASE_RESULT: ${{ needs.release-please.result }}'));
  assert.ok(!untagged.includes('environment:'));
  assert.ok(!untagged.includes('RELEASE_PLEASE_TOKEN'));
});

test('only administrators can make, move or delete a release tag (spec PROT-1a)', () => {
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```bash
node --test scripts/workflow.test.mjs
```

Expected: FAIL, "the job untagged is in the workflow".

- [ ] **Step 3: Write the job**

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
  # Whether this commit is a release with something left to publish, from facts that are still true when a job
  # is run again (spec PUB-2a).
=======
  # Fails while a merged release pull request is still waiting for its tag, on every run on main, so one
  # release-please left untagged is never missed. It runs when the release-please job failed too, and reads and
  # writes nothing more (untagged spec CATCH-1, CATCH-2).
  untagged:
    name: No merged release pull request left untagged
    if: github.event_name == 'push' && !cancelled()
    needs: release-please
    runs-on: ubuntu-24.04
    permissions:
      contents: read
      pull-requests: read
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: 0
      - uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - run: node scripts/check-untagged.mjs
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          RELEASE_PLEASE_RESULT: ${{ needs.release-please.result }}

  # Whether this commit is a release with something left to publish, from facts that are still true when a job
  # is run again (spec PUB-2a).
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```bash
node --test scripts/workflow.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/ci.yml scripts/workflow.test.mjs
git commit -m "ci(release): fail every run on main while a release is untagged"
```

Expected: one commit.

### Task 4: The guide: a release pull request per package, and the fix for an untagged one

**Implements:** DOCS-1, DOCS-2, CATCH-7

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`
- Test: `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: `ENTRY` from `scripts/lib/untagged.mjs` (Task 2); the job name from Task 3.
- Produces: the entry "A merged release pull request is not tagged" under "When a release fails".

- [ ] **Step 1: Write the failing tests**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
import { ROOT } from './lib/run.mjs';
=======
import { ROOT } from './lib/run.mjs';
import { ENTRY } from './lib/untagged.mjs';
>>>>>>> replace
<<<<<<< find
test("the guide says how a reader is released on its own, and how its first release is made (yak-graph spec VERS-2)", () => {
=======
test('the guide says each package has a release pull request of its own, released and approved on its own (untagged spec DOCS-1)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  for (const said of [
    'one release pull request open for each package',
    'each release waits for its own approval',
    'its own notes, its own release pull request, and its own tag',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide says how to fix a merged release pull request left untagged, under the title the check names (untagged spec DOCS-2, CATCH-7)', () => {
  const text = guide.replace(/\s+/gu, ' ');
  const entry = text.indexOf(`- **${ENTRY}.**`);

  assert.ok(entry > text.indexOf('### When a release fails'));

  for (const said of [
    '"No merged release pull request left untagged"',
    'run it again',
    'gh release create <tag> --target <merge commit> --title <title> --notes-file <file>',
    '`yak-reader-csharp: v0.2.0`',
    'gh pr edit <number> --remove-label "autorelease: pending" --add-label "autorelease: tagged"',
    "Run every job of the merge commit's CI run again",
  ]) {
    assert.ok(text.slice(entry).includes(said), said);
  }
});

test("the guide says how a reader is released on its own, and how its first release is made (yak-graph spec VERS-2)", () => {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
node --test scripts/contributing.test.mjs
```

Expected: FAIL in the two new tests.

- [ ] **Step 3: Write the guide**

```md edit path=CONTRIBUTING.md
<<<<<<< find
A release is two acts of the owner's: merging the release pull request, and approving the
publishing job. Nothing else publishes. release-please keeps the release pull request open and up
to date from the commits on `main`; it holds the next version, written into every file that
carries it, and the notes.
=======
A release is two acts of the owner's: merging a release pull request, and approving the
publishing job. Nothing else publishes. release-please keeps one release pull request open for
each package with something to release, the analyzer's and each reader's, up to date from the
commits on `main`; each holds its package's next version, written into every file that carries
it, and its notes. Merging one releases that package alone. Each merge is its own commit and its own run on
`main`, whose publishing job publishes only the releases tagged on that commit, so each release
waits for its own approval.
>>>>>>> replace
<<<<<<< find
written into its project file and its package under `npm/readers/`, its own notes, its own entry in
the release pull request, and its own tag, `yak-reader-csharp-v0.1.0` for one.
=======
written into its project file and its package under `npm/readers/`, its own notes, its own
release pull request, and its own tag, `yak-reader-csharp-v0.1.0` for one.
>>>>>>> replace
<<<<<<< find
A reader's release is made as the analyzer's is: the merge of the release pull request and the
=======
A reader's release is made as the analyzer's is: the merge of its release pull request and the
>>>>>>> replace
<<<<<<< find
- **A published package cannot be installed.** One of the five check jobs fails. Mark that
  version deprecated on npmjs.com with a line saying why, and fix it in the next version.
=======
- **A published package cannot be installed.** One of the five check jobs fails. Mark that
  version deprecated on npmjs.com with a line saying why, and fix it in the next version.
- **A merged release pull request is not tagged.** The job "No merged release pull request left
  untagged" fails on every push to `main` while one is, naming it. When that run's release-please
  job failed, run it again: it tags the pull request as usual. When it passed, release-please will
  not tag it, and the owner does it by hand with `gh`, as an administrator, whom the rule on the
  release tags lets through:
  1. Make the tag and the GitHub release together on the pull request's merge commit, with that
     version's section of the package's `CHANGELOG.md` in a file as the notes:
     `gh release create <tag> --target <merge commit> --title <title> --notes-file <file>`. The
     tag and title are release-please's: `v0.18.1` for both, for the analyzer; the tag
     `yak-reader-csharp-v0.2.0` with the title `yak-reader-csharp: v0.2.0`, for a reader.
  2. Relabel the pull request, so release-please stops aborting:
     `gh pr edit <number> --remove-label "autorelease: pending" --add-label "autorelease: tagged"`.
  3. Run every job of the merge commit's CI run again. It publishes the version after the usual
     approval, and its release-please job opens the next release pull request.

  Then find why release-please left it untagged before the next release, since the next release
  pull request may meet the same cause.
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
node --test scripts/contributing.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add CONTRIBUTING.md scripts/contributing.test.mjs
git commit -m "docs(release): describe release pull requests per package and the untagged fix"
```

Expected: one commit.

### Task 5: `--direct` in 0.18.1's notes

**Implements:** DOCS-3

**Test:** `grep -qF '* **impact:** list every direct use of a change with --direct ([64ff400]' CHANGELOG.md`

**Files:**
- Modify: `CHANGELOG.md`

**Interfaces:**
- Consumes: nothing.
- Produces: the 0.18.1 notes the owner copies into the GitHub release in UNBLOCK-1 step 2.

- [ ] **Step 1: Run the check to see it fail**

```bash
grep -qF '* **impact:** list every direct use of a change with --direct ([64ff400]' CHANGELOG.md
```

Expected: exit 1.

- [ ] **Step 2: Write the line**

```md edit path=CHANGELOG.md
<<<<<<< find
## [0.18.1](https://github.com/dabay6/yak-analyzer/compare/v0.18.0...v0.18.1) (2026-12-12)


### Bug Fixes
=======
## [0.18.1](https://github.com/dabay6/yak-analyzer/compare/v0.18.0...v0.18.1) (2026-12-12)


### Features

* **impact:** list every direct use of a change with --direct ([64ff400](https://github.com/dabay6/yak-analyzer/commit/64ff400a60230665d26e949d010fe567cd28e43f))


### Bug Fixes
>>>>>>> replace
```

- [ ] **Step 3: Run the check to see it pass**

```bash
grep -qF '* **impact:** list every direct use of a change with --direct ([64ff400]' CHANGELOG.md
```

Expected: exit 0.

- [ ] **Step 4: Commit**

```bash
git add CHANGELOG.md
git commit -m "docs(changelog): add the direct uses feature to 0.18.1"
```

Expected: one commit.

### Task 6: The hand release of 0.18.1, after the merge

**Implements:** UNBLOCK-1, UNBLOCK-2

**Check:** the pull request's description lists UNBLOCK-1's steps 2 to 4 for after its merge. After the
merge, the owner sees the merge's run red on "No merged release pull request left untagged", naming #97
and saying the release-please job passed; makes the tag and GitHub release `v0.18.1` on `e423a71` with
0.18.1's section of `CHANGELOG.md` as its notes, and relabels #97 `autorelease: tagged`, as the guide's
new entry says; runs every job of `e423a71`'s CI run again and approves the publishing job, so 0.18.1 is
on npm; and sees the analyzer's own release pull request open on
`release-please--branches--main--components--yak-analyzer` holding #99 to #101, with the next run's
"No merged release pull request left untagged" green.

**Files:** none.

**Interfaces:**
- Consumes: Tasks 1 to 5, merged.
- Produces: v0.18.1 tagged, released and published; the next release pull request.

- [ ] **Step 1: Write the steps into the pull request's description**

```text
After this merges (its own run is red on "No merged release pull request left untagged": expected):
1. gh release create v0.18.1 --target e423a71c01c652fbeb18d067c7364e47e655d29b --title v0.18.1 --notes-file notes.md
   (notes.md: the 0.18.1 section of CHANGELOG.md, with --direct)
2. gh pr edit 97 --remove-label "autorelease: pending" --add-label "autorelease: tagged"
3. Re-run every job of e423a71's CI run; approve the publishing job.
4. Check the analyzer's release pull request opened on release-please--branches--main--components--yak-analyzer with #99 to #101.
```

Expected: the description holds these steps when the pull request is opened.
