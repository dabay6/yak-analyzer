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
 * Downloads something from GitHub, trying again for up to a minute while that fails (spec TAKE-2).
 *
 * @param {() => void} download - Downloads it. It throws when GitHub does not answer.
 * @param {Outside['wait']} wait - Waits.
 * @throws {Error} What the last try threw, when none worked.
 */
export function persist(download, wait) {
  for (let left = TRIES - 1; ; left -= 1) {
    try {
      download();

      return;
    } catch (error) {
      if (left === 0) {
        throw error;
      }
    }

    wait(GAP);
  }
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
