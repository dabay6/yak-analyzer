/**
 * Packs each reader into `dist/`, as the file npm would publish (yak-graph spec VERS-2): the reader's
 * framework-dependent release build, which runs on the .NET runtime of any platform, with no launcher of its own,
 * beside the license and the reader's README.
 *
 * `node scripts/pack-readers.mjs` needs the .NET SDK the readers build with.
 */
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';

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

  copyFileSync(join(ROOT, 'LICENSE'), join(reader.dir, 'LICENSE'));
  copyFileSync(join(ROOT, reader.folder, 'README.md'), join(reader.dir, 'README.md'));

  const packed = npm('npm', ['pack', '--pack-destination', DIST], { cwd: reader.dir, stdio: 'inherit' });

  if (packed.status !== 0) {
    fail(`npm pack failed in ${reader.dir}`);
  }
}
