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
