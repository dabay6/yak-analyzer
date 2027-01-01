# Publish the pull request's own build on merge: implementation plan

**Goal:** Merging a release pull request brings its approval up within minutes, publishes the files that pull
request's run built, and a forgotten approval shows when a Claude Code session starts here.

**Architecture:** In `.github/workflows/ci.yml` the jobs that build run on pull requests only, and a new job,
`take`, brings the merged pull request's files into the run on `main`, where the publishing job finds them as it
does today. The lookup and the reminder are each a module with no outside effects in `scripts/lib/`, tested with
made-up answers, and a thin script that asks GitHub.

**Spec:** docs/specs/2027-01-01-publish-the-pull-requests-build-design.md

**Implements:** CI-10, CI-11, TAKE-1 to TAKE-7, WAIT-10 to WAIT-14, DOC-1, SET-1, TEST-10

## Global constraints

- The owner's approval of the publishing job stays, in the environment `npm` (spec, PROT-2).
- Nothing is built on `main`, not even as a fallback (anti-goals).
- Only files whose recorded tree equals the merged commit's tree are published (TAKE-3).
- Each target's job stops after 60 minutes (CI-10). The lookup asks again for up to a minute (TAKE-2). The
  reminder takes at most 5 seconds (WAIT-14).
- The names of the jobs a pull request runs do not change, since the rule on `main` requires them (CI-10).
- The scripts need no package beyond Node itself (CONTRIBUTING.md), and every action is pinned by hash.

## The decisions this plan makes

Each is the session's call. The code of every task was written and run in a scratch clone of `85f373e` while this
plan was written.

1. **The files are kept on `main` as one artifact, `pkg-all`,** not as seven. TAKE-5 says they are uploaded again
   "under the same names": each packed file keeps its own name inside it. The publishing job downloads `pkg-*` as
   today, so its steps do not change.
2. **The names:** the job is `take`, "Take the pull request's files"; its script `scripts/take-built.mjs`; the
   artifact with the tree `built-tree`.
3. **Artifacts are downloaded by their number, with `gh` and `unzip`,** which GitHub's Ubuntu runners have. A run
   that was run again can hold a name twice, and the newer one is taken. Tried with the real files of #142: all
   seven came in 10 seconds and passed the dry run, and a wrong tree was refused.
4. **The reminder's hook gives up after 4 seconds itself,** so that it can say so before Claude Code stops it at 5.
5. **One hook output carries both the owner's lines and Claude's.** Claude Code's page shows no example with both,
   so it was tried with Claude Code 2.1.358: the line was shown, and Claude repeated it.
6. **The wait is counted from the start of the run.** With no build on `main`, that is minutes before the approval.
7. **The reminder names `dabay6/yak-analyzer` itself,** so a clone with other remotes asks the right repository.
8. **Release tags are read as plain tags.** release-please and the guide's `gh release create` both make those.

## Review focus

- **The lookup against real GitHub answers.** The tests use made-up ones. Task 5 runs the script on the pull
  request's own run before the merge, and the first push to `main` runs it on a merge that releases nothing.
- **A workflow mistake only GitHub shows,** such as a skipped job that skips the publish. The workflow's tests read
  it as text. Task 5 looks at the first run on `main`, and at the first release.
- **The reminder at its time limit.** The test without `gh` pins that a failed check is told and ends well. Running
  out of time takes the same path, which no test waits for.
- **A tag that is not a release's.** The pattern and the list of components in `scripts/lib/waiting.mjs` leave it
  out; the tests give it only release tags.

### Task 1: The reminder of a waiting approval

**Implements:** WAIT-10 to WAIT-14, TEST-10

**Test:** `node --test scripts/waiting.test.mjs`

**Files:**
- Create: `scripts/lib/waiting.mjs`, `scripts/remind-waiting.mjs`, `.claude/settings.json`
- Test: `scripts/waiting.test.mjs`

**Interfaces:**
- Consumes: `READERS` from `scripts/lib/readers.mjs`.
- Produces: `reminder({ ask, latest, now }): Promise<string[]>`, `hookOutput(lines): string` and
  `uncheckedOutput(why): string`.

- [ ] **Step 1: Write the failing test**

```js path=scripts/waiting.test.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT } from './lib/run.mjs';
import { hookOutput, reminder, uncheckedOutput } from './lib/waiting.mjs';

/** The time it is, in these tests. */
const NOW = Date.parse('2027-02-03T12:00:00Z');

/**
 * A run that waits, as GitHub gives it.
 *
 * @param {number} id - Its number, which its commit and its address are made from.
 * @param {string} startedAt - When it started.
 * @returns {Record<string, any>} The run.
 */
const run = (id, startedAt) => {
  return { head_sha: `commit-${id}`, html_url: `https://github.com/run/${id}`, id, run_started_at: startedAt };
};

/**
 * Asks for the reminder's lines with GitHub and npm answering as given.
 *
 * @param {object} given - The answers.
 * @param {Record<string, any>[]} given.runs - The runs that wait.
 * @param {Record<string, number>} [given.tags] - Each tag, and the number of the run whose commit it is on.
 * @param {boolean} [given.canApprove] - Whether the signed-in account can approve them.
 * @param {string} [given.environment] - The environment they wait for.
 * @param {() => Promise<string>} [given.latest] - npm's answer.
 * @returns {Promise<string[]>} The lines.
 */
const lines = ({ canApprove = true, environment = 'npm', latest = async () => '0.21.0', runs, tags = {} }) => {
  return reminder({
    ask: async (path) => {
      if (path.startsWith('actions/workflows/ci.yml/runs?')) {
        return { workflow_runs: runs };
      }

      if (path === 'git/matching-refs/tags/') {
        return Object.entries(tags).map(([tag, id]) => {
          return { object: { sha: `commit-${id}` }, ref: `refs/tags/${tag}` };
        });
      }

      assert.match(path, /^actions\/runs\/\d+\/pending_deployments$/u);

      return [{ current_user_can_approve: canApprove, environment: { name: environment } }];
    },
    latest,
    now: () => NOW,
  });
};

test('nothing is said when nothing waits (spec WAIT-12)', async () => {
  assert.deepEqual(await lines({ runs: [] }), []);
  assert.equal(hookOutput([]), '');
});

test('a release that waits is named, with how long it has waited and where to approve it (spec WAIT-10)', async () => {
  assert.deepEqual(await lines({ runs: [run(1, '2027-02-01T11:00:00Z')], tags: { 'v0.21.0': 9, 'v0.22.0': 1 } }), [
    'v0.22.0 has been waiting for your approval for 2 days: https://github.com/run/1',
  ]);
});

test('the wait is told in its largest whole unit', async () => {
  for (const [startedAt, said] of [
    ['2027-02-03T11:59:50Z', 'for 1 minute:'],
    ['2027-02-03T11:15:00Z', 'for 45 minutes:'],
    ['2027-02-03T10:30:00Z', 'for 1 hour:'],
    ['2027-02-02T12:00:00Z', 'for 1 day:'],
  ]) {
    const [line] = await lines({ runs: [run(1, startedAt)], tags: { 'v0.22.0': 1 } });

    assert.ok(line.includes(said), line);
  }
});

test('every release tagged on one commit is named', async () => {
  const told = await lines({
    latest: async () => '0.1.0',
    runs: [run(1, '2027-02-01T11:00:00Z')],
    tags: { 'yak-reader-csharp-v0.3.0': 1, 'yak-reader-sql-v0.2.0': 1 },
  });

  assert.equal(told.length, 2);
  assert.ok(told[0].startsWith('yak-reader-csharp-v0.3.0 has been waiting'));
  assert.ok(told[1].startsWith('yak-reader-sql-v0.2.0 has been waiting'));
});

test('an older release is not offered while a newer one of its package waits (spec WAIT-13)', async () => {
  const told = await lines({
    runs: [run(2, '2027-02-03T10:00:00Z'), run(1, '2027-02-01T11:00:00Z')],
    tags: { 'v0.9.0': 1, 'v0.10.0': 2 },
    latest: async () => '0.8.0',
  });

  assert.deepEqual(told, [
    'v0.10.0 has been waiting for your approval for 2 hours: https://github.com/run/2',
    'v0.9.0 has been waiting for your approval for 2 days, but v0.10.0 includes it, so its run can be rejected: https://github.com/run/1',
  ]);
});

test('nor once a newer one is on npm (spec WAIT-13)', async () => {
  const [line] = await lines({
    latest: async () => '0.23.0',
    runs: [run(1, '2027-02-01T11:00:00Z')],
    tags: { 'v0.22.0': 1 },
  });

  assert.ok(line.includes('but v0.23.0 includes it, so its run can be rejected'), line);
});

test('a newer release that is only tagged, or is of another package, replaces nothing (spec WAIT-13)', async () => {
  const told = await lines({
    runs: [run(1, '2027-02-01T11:00:00Z'), run(2, '2027-02-01T11:00:00Z')],
    tags: { 'v0.22.0': 1, 'v0.23.0': 9, 'yak-reader-csharp-v0.30.0': 2 },
  });

  assert.deepEqual(told, [
    'v0.22.0 has been waiting for your approval for 2 days: https://github.com/run/1',
    'yak-reader-csharp-v0.30.0 has been waiting for your approval for 2 days: https://github.com/run/2',
  ]);
});

test('nothing is said to an account that cannot approve, or of another environment (spec WAIT-12)', async () => {
  const given = { runs: [run(1, '2027-02-01T11:00:00Z')], tags: { 'v0.22.0': 1 } };

  assert.deepEqual(await lines({ ...given, canApprove: false }), []);
  assert.deepEqual(await lines({ ...given, environment: 'release' }), []);
});

test('a release is offered as usual when npm does not answer (spec WAIT-14)', async () => {
  const told = await lines({
    latest: async () => {
      throw new Error('offline');
    },
    runs: [run(1, '2027-02-01T11:00:00Z')],
    tags: { 'v0.22.0': 1 },
  });

  assert.deepEqual(told, ['v0.22.0 has been waiting for your approval for 2 days: https://github.com/run/1']);
});

test('the owner and Claude get the same lines, and Claude is told to repeat them (spec WAIT-10, WAIT-11)', () => {
  const said = JSON.parse(hookOutput(['one', 'two']));

  assert.equal(said.systemMessage, 'one\ntwo');
  assert.equal(said.hookSpecificOutput.hookEventName, 'SessionStart');
  assert.match(said.hookSpecificOutput.additionalContext, /Repeat these lines in your first reply.*\none\ntwo$/u);
});

test('a check that failed is told to the owner alone (spec WAIT-14)', () => {
  assert.deepEqual(JSON.parse(uncheckedOutput('gh is not installed.')), {
    systemMessage: 'Could not check whether a release waits for your approval: gh is not installed.',
  });
});

test('without gh the hook says it could not check, and ends well (spec WAIT-14)', () => {
  const ended = spawnSync(process.execPath, [join(ROOT, 'scripts', 'remind-waiting.mjs')], {
    encoding: 'utf8',
    env: { PATH: '', Path: '' },
  });

  assert.equal(ended.status, 0);
  assert.deepEqual(JSON.parse(ended.stdout), {
    systemMessage: 'Could not check whether a release waits for your approval: gh is not installed.',
  });
});

test('Claude Code runs the hook when a session is started or resumed, for 5 seconds at most (spec WAIT-10, WAIT-14)', () => {
  const { hooks } = JSON.parse(readFileSync(join(ROOT, '.claude', 'settings.json'), 'utf8'));

  assert.deepEqual(hooks.SessionStart, [
    {
      hooks: [{ args: ['${CLAUDE_PROJECT_DIR}/scripts/remind-waiting.mjs'], command: 'node', timeout: 5, type: 'command' }],
      matcher: 'startup|resume',
    },
  ]);
});
```

- [ ] **Step 2: Run it, and see it fail**

```bash
node --test scripts/waiting.test.mjs
```

Expected: FAIL, since `scripts/lib/waiting.mjs` does not exist.

- [ ] **Step 3: Write the code**

```js path=scripts/lib/waiting.mjs
/**
 * The reminder of releases that wait for the owner's approval (pull request's build spec WAIT-10 to WAIT-14). Nothing
 * here starts a process or uses the network by itself: the hook hands it the questions and the clock, so the tests
 * can hand it others.
 */
import { READERS } from './readers.mjs';

/** The environment whose approval the publishing job waits for. */
const ENVIRONMENT = 'npm';

/** A release's tag: a reader's component and `-`, or nothing for the analyzer, then `v` and the version. */
const TAG = /^(?:(?<component>.+)-)?v(?<version>\d+\.\d+\.\d+)$/u;

/** A release's component: the analyzer's is empty, as in its tag. */
const COMPONENTS = new Set([
  '',
  ...READERS.map(({ component }) => {
    return component;
  }),
]);

/**
 * A release that waits for the approval.
 *
 * @typedef {object} Waiting
 * @property {string} component - Its component, empty for the analyzer.
 * @property {number} since - When its run started, in milliseconds.
 * @property {string} url - The address of its run, where it is approved.
 * @property {string} version - Its version.
 */

/**
 * What the reminder needs from outside.
 *
 * @typedef {object} Outside
 * @property {(path: string) => Promise<any>} ask - Asks GitHub's API for a path under the repository. It rejects when
 *   GitHub does not answer.
 * @property {(name: string) => Promise<string>} latest - The latest version of a package on npm. It rejects when npm
 *   does not answer.
 * @property {() => number} now - The time, in milliseconds.
 */

/**
 * Compares two versions.
 *
 * @param {string} a - A version.
 * @param {string} b - Another.
 * @returns {number} More than 0 when the first is newer, less when it is older, 0 when they are the same.
 */
const compare = (a, b) => {
  return a.localeCompare(b, 'en', { numeric: true });
};

/**
 * The tag of a release.
 *
 * @param {string} component - Its component, empty for the analyzer.
 * @param {string} version - Its version.
 * @returns {string} The tag.
 */
const tagOf = (component, version) => {
  return component === '' ? `v${version}` : `${component}-v${version}`;
};

/**
 * How long something has taken, in its largest whole unit.
 *
 * @param {number} ms - The time, in milliseconds.
 * @returns {string} For one, `2 days`.
 */
const duration = (ms) => {
  const minutes = Math.max(1, Math.floor(ms / 60_000));
  const [count, unit] =
    minutes >= 1440 ? [Math.floor(minutes / 1440), 'day'] : minutes >= 60 ? [Math.floor(minutes / 60), 'hour'] : [minutes, 'minute'];

  return `${count} ${unit}${count === 1 ? '' : 's'}`;
};

/**
 * The releases that wait for an approval the signed-in account can give.
 *
 * @param {Outside['ask']} ask - Asks GitHub.
 * @returns {Promise<Waiting[]>} The releases.
 */
const waitingReleases = async (ask) => {
  const { workflow_runs: runs } = await ask('actions/workflows/ci.yml/runs?branch=main&event=push&status=waiting&per_page=100');

  if (runs.length === 0) {
    return [];
  }

  const [refs, ...pending] = await Promise.all([
    ask('git/matching-refs/tags/'),
    ...runs.map(({ id }) => {
      return ask(`actions/runs/${id}/pending_deployments`);
    }),
  ]);

  return runs.flatMap((run, i) => {
    const canApprove = pending[i].some(({ current_user_can_approve: can, environment }) => {
      return can && environment.name === ENVIRONMENT;
    });

    if (!canApprove) {
      return [];
    }

    return refs.flatMap(({ object, ref }) => {
      const { component = '', version } = TAG.exec(ref.replace('refs/tags/', ''))?.groups ?? {};

      return object.sha === run.head_sha && version !== undefined && COMPONENTS.has(component)
        ? [{ component, since: Date.parse(run.run_started_at), url: run.html_url, version }]
        : [];
    });
  });
};

/**
 * The reminder's lines, one for each release that waits. An older release is not offered for approval once a newer
 * one of the same package waits too or is on npm, since the newer one holds its changes (spec WAIT-13).
 *
 * @param {Outside} outside - What it needs from outside.
 * @returns {Promise<string[]>} The lines, none when nothing waits.
 */
export async function reminder({ ask, latest, now }) {
  const waiting = await waitingReleases(ask);
  const newest = new Map();

  for (const component of new Set(waiting.map((release) => release.component))) {
    // npm only tells of a newer version, so a release is offered as usual when npm does not answer (spec WAIT-14).
    const published = await latest(`@dabay6/${component === '' ? 'yak-analyzer' : component}`).catch(() => {
      return '0.0.0';
    });
    const versions = waiting
      .filter((release) => {
        return release.component === component;
      })
      .map(({ version }) => {
        return version;
      });

    newest.set(component, [published, ...versions].toSorted(compare).at(-1));
  }

  return waiting.map(({ component, since, url, version }) => {
    const newer = newest.get(component);
    const told = `${tagOf(component, version)} has been waiting for your approval for ${duration(now() - since)}`;

    return compare(newer, version) > 0
      ? `${told}, but ${tagOf(component, newer)} includes it, so its run can be rejected: ${url}`
      : `${told}: ${url}`;
  });
}

/**
 * What the hook prints for Claude Code: the lines for the owner, and the same lines for Claude to repeat (spec
 * WAIT-11).
 *
 * @param {readonly string[]} lines - The reminder's lines.
 * @returns {string} The JSON, or nothing when nothing waits (spec WAIT-12).
 */
export function hookOutput(lines) {
  if (lines.length === 0) {
    return '';
  }

  const text = lines.join('\n');

  return JSON.stringify({
    hookSpecificOutput: {
      additionalContext: `Releases wait for the user's approval. Repeat these lines in your first reply, with their addresses:\n${text}`,
      hookEventName: 'SessionStart',
    },
    systemMessage: text,
  });
}

/**
 * What the hook prints when it could not check, for the owner alone (spec WAIT-14).
 *
 * @param {string} why - Why it could not.
 * @returns {string} The JSON.
 */
export function uncheckedOutput(why) {
  return JSON.stringify({ systemMessage: `Could not check whether a release waits for your approval: ${why}` });
}
```

```js path=scripts/remind-waiting.mjs
/**
 * The hook Claude Code runs when a session is started or resumed here (`.claude/settings.json`): it reminds the owner
 * of each release that waits for their approval (pull request's build spec WAIT-10 to WAIT-14). It only reads, ends
 * within its limit, and never stops a session.
 */
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

import { hookOutput, reminder, uncheckedOutput } from './lib/waiting.mjs';

/** The repository whose releases it asks about, whatever a clone calls its remotes. */
const REPOSITORY = 'dabay6/yak-analyzer';

/** When it gives up, in milliseconds: soon enough to say so within the hook's own limit of 5 seconds. */
const LIMIT = 4000;

/** Stops every question still open at the limit. */
const signal = AbortSignal.timeout(LIMIT);

/**
 * Why the check failed, in a few words.
 *
 * @param {Error & { code?: number | string, stderr?: string }} error - What went wrong.
 * @returns {string} The reason.
 */
const reason = (error) => {
  if (signal.aborted) {
    return `GitHub did not answer within ${LIMIT / 1000} seconds.`;
  }

  return error.code === 'ENOENT' ? 'gh is not installed.' : (error.stderr?.trim().split('\n')[0] || error.message);
};

try {
  const lines = await reminder({
    ask: async (path) => {
      const { stdout } = await promisify(execFile)('gh', ['api', `repos/${REPOSITORY}/${path}`], {
        env: { ...process.env, GH_PROMPT_DISABLED: '1' },
        maxBuffer: 64 * 1024 * 1024,
        signal,
      });

      return JSON.parse(stdout);
    },
    latest: async (name) => {
      const answer = await fetch(`https://registry.npmjs.org/${name.replace('/', '%2f')}/latest`, { signal });

      if (!answer.ok) {
        throw new Error(`npmjs.com answered ${answer.status}`);
      }

      return (await answer.json()).version;
    },
    now: Date.now,
  });

  process.stdout.write(hookOutput(lines));
} catch (error) {
  process.stdout.write(uncheckedOutput(reason(error)));
}
```

```json path=.claude/settings.json
{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "startup|resume",
        "hooks": [
          {
            "type": "command",
            "command": "node",
            "args": ["${CLAUDE_PROJECT_DIR}/scripts/remind-waiting.mjs"],
            "timeout": 5
          }
        ]
      }
    ]
  }
}
```

- [ ] **Step 4: Run it, and see it pass**

```bash
node --test scripts/waiting.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat: remind of a release that waits for approval"
```

Expected: one commit with the files above.

### Task 2: Finding and taking the pull request's files

**Implements:** TAKE-2, TAKE-3, TAKE-4, TAKE-7, TEST-10

**Test:** `node --test scripts/taken.test.mjs scripts/publishing.test.mjs`

**Files:**
- Create: `scripts/lib/taken.mjs`, `scripts/take-built.mjs`
- Modify: `scripts/lib/run.mjs`, `scripts/dry-run-publish.mjs`
- Test: `scripts/taken.test.mjs`, `scripts/publishing.test.mjs`

**Interfaces:**
- Consumes: `DIST`, `fail`, `git`, `output`, `sleep`, `TARGETS` and `thisCommit` from `scripts/lib/run.mjs`.
- Produces: `find(commit, tree, { ask, readTree, wait })`, which gives `{ artifacts, url }` or `{ wrong }`;
  `ENTRY`, the title of the guide's entry, for Task 4; `scripts/take-built.mjs`, which fills `dist/` and hands the
  workflow `built`, for Task 3; and `releaseLines(published, stored, built)`, whose third argument the publishing
  script reads from `YAK_ANALYZER_BUILT_BY`.

- [ ] **Step 1: Write the failing test**

```js path=scripts/taken.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ENTRY, failure, find, PACKED, TREE } from './lib/taken.mjs';

/** The merged commit, its tree and the pull request's last commit, in these tests. */
const COMMIT = '5bcfeda465e7abd06ead980b2b1062469f612055';
const MERGED_TREE = '95f9cf5b2663bc606014c594e9d0bdb8b5bfda83';
const HEAD = '28c4cf408767071bba79e8fda88ead7f768cab74';

/** The pull request, as GitHub gives it. */
const PULL = { head: { sha: HEAD }, merge_commit_sha: COMMIT, merged_at: '2027-01-01T13:56:50Z', number: 142 };

/**
 * A run, as GitHub gives it.
 *
 * @param {number} id - Its number.
 * @param {string | null} conclusion - How it ended, or nothing while it runs.
 * @param {string} createdAt - When it was made.
 * @returns {Record<string, any>} The run.
 */
const run = (id, conclusion = 'success', createdAt = '2027-01-01T13:33:13Z') => {
  return { conclusion, created_at: createdAt, html_url: `https://github.com/run/${id}`, id };
};

/**
 * A run's artifacts, as GitHub gives them.
 *
 * @param {Partial<import('./lib/taken.mjs').Artifact>} [changed] - What to change in each.
 * @returns {import('./lib/taken.mjs').Artifact[]} The artifacts.
 */
const artifacts = (changed = {}) => {
  return [TREE, ...PACKED].map((name, id) => {
    return { created_at: '2027-01-01T13:50:00Z', expired: false, id, name, ...changed };
  });
};

/**
 * Looks for the files with GitHub answering as given.
 *
 * @param {object} [given] - The answers.
 * @param {(asked: number) => Record<string, any>[]} [given.pulls] - The commit's pull requests, by how often they
 *   were asked for.
 * @param {Record<string, any>[]} [given.runs] - The runs on the pull request's last commit.
 * @param {import('./lib/taken.mjs').Artifact[]} [given.made] - The run's artifacts.
 * @param {string} [given.built] - The tree the run recorded.
 * @returns {{ asked: string[], found: ReturnType<typeof find>, waited: number }} What was asked and found, and the
 *   seconds waited.
 */
const look = ({ built = MERGED_TREE, made = artifacts(), pulls = () => [PULL], runs = [run(1)] } = {}) => {
  const asked = [];
  let times = 0;
  let waited = 0;
  const found = find(COMMIT, MERGED_TREE, {
    ask: (path) => {
      asked.push(path);

      if (path === `commits/${COMMIT}/pulls`) {
        times += 1;

        return pulls(times);
      }

      return path.startsWith('actions/workflows/') ? { workflow_runs: runs } : { artifacts: made };
    },
    readTree: ({ name }) => {
      assert.equal(name, TREE);

      return built;
    },
    wait: (seconds) => {
      waited += seconds;
    },
  });

  return { asked, found, waited };
};

test("the merged pull request's run gives its seven packed artifacts, and its address (spec TAKE-1, TAKE-2)", () => {
  const { asked, found, waited } = look();

  assert.deepEqual(asked, [
    `commits/${COMMIT}/pulls`,
    `actions/workflows/ci.yml/runs?event=pull_request&head_sha=${HEAD}&per_page=100`,
    'actions/runs/1/artifacts?per_page=100',
  ]);
  assert.equal(found.url, 'https://github.com/run/1');
  assert.deepEqual(
    found.artifacts.map(({ name }) => name),
    PACKED
  );
  assert.equal(PACKED.length, 7);
  assert.equal(waited, 0);
});

test('the newest run that passed is taken, not a newer one that failed or still runs (spec TAKE-2)', () => {
  const { asked } = look({
    runs: [
      run(1, 'success', '2027-01-01T10:00:00Z'),
      run(2, 'success', '2027-01-01T11:00:00Z'),
      run(3, 'failure', '2027-01-01T12:00:00Z'),
      run(4, null, '2027-01-01T13:00:00Z'),
    ],
  });

  assert.equal(asked.at(-1), 'actions/runs/2/artifacts?per_page=100');
});

test('of two artifacts of one name, which a run that was run again can hold, the newer is taken', () => {
  const newer = artifacts({ created_at: '2027-01-02T09:00:00Z' }).map((artifact) => {
    return { ...artifact, id: artifact.id + 100 };
  });
  const { found } = look({ made: [...artifacts(), ...newer] });

  assert.ok(found.artifacts.every(({ id }) => id > 100));
});

test('GitHub is asked again while it has not linked the commit to its pull request yet (spec TAKE-2)', () => {
  const { found, waited } = look({ pulls: (asked) => (asked < 3 ? [] : [PULL]) });

  assert.equal(found.url, 'https://github.com/run/1');
  assert.equal(waited, 20);
});

test('a commit no pull request was merged as stops the job after a minute (spec TAKE-2, TAKE-4)', () => {
  const others = [
    { ...PULL, merge_commit_sha: 'another' },
    { ...PULL, merged_at: null },
  ];
  const { found, waited } = look({ pulls: () => others });

  assert.equal(found.wrong, `GitHub names no pull request whose merge commit is ${COMMIT}.`);
  assert.equal(waited, 60);
});

test('a pull request with no run that passed stops it, naming the pull request (spec TAKE-4)', () => {
  const { found, waited } = look({ runs: [run(1, 'failure')] });

  assert.equal(found.wrong, `#142 has no run of ci.yml that passed as a whole on its last commit, ${HEAD}.`);
  assert.equal(waited, 60);
});

test('files that expired or are missing stop it at once, naming them and the run (spec TAKE-4)', () => {
  const made = artifacts().filter(({ name }) => name !== 'pkg-main');
  const readers = made.find(({ name }) => name === 'pkg-readers');

  readers.expired = true;

  const { found, waited } = look({ made });

  assert.equal(found.wrong, 'Files have expired or are missing from the run of #142, https://github.com/run/1: pkg-main, pkg-readers.');
  assert.equal(waited, 0);
});

test('a tree that is not the merged one stops it at once, naming both (spec TAKE-3, TAKE-4)', () => {
  const { found, waited } = look({ built: 'another' });

  assert.equal(
    found.wrong,
    `What was merged is not what was built by the run of #142, https://github.com/run/1: it built the tree another, and ${COMMIT} has ${MERGED_TREE}.`
  );
  assert.equal(waited, 0);
});

test('GitHub not answering is asked again, then stops it, saying to run the job again (spec TAKE-2, TAKE-4)', () => {
  const { found, waited } = look({
    pulls: () => {
      throw new Error('HTTP 502');
    },
  });

  assert.equal(found.wrong, 'GitHub did not answer, so run this job again: HTTP 502');
  assert.equal(waited, 60);
});

test('the message says nothing is published, and points to the guide (spec TAKE-4)', () => {
  assert.equal(
    failure('It broke.'),
    `It broke.\nNothing is published. See "${ENTRY}" under "When a release fails" in CONTRIBUTING.md.`
  );
});
```

```js edit path=scripts/publishing.test.mjs
<<<<<<< find
  assert.deepEqual(releaseLines(published, false), {
=======
  const built = 'https://github.com/dabay6/yak-analyzer/actions/runs/1';

  assert.deepEqual(releaseLines(published, false, built), {
>>>>>>> replace
<<<<<<< find
@dabay6/yak-analyzer-linux-x64, @dabay6/yak-analyzer. No token was stored for this run, so they were published by trusted publishing.',
=======
@dabay6/yak-analyzer-linux-x64, @dabay6/yak-analyzer. No token was stored for this run, so they were published by trusted publishing. They were built and tested by https://github.com/dabay6/yak-analyzer/actions/runs/1.',
>>>>>>> replace
<<<<<<< find
@dabay6/yak-reader-csharp. No token was stored for this run, so they were published by trusted publishing.',
=======
@dabay6/yak-reader-csharp. No token was stored for this run, so they were published by trusted publishing. They were built and tested by https://github.com/dabay6/yak-analyzer/actions/runs/1.',
>>>>>>> replace
<<<<<<< find
releaseLines(published, true)['yak-reader-csharp-v0.3.0']
=======
releaseLines(published, true, built)['yak-reader-csharp-v0.3.0']
>>>>>>> replace
<<<<<<< find
so it does not show which way npm took.'
  );
  assert.deepEqual(releaseLines(new Map(), false), {});
=======
so it does not show which way npm took. They were built and tested by https://github.com/dabay6/yak-analyzer/actions/runs/1.'
  );
  assert.deepEqual(releaseLines(new Map(), false, built), {});
>>>>>>> replace
<<<<<<< find
the run published (spec PUB-13)", () => {
=======
the run published, and links the run that built them (spec PUB-13; pull request's build spec TAKE-7)", () => {
>>>>>>> replace
```

- [ ] **Step 2: Run it, and see it fail**

```bash
node --test scripts/taken.test.mjs scripts/publishing.test.mjs
```

Expected: FAIL, since `scripts/lib/taken.mjs` does not exist.

- [ ] **Step 3: Write the code**

```js path=scripts/lib/taken.mjs
/**
 * Which files a push to `main` publishes: the ones the merged pull request's own run built (pull request's build
 * spec TAKE-1 to TAKE-4). Nothing here starts a process, reads a file or waits by itself: the script hands it the
 * question to GitHub, the read of the recorded tree and the sleep, so the tests can hand it others.
 */
import { TARGETS } from './run.mjs';

/** The title of the guide's entry that says what to do, under "When a release fails" (spec DOC-1). */
export const ENTRY = "The pull request's files cannot be taken";

/** The artifact that holds the tree a pull request's run built (spec CI-11). */
export const TREE = 'built-tree';

/** The artifacts that hold the packed files. */
export const PACKED = [
  'pkg-main',
  'pkg-readers',
  ...TARGETS.map((target) => {
    return `pkg-${target}`;
  }),
];

/** How many times GitHub is asked before the job fails: with the waits between, for a minute (spec TAKE-2). */
const TRIES = 7;

/** How long to wait between two of them, in seconds. */
const GAP = 10;

/**
 * An artifact, as GitHub's API gives it.
 *
 * @typedef {object} Artifact
 * @property {number} id - Its number.
 * @property {string} name - Its name.
 * @property {boolean} expired - Whether GitHub has deleted its files.
 * @property {string} created_at - When it was made.
 */

/**
 * What the lookup needs from outside.
 *
 * @typedef {object} Outside
 * @property {(path: string) => any} ask - Asks GitHub's API for a path under the repository. It throws when GitHub
 *   does not answer.
 * @property {(artifact: Artifact) => string} readTree - Reads the tree an artifact records. It throws as `ask` does.
 * @property {(seconds: number) => void} wait - Waits.
 */

/**
 * What one look found: the artifacts to take and the run that made them, or what is wrong.
 *
 * @typedef {{ artifacts: Artifact[], url: string } | { again: boolean, wrong: string }} Look
 */

/**
 * The newest of some things GitHub made.
 *
 * @template {{ created_at: string }} T
 * @param {readonly T[]} made - The things.
 * @returns {T | undefined} The newest, or nothing when there are none.
 */
const newest = (made) => {
  return made.toSorted((a, b) => {
    return Date.parse(b.created_at) - Date.parse(a.created_at);
  })[0];
};

/**
 * Looks once for the merged pull request's files. `again` says that what is wrong may pass by itself, since GitHub
 * can take a moment to link a commit to its pull request or to record a run's result.
 *
 * @param {string} commit - The commit this run is for.
 * @param {string} tree - Its tree.
 * @param {Outside} outside - What it needs from outside.
 * @returns {Look} What it found.
 */
const look = (commit, tree, { ask, readTree }) => {
  const pull = ask(`commits/${commit}/pulls`).find(({ merge_commit_sha: merged, merged_at: at }) => {
    return at !== null && merged === commit;
  });

  if (pull === undefined) {
    return { again: true, wrong: `GitHub names no pull request whose merge commit is ${commit}.` };
  }

  const head = pull.head.sha;
  const runs = ask(`actions/workflows/ci.yml/runs?event=pull_request&head_sha=${head}&per_page=100`).workflow_runs;
  const run = newest(
    runs.filter(({ conclusion }) => {
      return conclusion === 'success';
    })
  );

  if (run === undefined) {
    return { again: true, wrong: `#${pull.number} has no run of ci.yml that passed as a whole on its last commit, ${head}.` };
  }

  const from = `the run of #${pull.number}, ${run.html_url}`;
  const { artifacts } = ask(`actions/runs/${run.id}/artifacts?per_page=100`);

  // A run that was run again can hold a name twice.
  const kept = new Map(
    [TREE, ...PACKED].map((name) => {
      return [
        name,
        newest(
          artifacts.filter((artifact) => {
            return artifact.name === name && !artifact.expired;
          })
        ),
      ];
    })
  );
  const missing = [...kept.keys()].filter((name) => {
    return kept.get(name) === undefined;
  });

  if (missing.length > 0) {
    return { again: false, wrong: `Files have expired or are missing from ${from}: ${missing.join(', ')}.` };
  }

  const built = readTree(kept.get(TREE));

  if (built !== tree) {
    return { again: false, wrong: `What was merged is not what was built by ${from}: it built the tree ${built}, and ${commit} has ${tree}.` };
  }

  return {
    artifacts: PACKED.map((name) => {
      return kept.get(name);
    }),
    url: run.html_url,
  };
};

/**
 * Finds the files the merged pull request's run built, asking again for up to a minute while what is wrong may pass
 * by itself.
 *
 * @param {string} commit - The commit this run is for.
 * @param {string} tree - Its tree.
 * @param {Outside} outside - What it needs from outside.
 * @returns {{ artifacts: Artifact[], url: string } | { wrong: string }} The artifacts and the address of the run that
 *   made them, or what is wrong.
 */
export function find(commit, tree, outside) {
  /** @type {Look} */
  let found = { again: true, wrong: '' };

  for (let i = 0; i < TRIES && 'again' in found && found.again; i += 1) {
    if (i > 0) {
      outside.wait(GAP);
    }

    try {
      found = look(commit, tree, outside);
    } catch (error) {
      found = { again: true, wrong: unanswered(error) };
    }
  }

  return found;
}

/**
 * What is wrong when GitHub does not answer.
 *
 * @param {Error} error - What went wrong with the question.
 * @returns {string} The line.
 */
export function unanswered(error) {
  return `GitHub did not answer, so run this job again: ${error.message}`;
}

/**
 * The message of a job that could not take the files: what is wrong, and where the guide says what to do.
 *
 * @param {string} wrong - What is wrong.
 * @returns {string} The message.
 */
export function failure(wrong) {
  return `${wrong}\nNothing is published. See "${ENTRY}" under "When a release fails" in CONTRIBUTING.md.`;
}
```

```js path=scripts/take-built.mjs
/**
 * Takes the packed files the merged pull request's run built into `dist/` (pull request's build spec TAKE-1 to
 * TAKE-4), and hands the workflow that run's address as `built`. It never builds: when the files cannot be had, or
 * the run built anything other than what was merged, it fails.
 */
import { spawnSync } from 'node:child_process';
import { closeSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { DIST, fail, git, output, sleep, thisCommit } from './lib/run.mjs';
import { failure, find, unanswered } from './lib/taken.mjs';

/** Where a downloaded artifact waits to be unpacked. */
const scratch = mkdtempSync(join(tmpdir(), 'take-built-'));

process.on('exit', () => {
  rmSync(scratch, { force: true, recursive: true });
});

/**
 * Runs a program, and throws when it fails.
 *
 * @param {string} program - The program.
 * @param {readonly string[]} args - Its arguments.
 * @param {import('node:child_process').StdioOptions} [stdio] - Where its output goes.
 * @returns {string} What it printed, when its output is kept.
 */
const run = (program, args, stdio = 'pipe') => {
  const ended = spawnSync(program, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, stdio });

  if (ended.status !== 0) {
    throw new Error(`${program} ${args.join(' ')} failed: ${ended.error?.message ?? ended.stderr.trim()}`);
  }

  return ended.stdout;
};

/**
 * Downloads an artifact and unpacks it into a folder.
 *
 * @param {import('./lib/taken.mjs').Artifact} artifact - The artifact.
 * @param {string} folder - The folder.
 */
const unpack = ({ id, name }, folder) => {
  const zip = join(scratch, `${name}.zip`);
  const file = openSync(zip, 'w');

  try {
    run('gh', ['api', `repos/{owner}/{repo}/actions/artifacts/${id}/zip`], ['ignore', file, 'pipe']);
  } finally {
    closeSync(file);
  }

  run('unzip', ['-o', '-q', zip, '-d', folder]);
};

/** The artifacts to take and the run that made them, or what is wrong. */
const found = find(thisCommit(), git(['rev-parse', 'HEAD^{tree}']), {
  ask: (path) => {
    return JSON.parse(run('gh', ['api', `repos/{owner}/{repo}/${path}`]));
  },
  readTree: (artifact) => {
    unpack(artifact, scratch);

    return readFileSync(join(scratch, 'tree.txt'), 'utf8').trim();
  },
  wait: sleep,
});

if ('wrong' in found) {
  fail(failure(found.wrong));
}

mkdirSync(DIST, { recursive: true });

for (const artifact of found.artifacts) {
  try {
    unpack(artifact, DIST);
  } catch (error) {
    fail(failure(unanswered(error)));
  }

  console.log(`took ${artifact.name}`);
}

output('built', found.url);
```

```js edit path=scripts/lib/run.mjs
<<<<<<< find
 * published, and whether a token was stored for it (spec PUB-13).
=======
 * published, whether a token was stored for it (spec PUB-13), and the pull request's run that built them, which npm's
 * provenance does not name (pull request's build spec TAKE-7).
>>>>>>> replace
<<<<<<< find
 * @param {boolean} stored - Whether a token was stored for the run.
=======
 * @param {boolean} stored - Whether a token was stored for the run.
 * @param {string} built - The address of the run that built the packages.
>>>>>>> replace
<<<<<<< find
export function releaseLines(published, stored) {
=======
export function releaseLines(published, stored, built) {
>>>>>>> replace
<<<<<<< find
${names.join(', ')}. ${way}`];
=======
${names.join(', ')}. ${way} They were built and tested by ${built}.`];
>>>>>>> replace
```

```js edit path=scripts/dry-run-publish.mjs
<<<<<<< find
  const stored = (process.env.NODE_AUTH_TOKEN ?? '') !== '';
=======
  const stored = (process.env.NODE_AUTH_TOKEN ?? '') !== '';
  const built = process.env.YAK_ANALYZER_BUILT_BY;
>>>>>>> replace
<<<<<<< find
releaseLines(published, stored)
=======
releaseLines(published, stored, built)
>>>>>>> replace
<<<<<<< find
/** The commit this run built. Asked only when publishing. */
=======
/** The commit this run is for. Asked only when publishing. */
>>>>>>> replace
```

- [ ] **Step 4: Run it, and see it pass**

```bash
node --test scripts/taken.test.mjs scripts/publishing.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "ci: find the files the merged pull request's run built"
```

Expected: one commit with the files above.

### Task 3: The workflow

**Implements:** CI-10, CI-11, TAKE-1, TAKE-5, TAKE-6, TAKE-7

**Test:** `node --test scripts/workflow.test.mjs`

**Files:**
- Modify: `.github/workflows/ci.yml`
- Test: `scripts/workflow.test.mjs`

**Interfaces:**
- Consumes: `scripts/take-built.mjs` and its output `built`, and `YAK_ANALYZER_BUILT_BY` (Task 2).
- Produces: the artifact `built-tree` with `tree.txt`, on a pull request's run; the job `take` and the artifact
  `pkg-all`, on a push to `main`.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
/** The four jobs a pull request runs
=======
/** The jobs a pull request alone runs: what is linted, tested, built and packed (pull request's build spec CI-10). */
const BUILDING = ['pack-main', 'pack-readers', 'target', 'rehearse'];

/** The four jobs a pull request runs
>>>>>>> replace
<<<<<<< find
test('a pull request merges only once
=======
test("what is linted, tested, built and packed runs on a pull request alone (pull request's build spec CI-10)", () => {
  for (const key of BUILDING) {
    assert.match(job(key), /\n {4}if: github\.event_name == 'pull_request'\r?\n/u, key);
  }

  assert.match(job('target'), /\n {4}timeout-minutes: 60\r?\n/u);
});

test("the pull request's run records the tree it built, once everything is packed (pull request's build spec CI-11)", () => {
  const rehearse = job('rehearse');

  assert.ok(rehearse.includes("run: git rev-parse 'HEAD^{tree}' > tree.txt"));
  assert.match(rehearse, /name: built-tree\r?\n {10}path: tree\.txt\r?\n {10}if-no-files-found: error/u);
});

test("every push to main takes the files of the pull request's run, tries their publishing and keeps them, reading and nothing more (pull request's build spec TAKE-1, TAKE-5)", () => {
  const take = job('take');
  const taken = take.indexOf('run: node scripts/take-built.mjs');
  const tried = take.indexOf('run: node scripts/dry-run-publish.mjs --all');
  const kept = take.indexOf('uses: actions/upload-artifact@');

  assert.match(take, /\n {4}if: github\.event_name == 'push'\r?\n/u);
  assert.match(
    take,
    /\n {4}permissions:\r?\n {6}actions: read\r?\n {6}contents: read\r?\n {6}pull-requests: read\r?\n {4}outputs:/u
  );
  assert.ok(taken >= 0 && taken < tried, 'the files are taken before their publishing is tried');
  assert.ok(tried < kept, 'they are kept once their publishing was tried');
  assert.match(take, /name: pkg-all\r?\n {10}path: dist\/\*\.tgz\r?\n {10}if-no-files-found: error/u);
  assert.ok(take.includes('built: ${{ steps.take.outputs.built }}'));
  assert.ok(job('publish').includes('YAK_ANALYZER_BUILT_BY: ${{ needs.take.outputs.built }}'));

  for (const absent of ['needs:', 'environment:', 'secrets.', 'cargo ', 'scripts/pack']) {
    assert.ok(!take.includes(absent), absent);
  }
});

test('a pull request merges only once
>>>>>>> replace
<<<<<<< find
  assert.match(job('publish'), /needs: \[release-facts, pack-main, target, pack-readers, rehearse\]/u);
=======
  assert.match(job('publish'), /needs: \[release-facts, take\]/u);
>>>>>>> replace
```

- [ ] **Step 2: Run it, and see it fail**

```bash
node --test scripts/workflow.test.mjs
```

Expected: FAIL, since the building jobs still run on `main` and there is no job `take`.

- [ ] **Step 3: Write the code**

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
  pack-main:
    name: Pack the main package
=======
  # These jobs run only on a pull request (pull request's build spec CI-10). A push to main publishes what they kept.
  pack-main:
    name: Pack the main package
    if: github.event_name == 'pull_request'
>>>>>>> replace
<<<<<<< find
    name: Pack the readers
=======
    name: Pack the readers
    if: github.event_name == 'pull_request'
>>>>>>> replace
<<<<<<< find
    name: ${{ matrix.target }}
    needs: pack-main
=======
    name: ${{ matrix.target }}
    if: github.event_name == 'pull_request'
    needs: pack-main
    # The slowest target takes about 21 minutes. One that hung once ran for 6 hours.
    timeout-minutes: 60
>>>>>>> replace
<<<<<<< find
  # The publishing job's own steps, on every pull request and push, without publishing (spec PUB-17): every
  # packed file gathered as that job gathers them, and the dry run over all of them in the order they are
  # published.
=======
  # The publishing job's own steps, on every pull request, without publishing (spec PUB-17): every packed file
  # gathered as that job gathers them, and the dry run over all of them in the order they are published. Then it
  # records the tree this run built, GitHub's trial merge, for the push to main to compare with what was merged (pull
  # request's build spec CI-11).
>>>>>>> replace
<<<<<<< find
    name: Rehearse the publishing
=======
    name: Rehearse the publishing
    if: github.event_name == 'pull_request'
>>>>>>> replace
<<<<<<< find
      - run: node scripts/dry-run-publish.mjs --all
=======
      - run: node scripts/dry-run-publish.mjs --all
      - name: Record the tree this run built
        run: git rev-parse 'HEAD^{tree}' > tree.txt
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: built-tree
          path: tree.txt
          if-no-files-found: error
>>>>>>> replace
<<<<<<< find
  # Keeps the release pull request up to date,
=======
  # Takes the files the merged pull request's run built and tested, once it is sure that run built what was merged, and
  # tries their publishing. It runs on every push, so that a release is never its first use, and never builds (pull
  # request's build spec TAKE-1 to TAKE-5). It keeps them with this run, where the publishing job finds them.
  take:
    name: Take the pull request's files
    if: github.event_name == 'push'
    runs-on: ubuntu-24.04
    permissions:
      actions: read
      contents: read
      pull-requests: read
    outputs:
      built: ${{ steps.take.outputs.built }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - id: take
        run: node scripts/take-built.mjs
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
      - run: node scripts/dry-run-publish.mjs --all
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: pkg-all
          path: dist/*.tgz
          if-no-files-found: error

  # Keeps the release pull request up to date,
>>>>>>> replace
<<<<<<< find
  # Publishes the very files the target jobs packed and tested. It waits
=======
  # Publishes the very files the pull request's target jobs packed and tested. It waits
>>>>>>> replace
<<<<<<< find
    needs: [release-facts, pack-main, target, pack-readers, rehearse]
=======
    needs: [release-facts, take]
>>>>>>> replace
<<<<<<< find
          YAK_ANALYZER_PUBLISHING_JOB: 'true'
=======
          YAK_ANALYZER_BUILT_BY: ${{ needs.take.outputs.built }}
          YAK_ANALYZER_PUBLISHING_JOB: 'true'
>>>>>>> replace
```

- [ ] **Step 4: Run it, and see it pass**

```bash
node --test scripts/workflow.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "ci: publish the files the pull request's run built"
```

Expected: one commit with the files above.

### Task 4: The guide

**Implements:** DOC-1

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`
- Test: `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: `ENTRY` from `scripts/lib/taken.mjs` (Task 2).
- Produces: the entry the job `take` points to when it fails.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
import { ENTRY } from './lib/untagged.mjs';
=======
import { ENTRY as NOT_TAKEN } from './lib/taken.mjs';
import { ENTRY } from './lib/untagged.mjs';
>>>>>>> replace
<<<<<<< find
test('the guide names the token setting a first release needs,
=======
test("the guide says the files come from the pull request's run, and what to do when they cannot be taken or an approval is forgotten (pull request's build spec DOC-1)", () => {
  const text = guide.replace(/\s+/gu, ' ');
  const fails = text.indexOf('### When a release fails');

  assert.ok(text.includes("takes the files the pull request's run built and tested"));
  assert.ok(text.includes('nothing is built again'));
  assert.ok(text.indexOf(`- **${NOT_TAKEN}.**`) > fails);
  assert.ok(text.indexOf('- **An approval was forgotten.**') > fails);
  assert.ok(!text.includes("A target's job fails after the merge"));

  for (const said of [
    'When it says GitHub did not answer, run the job again',
    "run every job of the pull request's run again, not only the failed ones",
    '30 days after the run first started',
    'edit the GitHub release to say the version was not published to npm',
    "only by that reader's own next version",
    'A reminder shows when a Claude Code session is started or resumed here',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide names the token setting a first release needs,
>>>>>>> replace
```

- [ ] **Step 2: Run it, and see it fail**

```bash
node --test scripts/contributing.test.mjs
```

Expected: FAIL, since the guide still says `main` builds.

- [ ] **Step 3: Write the code**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
2. Merge the release pull request. On `main`, release-please makes the tag and the GitHub
   release, the five target jobs build and test the binaries, and the publishing job then waits
   for the owner's approval.
=======
2. Merge the release pull request. On `main`, release-please makes the tag and the GitHub
   release, and another job takes the files the pull request's run built and tested, once it is
   sure that run built exactly what was merged; nothing is built again. The publishing job then
   waits for the owner's approval, within a few minutes of the merge.
>>>>>>> replace
<<<<<<< find
   last, and adds a line to the release's notes saying which packages it published and whether a
   token was stored.
=======
   last, and adds a line to the release's notes saying which packages it published, whether a
   token was stored, and which run built them, since npm's provenance names the run on `main`.
>>>>>>> replace
<<<<<<< find
A package's setup stands once
=======
A reminder shows when a Claude Code session is started or resumed here while a release waits for the
approval. `.claude/settings.json` runs it, and it asks GitHub with `gh`.

A package's setup stands once
>>>>>>> replace
<<<<<<< find
- **A target's job fails after the merge.** Nothing is published. Run the failed job again. If
  it passes, the publishing job follows. If it fails again, the fault is in the code: edit the
  GitHub release to say the version was not published to npm, and fix it in the next version.
=======
- **The pull request's files cannot be taken.** The job "Take the pull request's files" fails, saying
  why, and nothing is published. When it says GitHub did not answer, run the job again. When no run
  passed, or files have expired or are missing, run every job of the pull request's run again, not
  only the failed ones, which would make no new files for the jobs that passed; then run the failed
  job on `main` again. GitHub allows this for 30 days after the run first started. When that is not
  possible, or the run built something other than what was merged, edit the GitHub release to say
  the version was not published to npm: the next version carries its changes. When the merge
  released nothing there is nothing to edit, and the next push to `main` runs the job afresh.
- **An approval was forgotten.** Approve it late. When a newer version of the same package is out or
  about to be, reject it instead, and edit the GitHub release to say the version was not published
  to npm: the newer one carries its changes. A reader's skipped version is made up for only by that
  reader's own next version, never by the analyzer's. GitHub fails a run that has waited 30 days.
>>>>>>> replace
```

- [ ] **Step 4: Run it, and see it pass**

```bash
node --test scripts/contributing.test.mjs
```

Expected: PASS, every test.

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "docs: say how a release takes the pull request's files"
```

Expected: one commit with the files above.

### Task 5: The live check

**Implements:** SET-1

**Check:** Before the merge: the owner makes "Pack the readers" a required check in GitHub's live rule on `main`, as
`.github/rulesets/main.json` has it, and the session reads the rule back. On this work's pull request every job
still runs, and its run holds an artifact `built-tree` whose tree is that of GitHub's trial merge. The lookup, given
that run's real answers, takes its seven artifacts, and the dry run passes over them. A Claude Code session started
here with no release waiting shows no reminder; one started with `gh` signed out says it could not check. After the
merge: the run on `main` lints, tests and builds nothing, and "Take the pull request's files" passes. At the next
release: the approval comes up within about 3 minutes of the merge; a Claude Code session started before approving
shows the line with the release, how long it has waited and the address, and Claude repeats it; once approved, npm
has the version, and the release's notes link the pull request's run.

**Interfaces:**
- Consumes: everything above.
- Produces: nothing in the repository.

- [ ] **Step 1: Carry out the check** as the live-check rule says, and hand the steps after the merge to the owner.
