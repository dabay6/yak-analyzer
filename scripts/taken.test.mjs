import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ENTRY, failure, find, PACKED, persist, TREE } from './lib/taken.mjs';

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

test('a download that fails is tried again until it works (spec TAKE-2)', () => {
  let tries = 0;
  let waited = 0;

  persist(
    () => {
      tries += 1;

      if (tries < 3) {
        throw new Error('HTTP 502');
      }
    },
    (seconds) => {
      waited += seconds;
    }
  );

  assert.equal(tries, 3);
  assert.equal(waited, 20);
});

test('a download that keeps failing is given up after a minute, with what went wrong (spec TAKE-2, TAKE-4)', () => {
  let waited = 0;

  assert.throws(
    () => {
      persist(
        () => {
          throw new Error('HTTP 502');
        },
        (seconds) => {
          waited += seconds;
        }
      );
    },
    { message: 'HTTP 502' }
  );
  assert.equal(waited, 60);
});

test('the message says nothing is published, and points to the guide (spec TAKE-4)', () => {
  assert.equal(
    failure('It broke.'),
    `It broke.\nNothing is published. See "${ENTRY}" under "When a release fails" in CONTRIBUTING.md.`
  );
});
