import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { BUILD, projectVersion, READERS, SHARED, sources, unreleased } from './lib/readers.mjs';
import { manifest, ROOT } from './lib/run.mjs';

/** The script that stops a commit release-please would release nothing of. */
const CHECK = join(ROOT, 'scripts', 'check-reader-commits.mjs');

test('each reader is an npm package of its own, named after its assembly, holding its build alone (yak-graph spec VERS-2)', () => {
  for (const reader of READERS) {
    const { bin, files, name, publishConfig } = manifest(reader.dir);

    assert.equal(name, `@dabay6/${reader.assembly}`);
    assert.deepEqual(files, [BUILD]);
    assert.deepEqual(publishConfig, { access: 'public' });
    // The hand-off file starts the reader with `dotnet`, never through a launcher script (OWED-1).
    assert.equal(bin, undefined);
    assert.ok(existsSync(join(ROOT, reader.folder, 'README.md')), reader.folder);
  }
});

test('the readers are the projects under readers/ that build a reader program, each in its own folder', () => {
  const programs = readdirSync(join(ROOT, 'readers'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => {
      return readdirSync(join(ROOT, 'readers', entry.name))
        .filter((file) => file.endsWith('.csproj'))
        .map((file) => `readers/${entry.name}/${file}`);
    })
    .filter((project) => readFileSync(join(ROOT, project), 'utf8').includes('<AssemblyName>yak-reader-'));

  assert.deepEqual(
    READERS.map(({ project }) => project),
    programs.sort()
  );
});

test("a reader's package has the version its project file sets, which its hello answers with", () => {
  for (const reader of READERS) {
    assert.equal(projectVersion(reader), manifest(reader.dir).version, reader.project);
  }
});

test('a reader is built from its folder, the shared protocol library and settings, and its npm package', () => {
  assert.deepEqual(sources(READERS[0]), [
    'readers/CSharp/',
    'readers/Protocol/',
    'readers/Directory.Build.props',
    'readers/Directory.Packages.props',
    'npm/readers/csharp/',
  ]);
  assert.deepEqual(SHARED.filter((path) => !existsSync(join(ROOT, path))), []);
});

test("a commit that changes what a reader is built from without touching the reader's folder is found, for each reader", () => {
  const found = unreleased([
    { files: ['readers/Protocol/Messages.cs'], sha: 'a' },
    { files: ['readers/Protocol/Session.cs', 'readers/CSharp/README.md'], sha: 'b' },
    { files: ['readers/Directory.Packages.props', 'readers/CSharp/CSharp.csproj', 'readers/Sql/Sql.csproj'], sha: 'c' },
    { files: ['npm/readers/sql/package.json'], sha: 'd' },
    { files: ['readers/Tests/SessionTests.cs', 'src/main.rs', 'readers/Readers.slnx'], sha: 'e' },
    { files: ['readers/CSharp/CSharpReader.cs'], sha: 'f' },
  ]);

  assert.deepEqual(found, [
    { assembly: 'yak-reader-csharp', folder: 'readers/CSharp', path: 'readers/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/Sql', path: 'readers/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/Sql', path: 'readers/Protocol/', sha: 'b' },
    { assembly: 'yak-reader-sql', folder: 'readers/Sql', path: 'npm/readers/sql/', sha: 'd' },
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
