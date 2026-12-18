/**
 * Installs each release made on this commit by its name and version from npmjs.com into a new folder, as a
 * user's npm will, and reads back what it answers: the analyzer's launcher its version (spec PUB-9), and a
 * reader, started with `dotnet` or Python as the hand-off file starts it, its `hello` (yak-graph spec VERS-2;
 * yak-graph Python spec REL-2). While
 * npmjs.com has not caught up with the publish, each install is tried again for up to 15 minutes, as
 * `lib/published.mjs` decides (spec WAIT-1 to WAIT-12): while npm answers ETARGET for a new version, or E404 for a
 * new package (spec LAG-1). It then reads from npmjs.com that each package it installed
 * carries provenance at that version (spec PUB-15), reading again for up to 15 minutes of its own while npm answers
 * E404 (spec LAG-3). It needs no secret, the .NET runtime for a .NET reader, and
 * Python 3.11 or later, as `python`, for the Python reader.
 */
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { INSTALL_ARGS, provenanceArgs, waitForInstall, waitForProvenance } from './lib/published.mjs';
import { BUILD, READERS } from './lib/readers.mjs';
import {
  fail,
  MAIN_DIR,
  manifest,
  npm,
  PLATFORM_DIR,
  RELEASES,
  sleep,
  taggedCommit,
  thisCommit,
} from './lib/run.mjs';

/** The messages a reader is sent: the analyzer's `hello`, then the end of the session (yak-graph spec PROTO-3). */
const SESSION = '{"type":"hello","protocols":[1]}\n{"type":"shutdown"}\n';

/**
 * The command that starts an installed reader, as the hand-off file starts it: a .NET reader's assembly with `dotnet`,
 * and the Python reader's main file with Python's flags (yak-graph Python spec PYR-3).
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @param {string} installed - Its installed package's folder.
 * @returns {[string, string[]]} The program and its arguments.
 */
const command = ({ component, runtime }, installed) => {
  return runtime === 'python'
    ? ['python', ['-I', '-S', '-B', '-X', 'utf8', join(installed, BUILD, 'main.py')]]
    : ['dotnet', [join(installed, BUILD, `${component}.dll`)]];
};

/**
 * Installs a package by its name and version into a new folder, trying again while npmjs.com catches up with the
 * publish (spec WAIT-1 to WAIT-12), and hands the folder of the try that brought what it needs to a check, which says
 * what is wrong, if anything. Each try's folder is removed, that one after the check.
 *
 * @param {string} name - The package.
 * @param {string} version - Its version.
 * @param {string} needed - The package an install must bring: the platform package for the analyzer, the package
 *   itself for a reader.
 * @param {(folder: string) => string | undefined} check - What to check in the folder it is installed in.
 * @returns {string | undefined} What went wrong, if anything did.
 */
const installed = (name, version, needed, check) => {
  /** The folder of the try whose install brought what is needed, once one has. */
  let folder;

  const waited = waitForInstall({
    attempt: () => {
      const into = mkdtempSync(join(tmpdir(), 'yak-analyzer-published-'));

      // The folder needs a manifest of its own, or npm installs into the nearest folder above that has one.
      writeFileSync(join(into, 'package.json'), '{"private":true}\n');

      const done = npm('npm', [...INSTALL_ARGS, `${name}@${version}`], { cwd: into });
      const stderr = done.stderr ?? '';

      process.stdout.write(done.stdout ?? '');
      process.stderr.write(stderr);

      const hasPlatform = done.status === 0 && existsSync(join(into, 'node_modules', needed));

      if (hasPlatform) {
        folder = into;
      } else {
        rmSync(into, { force: true, recursive: true });
      }

      return { hasPlatform, status: done.status, stderr };
    },
    now: () => {
      return Date.now() / 1000;
    },
    platform: needed,
    say: (line) => {
      console.log(line);
    },
    sleep,
    wanted: `${name}@${version}`,
  });

  if (folder === undefined) {
    return waited.message;
  }

  try {
    return check(folder);
  } finally {
    rmSync(folder, { force: true, recursive: true });
  }
};

/**
 * Stops unless a package carries provenance on npmjs.com at the version, reading again while npmjs.com has not caught
 * up with a new package, as `lib/published.mjs` decides (spec PUB-15, LAG-3).
 *
 * @param {string} name - The package.
 * @param {string} version - Its version.
 */
const carriesProvenance = (name, version) => {
  const wanted = `${name}@${version}`;
  const read = waitForProvenance({
    ask: () => {
      return npm('npx', provenanceArgs(wanted));
    },
    now: () => {
      return Date.now() / 1000;
    },
    say: (line) => {
      console.log(line);
    },
    sleep,
    wanted,
  });

  if (!read.carries) {
    fail(read.message);
  }

  console.log(`${wanted} carries provenance`);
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

  const problem = installed(name, version, platform, (folder) => {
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

for (const reader of READERS) {
  const { name, version } = manifest(reader.dir);

  if (!here.some(({ dirs }) => dirs.includes(reader.dir))) {
    continue;
  }

  const problem = installed(name, version, name, (folder) => {
    const [program, args] = command(reader, join(folder, 'node_modules', name));
    const started = spawnSync(program, args, {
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

  console.log(`${name}@${version}, installed from npmjs.com and started with ${reader.runtime}, answers its hello`);
  carriesProvenance(name, version);
}
