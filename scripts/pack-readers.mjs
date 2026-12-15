/**
 * Packs each reader into `dist/`, as the file npm would publish (yak-graph spec VERS-2; yak-graph Python spec
 * REL-1): a .NET reader's framework-dependent release build, which runs on the .NET runtime of any platform, with no
 * launcher of its own, or the Python reader's source files, which any Python 3.11 or later runs, beside the license
 * and the reader's README.
 *
 * `node scripts/pack-readers.mjs` needs the .NET SDK the .NET readers build with.
 */
import { spawnSync } from 'node:child_process';
import { copyFileSync, cpSync, mkdirSync, rmSync } from 'node:fs';
import { basename, join } from 'node:path';

import { BUILD, projectVersion, READERS } from './lib/readers.mjs';
import { DIST, fail, manifest, npm, ROOT } from './lib/run.mjs';

mkdirSync(DIST, { recursive: true });

for (const reader of READERS) {
  const { name, version } = manifest(reader.dir);
  const built = projectVersion(reader);

  if (built !== version) {
    fail(`${reader.project} sets the version ${built}, but ${name} is ${version}; they are released together`);
  }

  const build = join(reader.dir, BUILD);

  // A build left from an earlier run could hold a file this one no longer makes.
  rmSync(build, { force: true, recursive: true });

  if (reader.runtime === 'python') {
    // The hand-off file starts `main.py` with Python, which imports the package beside it; the tests stay behind,
    // and so does any bytecode a local run left.
    mkdirSync(build, { recursive: true });
    copyFileSync(join(ROOT, reader.folder, 'main.py'), join(build, 'main.py'));
    cpSync(join(ROOT, reader.folder, 'yak_reader'), join(build, 'yak_reader'), {
      filter: (path) => {
        return basename(path) !== '__pycache__';
      },
      recursive: true,
    });
  } else {
    // No host program: the hand-off file starts the reader as `dotnet <assembly>.dll`, on every platform.
    const published = spawnSync(
      'dotnet',
      [
        'publish',
        join(ROOT, reader.project),
        '--configuration',
        'Release',
        '--output',
        build,
        '-p:UseAppHost=false',
        '-p:SatelliteResourceLanguages=en',
      ],
      { stdio: 'inherit' }
    );

    if (published.status !== 0) {
      fail(`dotnet publish failed for ${reader.project}`);
    }
  }

  copyFileSync(join(ROOT, 'LICENSE'), join(reader.dir, 'LICENSE'));
  copyFileSync(join(ROOT, reader.folder, 'README.md'), join(reader.dir, 'README.md'));

  const packed = npm('npm', ['pack', '--pack-destination', DIST], { cwd: reader.dir, stdio: 'inherit' });

  if (packed.status !== 0) {
    fail(`npm pack failed in ${reader.dir}`);
  }
}
