import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { test } from 'node:test';

import { READERS } from './lib/readers.mjs';
import { MAIN_DIR, manifest, PACKAGE_DIRS, ROOT } from './lib/run.mjs';

/**
 * Reads a file under the repository's root.
 *
 * @param {string} path - The file, from the root.
 * @returns {string} Its text.
 */
const read = (path) => readFileSync(join(ROOT, path), 'utf8');

/** release-please's settings for the one thing it releases, the repository's root. */
const settings = JSON.parse(read('release-please-config.json')).packages['.'];

test('release-please bumps the crate itself, and each of the six manifests as an extra file (spec PKG-8)', () => {
  const manifests = PACKAGE_DIRS.map((dir) => relative(ROOT, join(dir, 'package.json')).replaceAll('\\', '/'));

  assert.equal(settings['release-type'], 'rust');
  assert.deepEqual(
    settings['extra-files'].filter((file) => typeof file === 'string').sort(),
    [...manifests].sort()
  );
});

test("it bumps the main package's optional dependencies too, and nothing else by a path of its own", () => {
  assert.deepEqual(
    settings['extra-files'].filter((file) => typeof file !== 'string'),
    [{ jsonpath: '$.optionalDependencies.*', path: 'npm/yak-analyzer/package.json', type: 'json' }]
  );
});

test('release-please opens a release pull request of its own for each package, so each is read back by its component (untagged spec SPLIT-1)', () => {
  assert.equal(JSON.parse(read('release-please-config.json'))['separate-pull-requests'], true);
});

test('the tag of a release is `v` and the version, with no name before it (spec PUB-2a)', () => {
  assert.equal(settings['include-component-in-tag'], false);
  assert.equal(settings['include-v-in-tag'], true);
});

test("release-please's own record of each version is the version in the tree, a reader's once it is released", () => {
  const recorded = JSON.parse(read('.release-please-manifest.json'));

  assert.equal(recorded['.'], manifest(MAIN_DIR).version);

  for (const reader of READERS) {
    assert.ok([undefined, manifest(reader.dir).version].includes(recorded[reader.folder]), reader.folder);
  }

  assert.deepEqual(
    Object.keys(recorded).filter((path) => path !== '.' && !READERS.some(({ folder }) => folder === path)),
    []
  );
});

test("the analyzer's release leaves out the readers' folders, which are released on their own (yak-graph spec VERS-2)", () => {
  assert.deepEqual(settings['exclude-paths'], ['readers', 'npm/readers']);
  assert.deepEqual(
    Object.keys(JSON.parse(read('release-please-config.json')).packages).sort(),
    ['.', ...READERS.map(({ folder }) => folder)].sort()
  );
});

test("each reader is a release component of its own folder: its tag is its component's name and the version, and it bumps the project file and the npm package", () => {
  /** How release-please bumps each runtime's project file: a .NET project's `<Version>`, the Python reader's marked line. */
  const bumps = {
    dotnet: (path) => ({ path, type: 'xml', xpath: '//Project/PropertyGroup/Version' }),
    python: (path) => ({ path, type: 'generic' }),
  };

  for (const reader of READERS) {
    const component = JSON.parse(read('release-please-config.json')).packages[reader.folder];

    assert.equal(component['release-type'], 'simple');
    assert.equal(component.component, reader.component);
    assert.equal(component['package-name'], reader.component);
    assert.equal(component['include-component-in-tag'], true);
    assert.equal(component['include-v-in-tag'], true);
    assert.equal(component['bump-minor-pre-major'], true);
    // A component release-please has never released starts at 1.0.0 unless it is told otherwise.
    assert.equal(component['initial-version'], '0.1.0');
    assert.deepEqual(component['extra-files'], [
      bumps[reader.runtime](reader.project.slice(reader.folder.length + 1)),
      { jsonpath: '$.version', path: `/${reader.package}/package.json`, type: 'json' },
    ]);
  }
});

test('pull requests move the Cargo pins, the actions, the Rust version and the commit check (spec PUB-7; commits spec PIN-3)', () => {
  const dependabot = read('.github/dependabot.yml');

  for (const ecosystem of ['cargo', 'github-actions', 'rust-toolchain', 'npm']) {
    assert.ok(dependabot.includes(`package-ecosystem: ${ecosystem}`), ecosystem);
  }

  assert.match(
    dependabot.replaceAll('\r\n', '\n'),
    /- package-ecosystem: npm\n {4}directory: \/\n {4}schedule:\n {6}interval: weekly\n(?: {4}#.*\n)* {4}groups:\n {6}commit-check:\n {8}patterns:\n {10}- "\*"\n/u,
  );
});

test("the notes keep release-please's own sections, and list deps under Dependencies (commits spec NOTE-1)", () => {
  assert.deepEqual(JSON.parse(read('release-please-config.json'))['changelog-sections'], [
    { type: 'feat', section: 'Features' },
    { type: 'fix', section: 'Bug Fixes' },
    { type: 'perf', section: 'Performance Improvements' },
    { type: 'revert', section: 'Reverts' },
    { type: 'chore', section: 'Miscellaneous Chores', hidden: true },
    { type: 'docs', section: 'Documentation', hidden: true },
    { type: 'style', section: 'Styles', hidden: true },
    { type: 'refactor', section: 'Code Refactoring', hidden: true },
    { type: 'test', section: 'Tests', hidden: true },
    { type: 'build', section: 'Build System', hidden: true },
    { type: 'ci', section: 'Continuous Integration', hidden: true },
    { type: 'deps', section: 'Dependencies' },
  ]);
});
