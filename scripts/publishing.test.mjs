import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { test } from 'node:test';

import { READERS } from './lib/readers.mjs';
import {
  MAIN_DIR,
  manifest,
  npm,
  PACKAGE_DIRS,
  PUBLISHER,
  publishFailed,
  REGISTRY,
  releaseLines,
  RELEASES,
  ROOT,
  TARGETS,
} from './lib/run.mjs';

/** The script that publishes, and tries the publishing. */
const SCRIPT = join(ROOT, 'scripts', 'dry-run-publish.mjs');

/**
 * Runs the script with the environment given, and no marker of the publishing job unless it is given one.
 *
 * @param {readonly string[]} args - The script's arguments.
 * @param {Record<string, string>} [env] - What to add to the environment.
 * @returns {import('node:child_process').SpawnSyncReturns<string>} How it ended.
 */
const script = (args, env = {}) => {
  const { YAK_ANALYZER_PUBLISHING_JOB: _marker, ...rest } = process.env;

  return spawnSync(process.execPath, [SCRIPT, ...args], { encoding: 'utf8', env: { ...rest, ...env } });
};

test('a failed publish points at npm\'s reason, the token a new package needs, and a refusal as already published (spec LAG-5)', () => {
  const message = publishFailed('@dabay6/yak-reader-python@0.1.0');

  for (const said of [
    'npm could not publish @dabay6/yak-reader-python@0.1.0;',
    'npm\'s reason is in the lines above',
    'the usual cause is a token not allowed to publish it',
    'under "The readers\' releases" in CONTRIBUTING.md',
    'already published',
    'run the job again some minutes later',
    'fix the release in the next version',
    'put it right and run the job again',
  ]) {
    assert.ok(message.includes(said), said);
  }

  assert.ok(readFileSync(join(ROOT, 'CONTRIBUTING.md'), 'utf8').includes('\n### The readers\' releases'));
});

test('the publishing way is refused outside the publishing job, before anything is read or sent (spec CI-5)', () => {
  const refused = script(['--all', '--publish']);

  assert.equal(refused.status, 1);
  assert.equal(refused.stdout, '');
  assert.equal(refused.stderr, 'only the publishing job of the workflow publishes; run this script without --publish for a dry run\n');
});

test('a marker that is not exactly the publishing job\'s is refused too', () => {
  assert.equal(script(['--publish'], { YAK_ANALYZER_PUBLISHING_JOB: '1' }).status, 1);
});

test('an argument the script does not know stops it', () => {
  const stopped = script(['--force']);

  assert.equal(stopped.status, 1);
  assert.match(stopped.stderr, /^unknown argument --force; /u);
});

test('the packages are published platform packages first and the main package last (spec PUB-4)', () => {
  assert.equal(PACKAGE_DIRS.length, 6);
  assert.equal(PACKAGE_DIRS.at(-1), MAIN_DIR);
  assert.deepEqual(PACKAGE_DIRS.slice(0, 5).map((dir) => basename(dir)), TARGETS);
});

test("the analyzer's release is published first, then each reader's on its own, each tagged with its name and version (yak-graph spec VERS-2)", () => {
  assert.deepEqual(
    RELEASES.map(({ dirs, tag }) => ({ dirs, tag })),
    [
      { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
      ...READERS.map(({ component, dir }) => ({ dirs: [dir], tag: `${component}-v${manifest(dir).version}` })),
    ]
  );
});

test("each release's line names only the packages of that release the run published, and links the run that built them (spec PUB-13; pull request's build spec TAKE-7)", () => {
  const published = new Map([
    ['v1.2.0', ['@dabay6/yak-analyzer-linux-x64', '@dabay6/yak-analyzer']],
    ['yak-reader-csharp-v0.3.0', ['@dabay6/yak-reader-csharp']],
  ]);

  const built = 'https://github.com/dabay6/yak-analyzer/actions/runs/1';

  assert.deepEqual(releaseLines(published, false, built), {
    'v1.2.0':
      'Published to npm by one run of the job: @dabay6/yak-analyzer-linux-x64, @dabay6/yak-analyzer. No token was stored for this run, so they were published by trusted publishing. They were built and tested by https://github.com/dabay6/yak-analyzer/actions/runs/1.',
    'yak-reader-csharp-v0.3.0':
      'Published to npm by one run of the job: @dabay6/yak-reader-csharp. No token was stored for this run, so they were published by trusted publishing. They were built and tested by https://github.com/dabay6/yak-analyzer/actions/runs/1.',
  });
  assert.equal(
    releaseLines(published, true, built)['yak-reader-csharp-v0.3.0'],
    'Published to npm by one run of the job: @dabay6/yak-reader-csharp. A token was stored for this run, so it does not show which way npm took. They were built and tested by https://github.com/dabay6/yak-analyzer/actions/runs/1.'
  );
  assert.deepEqual(releaseLines(new Map(), false, built), {});
});

test('no package ships a brand file: no image, nothing from docs/brand and no brand notice (brand spec LIC-3)', () => {
  for (const dir of PACKAGE_DIRS) {
    const packed = npm('npm', ['pack', '--dry-run', '--json', '--ignore-scripts'], { cwd: dir });

    assert.equal(packed.status, 0, `${basename(dir)}: ${packed.stderr}`);

    const paths = JSON.parse(packed.stdout)[0].files.map(({ path }) => path);

    assert.ok(paths.includes('package.json'), basename(dir));

    for (const path of paths) {
      assert.doesNotMatch(path, /(?:^|\/)(?:docs|brand)\/|\.(?:svg|png|ico)$|NOTICE/iu, `${basename(dir)} ships ${path}`);
    }
  }
});

test('the targets are the folders under npm/platforms', () => {
  assert.deepEqual([...TARGETS].sort(), readdirSync(join(ROOT, 'npm', 'platforms')).sort());
});

test('the npm that publishes is one exact version of 11.5.1 or later that runs on Node 22.18 (spec CI-5)', () => {
  const [, major, minor, patch] = /^npm@(\d+)\.(\d+)\.(\d+)$/u.exec(PUBLISHER).map(Number);

  assert.equal(major, 11);
  assert.ok(minor > 5 || (minor === 5 && patch >= 1));
});

test('every command names npmjs.com as the registry of the scope', () => {
  assert.equal(REGISTRY, '--@dabay6:registry=https://registry.npmjs.org/');
});
