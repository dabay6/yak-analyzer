import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { BUILD, projectVersion, READERS, SHARED, sources, unreleased } from './lib/readers.mjs';
import { manifest, ROOT } from './lib/run.mjs';

/** The script that stops a commit release-please would release nothing of. */
const CHECK = join(ROOT, 'scripts', 'check-reader-commits.mjs');

test('each reader is an npm package of its own, named after its component, holding its build alone (yak-graph spec VERS-2; yak-graph Python spec REL-1)', () => {
  for (const reader of READERS) {
    const { bin, files, name, publishConfig } = manifest(reader.dir);

    assert.equal(name, `@dabay6/${reader.component}`);
    assert.deepEqual(files, [BUILD]);
    assert.deepEqual(publishConfig, { access: 'public' });
    // The hand-off file starts the reader with `dotnet` or Python, never through a launcher script (OWED-1).
    assert.equal(bin, undefined);
    assert.ok(existsSync(join(ROOT, reader.folder, 'README.md')), reader.folder);
  }
});

test('the .NET readers are the projects under readers/dotnet/ that build a reader program, each in its own folder', () => {
  const programs = readdirSync(join(ROOT, 'readers', 'dotnet'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => {
      return readdirSync(join(ROOT, 'readers', 'dotnet', entry.name))
        .filter((file) => file.endsWith('.csproj'))
        .map((file) => `readers/dotnet/${entry.name}/${file}`);
    })
    .filter((project) => readFileSync(join(ROOT, project), 'utf8').includes('<AssemblyName>yak-reader-'));

  assert.deepEqual(
    READERS.filter(({ runtime }) => runtime === 'dotnet').map(({ project }) => project),
    programs.sort()
  );
});

test('the Python reader is the folder readers/python/, whose main file starts it (yak-graph Python spec PYR-3, REL-1)', () => {
  const python = READERS.filter(({ runtime }) => runtime === 'python');

  assert.deepEqual(
    python.map(({ component, folder, package: from }) => ({ component, folder, from })),
    [{ component: 'yak-reader-python', folder: 'readers/python', from: 'npm/readers/python' }]
  );
  assert.ok(existsSync(join(ROOT, 'readers', 'python', 'main.py')));
});

test("a reader's package has the version its project file sets, which its hello answers with", () => {
  for (const reader of READERS) {
    assert.equal(projectVersion(reader), manifest(reader.dir).version, reader.project);
  }
});

test("the Python reader's version is the one release-please keeps, on the line it marks", () => {
  const python = READERS.find(({ runtime }) => runtime === 'python');

  assert.match(readFileSync(join(ROOT, python.project), 'utf8'), /^VERSION = "[^"]+" {2}# x-release-please-version$/mu);
});

test('a .NET reader is built from its folder, the shared protocol library and settings, and its npm package', () => {
  assert.deepEqual(sources(READERS[0]), [
    'readers/dotnet/CSharp/',
    'readers/dotnet/Protocol/',
    'readers/dotnet/Directory.Build.props',
    'readers/dotnet/Directory.Packages.props',
    'npm/readers/csharp/',
  ]);
  assert.deepEqual(SHARED.filter((path) => !existsSync(join(ROOT, path))), []);
});

test('the Python reader is packed from its folder and its npm package alone', () => {
  assert.deepEqual(sources(READERS.find(({ runtime }) => runtime === 'python')), ['readers/python/', 'npm/readers/python/']);
});

test("a commit that changes what a reader is built from without touching the reader's folder is found, for each reader", () => {
  const found = unreleased([
    { files: ['readers/dotnet/Protocol/Messages.cs'], sha: 'a' },
    { files: ['readers/dotnet/Protocol/Session.cs', 'readers/dotnet/CSharp/README.md'], sha: 'b' },
    { files: ['readers/dotnet/Directory.Packages.props', 'readers/dotnet/CSharp/CSharp.csproj', 'readers/dotnet/Sql/Sql.csproj'], sha: 'c' },
    { files: ['npm/readers/sql/package.json'], sha: 'd' },
    { files: ['readers/dotnet/Tests/SessionTests.cs', 'src/main.rs', 'readers/dotnet/Readers.slnx'], sha: 'e' },
    { files: ['readers/dotnet/CSharp/CSharpReader.cs'], sha: 'f' },
    { files: ['npm/readers/python/package.json'], sha: 'g' },
    { files: ['npm/readers/python/package.json', 'readers/python/README.md'], sha: 'h' },
  ]);

  assert.deepEqual(found, [
    { component: 'yak-reader-csharp', folder: 'readers/dotnet/CSharp', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { component: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { component: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'b' },
    { component: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'npm/readers/sql/', sha: 'd' },
    { component: 'yak-reader-python', folder: 'readers/python', path: 'npm/readers/python/', sha: 'g' },
  ]);
});

test('the check reads no range it is not given', () => {
  const stopped = spawnSync(process.execPath, [CHECK], { encoding: 'utf8' });

  assert.equal(stopped.status, 1);
  assert.equal(stopped.stderr, 'usage: node scripts/check-reader-commits.mjs <base> <head>\n');
});

test('the check passes a range with no such commit', () => {
  // The repository's first commit, against itself, is a range of no commits.
  const first = spawnSync('git', ['rev-list', '--max-parents=0', 'HEAD'], { cwd: ROOT, encoding: 'utf8' })
    .stdout.trim()
    .split('\n')[0];
  const passed = spawnSync(process.execPath, [CHECK, first, first], { cwd: ROOT, encoding: 'utf8' });

  assert.equal(passed.status, 0, passed.stderr);
});
