/**
 * Installs each release made on this commit by its name and version from npmjs.com into a new folder, as a
 * user's npm will, and reads back what it answers: the analyzer's launcher its version (spec PUB-9), and a
 * reader's build, started with `dotnet` as the hand-off file starts it, its `hello` (yak-graph spec VERS-2). It
 * then reads from npmjs.com that each package it installed carries provenance at that version (spec PUB-15). It
 * needs no secret, and the .NET runtime for a reader.
 */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { BUILD, READERS } from './lib/readers.mjs';
import {
  fail,
  MAIN_DIR,
  manifest,
  npm,
  PLATFORM_DIR,
  PUBLISHER,
  REGISTRY,
  RELEASES,
  sleep,
  taggedCommit,
  thisCommit,
} from './lib/run.mjs';

/** How many times, half a minute apart, the install is tried while npmjs.com catches up with a publish. */
const TRIES = 10;

/** The messages a reader is sent: the analyzer's `hello`, then the end of the session (yak-graph spec PROTO-3). */
const SESSION = '{"type":"hello","protocols":[1]}\n{"type":"shutdown"}\n';

/**
 * Installs a package by its name and version into a new folder, and hands the folder to a check, which says
 * what is wrong, if anything. The folder is removed afterwards.
 *
 * @param {string} name - The package.
 * @param {string} version - Its version.
 * @param {(folder: string) => string | undefined} check - What to check in the folder it is installed in.
 * @returns {string | undefined} What went wrong, if anything did.
 */
const installed = (name, version, check) => {
  const folder = mkdtempSync(join(tmpdir(), 'yak-analyzer-published-'));

  try {
    // The folder needs a manifest of its own, or npm installs into the nearest folder above that has one.
    writeFileSync(join(folder, 'package.json'), '{"private":true}\n');

    let done = false;

    for (let i = 0; i < TRIES && !done; i += 1) {
      if (i > 0) {
        sleep(30);
      }

      done =
        npm('npm', ['install', '--ignore-scripts', '--no-audit', '--no-fund', '--no-update-notifier', REGISTRY, `${name}@${version}`], {
          cwd: folder,
          stdio: 'inherit',
        }).status === 0;
    }

    return done ? check(folder) : `npm could not install ${name}@${version} from npmjs.com`;
  } finally {
    rmSync(folder, { force: true, recursive: true });
  }
};

/**
 * Stops unless a package carries provenance on npmjs.com at the version.
 *
 * @param {string} name - The package.
 * @param {string} version - Its version.
 */
const carriesProvenance = (name, version) => {
  const asked = npm('npx', ['--yes', PUBLISHER, 'view', `${name}@${version}`, 'dist.attestations', '--json', REGISTRY]);
  let kind;

  try {
    kind = JSON.parse(asked.stdout).provenance?.predicateType;
  } catch {
    kind = undefined;
  }

  // npm prints nothing for a version that carries no provenance.
  if (asked.status !== 0 || typeof kind !== 'string' || !kind.startsWith('https://slsa.dev/provenance/')) {
    fail(`${name}@${version} carries no provenance on npmjs.com: ${`${asked.stdout}${asked.stderr}`.trim()}`);
  }

  console.log(`${name}@${version} carries provenance`);
};

/** The commit this run built. */
const commit = thisCommit();

/** The releases whose tag is on this commit. */
const here = RELEASES.filter(({ tag }) => {
  return taggedCommit(tag) === commit;
});

if (here.length === 0) {
  fail('no release is tagged on this commit, so there is nothing published to check');
}

if (here.some(({ dirs }) => dirs.includes(MAIN_DIR))) {
  /** The main package's name, version and `bin` map. */
  const { bin, name, version } = manifest(MAIN_DIR);

  /** This machine's platform package. */
  const platform = manifest(PLATFORM_DIR).name;

  /** The line the binary prints for its version (spec BIN-1). */
  const expected = `yak-analyzer ${version}\n`;

  const problem = installed(name, version, (folder) => {
    if (!existsSync(join(folder, 'node_modules', platform))) {
      return `npm installed ${name}@${version} without ${platform}`;
    }

    // yak starts a tool by running its `bin` file with Node, through no wrapper script.
    const answered = spawnSync(process.execPath, [join(folder, 'node_modules', name, bin['yak-analyzer']), '--version'], {
      encoding: 'utf8',
    });

    return answered.status !== 0 || answered.stdout !== expected
      ? `the installed launcher answered ${JSON.stringify(answered.stdout)} and exited ${answered.status} (${answered.stderr.trim()}); expected ${JSON.stringify(expected)}`
      : undefined;
  });

  if (problem !== undefined) {
    fail(problem);
  }

  console.log(`${name}@${version}, installed from npmjs.com, answers ${expected.trim()}`);
  carriesProvenance(name, version);
  carriesProvenance(platform, version);
}

for (const { assembly, dir } of READERS) {
  const { name, version } = manifest(dir);

  if (!here.some(({ dirs }) => dirs.includes(dir))) {
    continue;
  }

  const problem = installed(name, version, (folder) => {
    const started = spawnSync('dotnet', [join(folder, 'node_modules', name, BUILD, `${assembly}.dll`)], {
      encoding: 'utf8',
      input: SESSION,
    });
    let hello;

    try {
      hello = JSON.parse(started.stdout.split('\n')[0]);
    } catch {
      hello = undefined;
    }

    return started.status !== 0 || hello?.type !== 'hello' || hello.version !== version
      ? `the installed reader answered ${JSON.stringify(started.stdout)} and exited ${started.status} (${`${started.error?.message ?? ''}${started.stderr ?? ''}`.trim()}); expected its hello with the version ${version}`
      : undefined;
  });

  if (problem !== undefined) {
    fail(problem);
  }

  console.log(`${name}@${version}, installed from npmjs.com and started with dotnet, answers its hello`);
  carriesProvenance(name, version);
}
