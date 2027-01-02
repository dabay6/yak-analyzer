/**
 * Publishes the packed files in `dist/`, or tries the publishing without publishing (spec PUB-4, PUB-10, PUB-13,
 * PUB-15 to PUB-17, CI-5). One script does both, so the npm, the registry, the order and the answer for a version
 * that is already published are written once. It publishes the analyzer's six packages and each reader's
 * package, each release only on the commit its tag is on (yak-graph spec VERS-2).
 *
 * `node scripts/dry-run-publish.mjs` is the dry run, over whichever packed files `dist/` holds.
 * `--all` asks for every package's packed file to be there, as the publishing job has them.
 * `--publish` publishes. It runs only inside the publishing job of the workflow.
 */
import { existsSync } from 'node:fs';

import { waitForPlatforms } from './lib/published.mjs';
import {
  DIST,
  fail,
  isPublished,
  MAIN_DIR,
  manifest,
  npm,
  output,
  packedFile,
  publishFailed,
  PUBLISHER,
  REGISTRY,
  releaseLines,
  RELEASES,
  sleep,
  taggedCommit,
  thisCommit,
} from './lib/run.mjs';

/** The marker the publishing job sets for this script, and nothing else does. */
const PUBLISHING_JOB = 'YAK_ANALYZER_PUBLISHING_JOB';

/** What npm's dry run says when the version is already published. */
const ALREADY_PUBLISHED = 'cannot publish over the previously published versions';

/** The arguments this script knows. */
const KNOWN = ['--all', '--publish'];

/** The arguments it was given. */
const given = process.argv.slice(2);

/** Whether to publish for real. */
const publishing = given.includes('--publish');

for (const arg of given) {
  if (!KNOWN.includes(arg)) {
    fail(`unknown argument ${arg}; usage: node scripts/dry-run-publish.mjs [--all] [--publish]`);
  }
}

if (publishing && process.env[PUBLISHING_JOB] !== 'true') {
  fail('only the publishing job of the workflow publishes; run this script without --publish for a dry run');
}

/**
 * Every package in publishing order: the analyzer's platform packages, its main package, then each reader's
 * (spec PUB-4).
 */
const packages = RELEASES.flatMap((release) => {
  return release.dirs.map((dir) => {
    const { name, version } = manifest(dir);

    return { file: packedFile(dir), isMain: dir === MAIN_DIR, name, release, version };
  });
});

/** The packages whose packed file is in `dist/`. */
const packed = packages.filter(({ file }) => {
  return existsSync(file);
});

if (packed.length === 0) {
  fail(`${DIST} holds no packed file; run scripts/pack.mjs or scripts/pack-readers.mjs first`);
}

if ((publishing || given.includes('--all')) && packed.length !== packages.length) {
  const missing = packages.filter(({ file }) => {
    return !existsSync(file);
  });

  fail(`${DIST} must hold all ${packages.length} packed files; missing: ${missing.map(({ name }) => name).join(', ')}`);
}

/** The commit this run is for. Asked only when publishing. */
const commit = publishing ? thisCommit() : undefined;

/** The releases whose tag is on this commit: only theirs are published. Asked only when publishing. */
const here = publishing
  ? RELEASES.filter(({ tag }) => {
      return taggedCommit(tag) === commit;
    })
  : [];

/**
 * Stops unless every platform package of the analyzer's release is on npmjs.com at the version, for anyone to
 * install, so that the main package is never published without one (spec PUB-16). npmjs.com can take minutes to show
 * a package just published, so it waits, as `lib/published.mjs` decides.
 *
 * @param {(typeof RELEASES)[number]} release - The analyzer's release.
 * @param {string} version - The version being published.
 */
const platformsArePublished = (release, version) => {
  const waited = waitForPlatforms({
    isShown: (name) => {
      return isPublished(name, version);
    },
    now: () => {
      return Date.now() / 1000;
    },
    say: (line) => {
      console.log(line);
    },
    sleep,
    version,
    wanted: packages
      .filter(({ isMain, release: its }) => {
        return !isMain && its === release;
      })
      .map(({ name }) => {
        return name;
      }),
  });

  if (!waited.shown) {
    fail(waited.message);
  }
};

/** The packages this run published, by the tag of their release. */
const published = new Map();

for (const { file, isMain, name, release, version } of packed) {
  if (!publishing) {
    const tried = npm('npx', ['--yes', PUBLISHER, 'publish', '--dry-run', '--access', 'public', REGISTRY, file]);
    const said = `${tried.stdout ?? ''}${tried.stderr ?? ''}`;

    if (tried.status === 0) {
      console.log(`the dry run passed for ${name}@${version}`);
    } else if (said.includes(ALREADY_PUBLISHED)) {
      console.log(`the dry run passed for ${name}@${version}; that version is already published`);
    } else {
      console.error(said);
      fail(`npm's dry run refused ${name}@${version}`);
    }

    continue;
  }

  if (!here.includes(release)) {
    console.log(`${name}@${version} is not released on this commit, since ${release.tag} is not on it; skipped`);

    continue;
  }

  if (isPublished(name, version)) {
    console.log(`${name}@${version} is already published; skipped`);

    continue;
  }

  if (isMain) {
    platformsArePublished(release, version);
  }

  // Provenance is asked for outright: npm writes it by itself only for a trusted publish (spec PUB-15).
  const sent = npm('npx', ['--yes', PUBLISHER, 'publish', file, '--provenance', '--access', 'public', REGISTRY], {
    stdio: 'inherit',
  });

  if (sent.status !== 0) {
    fail(publishFailed(`${name}@${version}`));
  }

  published.set(release.tag, [...(published.get(release.tag) ?? []), name]);
}

if (publishing) {
  const stored = (process.env.NODE_AUTH_TOKEN ?? '') !== '';
  const built = process.env.YAK_ANALYZER_BUILT_BY;

  output('tags', [...published.keys()].join(' '));
  output('published', [...published.values()].flat().join(' '));
  output('lines', JSON.stringify(releaseLines(published, stored, built)));
}
