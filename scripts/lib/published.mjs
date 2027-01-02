/**
 * How the check of a published release, `scripts/check-published.mjs`, waits for npmjs.com to serve a new version
 * (spec WAIT-2 to WAIT-11) or a new package (spec LAG-1, LAG-2). Right after a publish, npmjs.com can go on serving a
 * package's listing without the new version for some minutes, and npm answers an install of it with ETARGET; a
 * package published for the first time is not listed at all for those minutes, and npm answers E404, to an install
 * and to the read of its provenance alike (spec LAG-3). The publishing job, `scripts/dry-run-publish.mjs`, waits the
 * same way for the platform packages before the main package (spec PUB-16). Nothing here starts a process or waits by
 * itself: the script hands it the try, the clock and the sleep, so the tests can hand it others.
 */
import { PUBLISHER, REGISTRY } from './run.mjs';

/** How long the check keeps trying, in seconds, from the start of its first try (spec WAIT-6). */
export const LIMIT = 15 * 60;

/** How long it waits after a try ends before the next one starts, in seconds (spec WAIT-6). */
export const GAP = 30;

/**
 * How long the publishing job waits for npmjs.com to show all five platform packages, in seconds, from its first look
 * (spec PUB-16). npmjs.com took 12 minutes to show 0.23.0's.
 */
export const PLATFORMS_LIMIT = 20 * 60;

/**
 * The install's arguments, before the package asked for. `--prefer-online` makes npm ask npmjs.com for the listing on
 * every try, not answer from its own cached copy (spec WAIT-2). `scripts/fixtures/npm-etarget.json` was recorded with
 * them, and is recorded again when they change (spec WAIT-13).
 */
export const INSTALL_ARGS = [
  'install',
  '--ignore-scripts',
  '--no-audit',
  '--no-fund',
  '--no-update-notifier',
  '--prefer-online',
  REGISTRY,
];

/**
 * The codes npm gives while npmjs.com has not caught up with a publish: a version not listed yet, and a package not
 * listed yet (spec WAIT-3, LAG-1).
 */
const LAGGING = ['ETARGET', 'E404'];

/** The code npm's `view` gives for a package or version npmjs.com does not serve (spec LAG-3). */
const NOT_THERE = 'E404';

/** How the kind of a provenance statement begins: SLSA's (spec PUB-15). */
const PROVENANCE = 'https://slsa.dev/provenance/';

/**
 * Reads npm's error code from what it wrote to standard error: its line `npm error code <code>`, whichever line end it
 * was written with (spec WAIT-13).
 *
 * @param {string} stderr - What npm wrote to standard error.
 * @returns {string | undefined} The code, or nothing when npm wrote none.
 */
export function errorCode(stderr) {
  return /^npm error code (\S+)\r?$/mu.exec(stderr)?.[1];
}

/**
 * Says what one try's install means (spec WAIT-3 to WAIT-5, LAG-1).
 *
 * @param {{ hasPlatform: boolean, status: number | null, stderr: string }} tried - How npm ended, what it wrote to
 *   standard error, and whether the platform package is in the try's folder.
 * @param {string} platform - The platform package's name.
 * @returns {{ kind: 'installed' } | { kind: 'retry', why: string } | { kind: 'fail', code: string | undefined }} What
 *   the check does next.
 */
export function judge({ hasPlatform, status, stderr }, platform) {
  if (status === 0) {
    return hasPlatform ? { kind: 'installed' } : { kind: 'retry', why: `the install left out ${platform}` };
  }

  const code = errorCode(stderr);

  return LAGGING.includes(code) ? { kind: 'retry', why: `npm answered ${code}` } : { code, kind: 'fail' };
}

/**
 * Makes one try after another, `GAP` seconds apart, until a try's verdict is not to try again, or until the next try
 * would start after the limit, counted from this call's first try (spec WAIT-6, WAIT-9, LAG-3). It prints a line
 * before each wait.
 *
 * @template {{ kind: string }} T
 * @param {object} how - What it is handed.
 * @param {() => T | { kind: 'retry', why: string }} how.attempt - Makes one try, and says what it means.
 * @param {number} [how.limit] - How long it keeps trying, in seconds.
 * @param {() => number} how.now - The time, in seconds.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @returns {T | { kind: 'timeout', minutes: string, why: string }} The first verdict that is not to try again, or how
 *   long it tried and why its last try failed.
 */
function keepTrying({ attempt, limit = LIMIT, now, say, sleep }) {
  const start = now();

  for (let tries = 1; ; tries += 1) {
    const verdict = attempt();

    if (verdict.kind !== 'retry') {
      return verdict;
    }

    const elapsed = now() - start;
    const minutes = (elapsed / 60).toFixed(1);

    if (elapsed + GAP >= limit) {
      return { kind: 'timeout', minutes, why: verdict.why };
    }

    say(`try ${tries} failed after ${minutes} minutes: ${verdict.why}; trying again in ${GAP} seconds`);
    sleep(GAP);
  }
}

/**
 * Tries the install until it brings the platform package, until npm answers with a failure that is not the lag, or
 * until the next try would start after the limit (spec WAIT-6, WAIT-9 to WAIT-11). It prints a line before each wait.
 *
 * @param {object} how - What it is handed.
 * @param {() => { hasPlatform: boolean, status: number | null, stderr: string }} how.attempt - Makes one try.
 * @param {() => number} how.now - The time, in seconds.
 * @param {string} how.platform - The platform package's name.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @param {string} how.wanted - The package and version, as `<name>@<version>`.
 * @returns {{ installed: true } | { installed: false, message: string }} Whether a try installed it, and why not.
 */
export function waitForInstall({ attempt, now, platform, say, sleep, wanted }) {
  const ended = keepTrying({
    attempt: () => {
      return judge(attempt(), platform);
    },
    now,
    say,
    sleep,
  });

  if (ended.kind === 'installed') {
    return { installed: true };
  }

  if (ended.kind === 'fail') {
    return {
      installed: false,
      message:
        ended.code === undefined
          ? `npm could not install ${wanted} from npmjs.com and gave no error code, so it is not tried again`
          : `npm could not install ${wanted} from npmjs.com: it answered ${ended.code}, which is not the wait for a new version, so it is not tried again`,
    };
  }

  return {
    installed: false,
    message: `npmjs.com still did not serve ${wanted} after ${ended.minutes} minutes of trying; on the last try ${ended.why}. Re-run the failed Published jobs later to check again`,
  };
}

/**
 * The read of a package's provenance at a version, as `npx` arguments: the pinned publishing npm's `view` of the
 * version's attestations, as JSON (spec PUB-15). `scripts/fixtures/npm-view-e404.json` was recorded with them, and is
 * recorded again when they change (spec LAG-4).
 *
 * @param {string} wanted - The package and version, as `<name>@<version>`.
 * @returns {string[]} The arguments.
 */
export function provenanceArgs(wanted) {
  return ['--yes', PUBLISHER, 'view', wanted, 'dist.attestations', '--json', REGISTRY];
}

/**
 * Says what one read of a package's provenance means (spec PUB-15, LAG-3): the version carries provenance; npm
 * answered E404, which npmjs.com gives while it has not caught up with a new package; or anything else, which fails
 * at once with npm's output, a version published without provenance included.
 *
 * @param {{ status: number | null, stderr: string | null, stdout: string | null }} asked - How npm ended, and what it
 *   wrote.
 * @param {string} wanted - The package and version, as `<name>@<version>`.
 * @returns {{ kind: 'carries' } | { kind: 'retry', why: string } | { kind: 'fail', message: string }} What the check
 *   does next.
 */
export function judgeProvenance({ status, stderr, stdout }, wanted) {
  let answer;

  try {
    answer = JSON.parse(stdout ?? '');
  } catch {
    answer = undefined;
  }

  // npm prints nothing for a version that carries no provenance.
  const kind = status === 0 ? answer?.provenance?.predicateType : undefined;

  if (typeof kind === 'string' && kind.startsWith(PROVENANCE)) {
    return { kind: 'carries' };
  }

  if (status !== 0 && answer?.error?.code === NOT_THERE) {
    return { kind: 'retry', why: `npm answered ${NOT_THERE} to the read of ${wanted}'s provenance` };
  }

  return {
    kind: 'fail',
    message: `${wanted} carries no provenance on npmjs.com: ${`${stdout ?? ''}${stderr ?? ''}`.trim()}`,
  };
}

/**
 * Reads a package's provenance until the version carries it, until npm answers with a failure that is not the lag, or
 * until the next read would start 15 minutes after this call's first (spec LAG-3). It prints a line before each wait.
 *
 * @param {object} how - What it is handed.
 * @param {() => { status: number | null, stderr: string | null, stdout: string | null }} how.ask - Makes one read.
 * @param {() => number} how.now - The time, in seconds.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @param {string} how.wanted - The package and version, as `<name>@<version>`.
 * @returns {{ carries: true } | { carries: false, message: string }} Whether a read found provenance, and why not.
 */
export function waitForProvenance({ ask, now, say, sleep, wanted }) {
  const ended = keepTrying({
    attempt: () => {
      return judgeProvenance(ask(), wanted);
    },
    now,
    say,
    sleep,
  });

  if (ended.kind === 'carries') {
    return { carries: true };
  }

  if (ended.kind === 'fail') {
    return { carries: false, message: ended.message };
  }

  return {
    carries: false,
    message: `npmjs.com still did not serve ${wanted} after ${ended.minutes} minutes of asking for its provenance; on the last try ${ended.why}. Re-run the failed Published jobs later to check again`,
  };
}

/**
 * Asks npmjs.com for the platform packages until it shows every one, or until the next look would start after
 * `PLATFORMS_LIMIT`, which they share (spec PUB-16). One it has shown is not asked for again. It prints a line before
 * each wait.
 *
 * @param {object} how - What it is handed.
 * @param {(name: string) => boolean} how.isShown - Asks whether npmjs.com shows a package at the version published.
 * @param {() => number} how.now - The time, in seconds.
 * @param {(line: string) => void} how.say - Prints a line to the log.
 * @param {(seconds: number) => void} how.sleep - Waits.
 * @param {string} how.version - The version being published.
 * @param {readonly string[]} how.wanted - The packages' names.
 * @returns {{ shown: true } | { shown: false, message: string }} Whether npmjs.com shows them all, and which it does not.
 */
export function waitForPlatforms({ isShown, now, say, sleep, version, wanted }) {
  let missing = wanted;

  const ended = keepTrying({
    attempt: () => {
      missing = missing.filter((name) => {
        return !isShown(name);
      });

      return missing.length === 0
        ? { kind: 'shown' }
        : { kind: 'retry', why: `npmjs.com does not show version ${version} of ${missing.join(', ')}` };
    },
    limit: PLATFORMS_LIMIT,
    now,
    say,
    sleep,
  });

  if (ended.kind === 'shown') {
    return { shown: true };
  }

  return {
    message: `after ${ended.minutes} minutes of asking, ${ended.why}, so the main package is not published; run the job again later`,
    shown: false,
  };
}
