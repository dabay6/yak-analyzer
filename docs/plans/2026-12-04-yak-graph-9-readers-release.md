# yak-graph 9: the readers' release: implementation plan

**Goal:** the C# and SQL readers are released on their own, apart from the analyzer and from each other,
each as an npm package holding a framework-dependent .NET build that runs on the .NET runtime of any
platform, through the release machinery the analyzer already has; and what the first slice owes yakshaver
and its content pack is filed there.

**Architecture:** each reader's folder (`readers/CSharp`, `readers/Sql`) becomes a release-please component
of its own, tagged `yak-reader-csharp-v<version>` and `yak-reader-sql-v<version>`, which bumps the reader's
project file and its npm package under `npm/readers/`; the analyzer's component leaves `readers/` and
`npm/readers/` out. A new job packs both readers once, on Linux, and on a pull request first stops a
commit that changes what a reader is built from without touching the reader's own folder, since
release-please releases a component only for the commits that touch it. The scripts that say whether
there is something to publish, publish it and check it afterwards learn a list of releases, the
analyzer's and each reader's, and act on each release whose tag is on the commit. This is plan 9 of 9, its
own pull request stacked on plan 8's.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** VERS-2, OWED-1, OWED-2

## Global constraints

- Each external reader is released and versioned on its own, apart from the analyzer, as its own npm
  package holding a framework-dependent .NET build that runs on the .NET runtime already on the machine;
  the readers have their own release component, and their first release is in this item (VERS-2).
- A reader's first publish uses an access token, as CONTRIBUTING.md's "Releasing" says a new package must,
  and trusted publishing is set up for it after; that first release happens before npm stops publishing
  with tokens in January 2027 (VERS-2).
- The hand-off file starts a reader as its command says, never through a package manager's launcher
  script (OWED-1): the packages have no `bin`, and a reader is started as `dotnet <assembly>.dll`.
- Nothing publishes but the publishing job, after the owner's approval, in the environment only `main`
  can use (spec PUB-2, CI-5): one job asks for an identity token, holds the npm token and publishes.
- What is owed goes to yakshaver and its content pack through a work item this item opens in each, and not
  in this repository (OWED-1, OWED-2). The item closes once each is filed there.

## The decisions this plan makes

1. **A release component for each reader, with a guard (owner's choice).** `readers/CSharp` and
   `readers/Sql` are components of their own, `simple` in release-please's terms: each has its own
   version, notes, entry in the release pull request and tag (`yak-reader-csharp-v0.1.0`), and bumps its
   project file's `<Version>`, which the reader's `hello` answers with, and its package's `version`. Their
   first release is 0.1.0, the version both already have (`initial-version`: release-please starts a new
   component at 1.0.0 otherwise), and they enter `.release-please-manifest.json` when it is made. The
   analyzer's component leaves out `readers` and `npm/readers`.
2. **The guard is per commit, as release-please reads commits.** release-please hands a commit only to the
   components whose folders it touches, and the readers are also built from `readers/Protocol`, the
   shared `Directory.Build.props` and `Directory.Packages.props`, and their packages under `npm/readers/`.
   A pull request's commit, merges left out, that touches one of those for a reader without touching the
   reader's folder is stopped with one line naming the commit, the path, the reader and the remedy: touch
   the reader's folder in the same commit, such as a line in its `README.md`. The check runs on pull
   requests only, in the job that packs the readers, over the pull request's own commits.
3. **The packages:** `@dabay6/yak-reader-csharp` and `@dabay6/yak-reader-sql` (owner's choice), under
   `npm/readers/csharp` and `npm/readers/sql`, as the analyzer's are under `npm/`. Each holds `reader/`,
   the output of `dotnet publish` in `Release` with no host program (`UseAppHost=false`) and English
   resources only, beside the license and the README, which is the reader folder's own `README.md`. No
   `bin`: the hand-off file names `dotnet` and the assembly.
4. **The readers are packed once,** by a new job, `Pack the readers`, on Linux: a framework-dependent build
   is the same on every platform. It is a required check on `main`, so `.github/rulesets/main.json` lists
   it; the owner sends the ruleset to GitHub when this merges, as with the earlier rulesets.
5. **One list of releases.** `scripts/lib/run.mjs` gains `RELEASES`: the analyzer's (its six packages,
   tag `v<version>`) and each reader's (its package, tag `<assembly>-v<version>`), and the tag helpers
   `release-facts.mjs` had. `release-facts.mjs` says `tagged` when any release's tag is on the commit and
   `publish` when one of those has a package missing; the publishing job publishes the packages of each
   release whose tag is on the commit and skips the rest, the analyzer's included: until now the job
   relied on `release-facts.mjs` alone for that. The release-notes job adds its one line to each release it
   published.
6. **The check of a published reader** installs it from npmjs.com on the same five targets, starts it with
   `dotnet` as the hand-off file does, sends the analyzer's `hello` and `shutdown`, reads its `hello` back
   with the version released, and reads its provenance. The job sets up .NET for it.
7. **`scripts/lib/readers.mjs` finds the repository's root itself,** so that `run.mjs` can import its list
   without an import cycle.
8. **The release tag ruleset** protects `yak-reader-*` tags as it protects `v*`.
9. **The first release is the owner's, after the stack merges.** This plan builds the machinery; the first
   publish of each reader, with a token, is made from `main` once plans 1 to 9 are merged, as
   CONTRIBUTING.md's new "The readers' releases" says. The item's own close waits only for task 5.
10. **What is owed is filed as task 5,** a live check: a work item in yakshaver for OWED-1 and one in
    yakshaver's content pack for OWED-2, each listing what the spec says goes there, and naming the published
    packages and their command. The owner checks that both exist and say it.

## Review focus

- **release-please's behavior is checked only by its settings here.** `initial-version` for a component
  missing from the manifest, `exclude-paths` on the root, the `xml` updater on a project file and the
  `json` updater on a package outside the component are read from its documentation and source, not run:
  the first release pull request after the merge shows them. A release pull request that proposes 1.0.0, or
  moves the analyzer's version for a reader's commit, is the sign one is wrong.
- **The publishing job asks GitHub where each tag is** (`git ls-remote`), as `release-facts.mjs` did; the
  job's checkout has no credentials, which a public repository's tags need none of.
- **A pull request whose base moved** is checked from the base commit it was opened against
  (`pull_request.base.sha`), which GitHub updates on each push to the pull request.
- **The guard reads paths, not effects:** a commit that changes `readers/Tests` or `readers/Readers.slnx`
  alone releases nothing and is not stopped, since neither ships in a package.

### Task 1: The readers' packages, and the guard on their commits

**Implements:** VERS-2

**Test:** `node --test scripts/readers.test.mjs`

**Files:**
- Create: `scripts/lib/readers.mjs`, `scripts/check-reader-commits.mjs`, `scripts/pack-readers.mjs`,
  `scripts/readers.test.mjs`, `npm/readers/csharp/package.json`, `npm/readers/sql/package.json`,
  `readers/CSharp/README.md`, `readers/Sql/README.md`
- Modify: `.gitignore`

**Interfaces:**
- Consumes: `scripts/lib/run.mjs`'s `DIST`, `fail`, `manifest`, `npm`, `ROOT`; the readers' project files.
- Produces: `READERS` (`assembly`, `dir`, `folder`, `package`, `project`), `BUILD`, `SHARED`, `sources`,
  `projectVersion` and `unreleased` in `scripts/lib/readers.mjs`; `node scripts/pack-readers.mjs`, which
  writes `dist/dabay6-yak-reader-<name>-<version>.tgz`; `node scripts/check-reader-commits.mjs <base>
  <head>`.

- [ ] **Step 1: Write the failing test**

The packages' manifests, the readers found in `readers/`, the versions, the paths a reader is built from,
the commits the guard finds, and the guard's usage line.

```js path=scripts/readers.test.mjs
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
```

- [ ] **Step 2: Run it and see it fail**

```bash
node --test scripts/readers.test.mjs
```

Expected: it fails: `scripts/lib/readers.mjs` does not exist.

- [ ] **Step 3: Write the code**

```js path=scripts/lib/readers.mjs
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/** The repository's root. It is found here, not taken from `run.mjs`, which reads this file's list. */
const ROOT = join(import.meta.dirname, '..', '..');

/**
 * The readers released as npm packages of their own, each a framework-dependent .NET build (yak-graph spec
 * VERS-2). `folder` is its release-please component's path, `project` its project file, `package` its npm
 * package's folder from the root and `dir` that folder on this machine, and `assembly` the file the hand-off
 * file's reader entry starts with `dotnet`; a release's tag is the assembly's name, `-v` and the version.
 */
export const READERS = [
  { assembly: 'yak-reader-csharp', folder: 'readers/CSharp', package: 'npm/readers/csharp', project: 'readers/CSharp/CSharp.csproj' },
  { assembly: 'yak-reader-sql', folder: 'readers/Sql', package: 'npm/readers/sql', project: 'readers/Sql/Sql.csproj' },
].map((reader) => {
  return { ...reader, dir: join(ROOT, reader.package) };
});

/** Where a packed reader's build lies inside its package. */
export const BUILD = 'reader';

/**
 * The paths every reader is built from besides its own folder. release-please gives a commit only to the
 * components whose folders it touches, so a commit that changes one of these releases no reader unless it also
 * touches each reader's folder (yak-graph spec VERS-2).
 */
export const SHARED = ['readers/Protocol/', 'readers/Directory.Build.props', 'readers/Directory.Packages.props'];

/**
 * The paths a reader is built and packed from: its own folder, the shared paths and its npm package's folder.
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @returns {string[]} The paths, from the repository's root, a folder's ending in `/`.
 */
export function sources(reader) {
  return [`${reader.folder}/`, ...SHARED, `${reader.package}/`];
}

/**
 * The version a reader's project file sets, which its `hello` answers with.
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @returns {string | undefined} The version, or nothing when the file sets none.
 */
export function projectVersion(reader) {
  return /<Version>([^<]+)<\/Version>/u.exec(readFileSync(join(ROOT, reader.project), 'utf8'))?.[1];
}

/**
 * The commits that change what a reader is built from without touching the reader's own folder, so that
 * release-please would release nothing of the change for it (yak-graph spec VERS-2).
 *
 * @param {readonly { files: readonly string[], sha: string }[]} commits - Each commit and the files it touches.
 * @returns {{ assembly: string, folder: string, path: string, sha: string }[]} One entry for each such commit and
 * reader, with the first path it touches that the reader is built from.
 */
export function unreleased(commits) {
  const found = [];

  for (const { files, sha } of commits) {
    /**
     * Whether the commit touches a path: a file under it, for a folder's path.
     *
     * @param {string} path - The path, a folder's ending in `/`.
     * @returns {boolean} True when it does.
     */
    const touches = (path) => {
      return files.some((file) => {
        return path.endsWith('/') ? file.startsWith(path) : file === path;
      });
    };

    for (const reader of READERS) {
      const path = sources(reader).find(touches);

      if (path !== undefined && !touches(`${reader.folder}/`)) {
        found.push({ assembly: reader.assembly, folder: reader.folder, path, sha });
      }
    }
  }

  return found;
}
```

```js path=scripts/check-reader-commits.mjs
/**
 * Stops a pull request with a commit that changes what a reader is built from (the shared protocol library, the
 * readers' shared build settings or the reader's npm package) without touching the reader's own folder: that
 * folder is the reader's release component, and release-please releases a reader only for the commits that touch
 * it (yak-graph spec VERS-2).
 *
 * `node scripts/check-reader-commits.mjs <base> <head>` reads the commits after `base` up to `head`, merges left
 * out, as release-please reads them.
 */
import { unreleased } from './lib/readers.mjs';
import { fail, git } from './lib/run.mjs';

/** The commits' range. */
const [base, head] = process.argv.slice(2);

if (base === undefined || head === undefined) {
  fail('usage: node scripts/check-reader-commits.mjs <base> <head>');
}

/** Each commit's hash on a line of its own that starts with `@`, then the files it touches. */
const logged = git(['log', '--no-merges', '--format=@%H', '--name-only', `${base}..${head}`]);

/** The commits, each with the files it touches. */
const commits = logged
  .split(/^@/mu)
  .filter((entry) => {
    return entry.trim().length > 0;
  })
  .map((entry) => {
    const [sha, ...files] = entry.split('\n').map((line) => line.trim());

    return {
      files: files.filter((file) => {
        return file.length > 0;
      }),
      sha,
    };
  });

/** The commits release-please would release nothing of, for each reader. */
const found = unreleased(commits);

for (const { assembly, folder, path, sha } of found) {
  console.error(
    `${sha.slice(0, 12)} changes ${path} but not ${folder}/, so release-please would not release ${assembly} for it; touch ${folder}/ in the same commit, such as a line in its README.md on what the change brings`
  );
}

if (found.length > 0) {
  process.exit(1);
}

console.log(`none of the ${commits.length} commits changes what a reader is built from without touching the reader's own folder`);
```

```js path=scripts/pack-readers.mjs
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
```

```json path=npm/readers/csharp/package.json
{
  "name": "@dabay6/yak-reader-csharp",
  "version": "0.1.0",
  "description": "yak-analyzer's reader of C# and MSBuild project files, run on the .NET runtime",
  "keywords": [
    "yak-analyzer",
    "yakshaver",
    "csharp"
  ],
  "homepage": "https://github.com/dabay6/yak-analyzer/tree/main/readers/CSharp#readme",
  "bugs": {
    "url": "https://github.com/dabay6/yak-analyzer/issues"
  },
  "repository": {
    "type": "git",
    "url": "git+https://github.com/dabay6/yak-analyzer.git",
    "directory": "npm/readers/csharp"
  },
  "license": "MIT",
  "files": [
    "reader"
  ],
  "publishConfig": {
    "access": "public"
  }
}
```

```json path=npm/readers/sql/package.json
{
  "name": "@dabay6/yak-reader-sql",
  "version": "0.1.0",
  "description": "yak-analyzer's reader of T-SQL files, run on the .NET runtime",
  "keywords": [
    "yak-analyzer",
    "yakshaver",
    "sql"
  ],
  "homepage": "https://github.com/dabay6/yak-analyzer/tree/main/readers/Sql#readme",
  "bugs": {
    "url": "https://github.com/dabay6/yak-analyzer/issues"
  },
  "repository": {
    "type": "git",
    "url": "git+https://github.com/dabay6/yak-analyzer.git",
    "directory": "npm/readers/sql"
  },
  "license": "MIT",
  "files": [
    "reader"
  ],
  "publishConfig": {
    "access": "public"
  }
}
```

````markdown path=readers/CSharp/README.md
# yak-reader-csharp

yak-analyzer's reader of C#: it reads `.cs` files and the MSBuild project files beside them
(`.csproj`, `.props`), from their source alone, and hands yak-analyzer what they declare and use:
the routes they map, the calls they make, the packages they publish and depend on. It never builds
the project, runs its code or uses the network.

yak-analyzer starts it as a program of its own, which speaks the reader protocol on its standard
input and output. The package holds a framework-dependent build that runs on the .NET 10 runtime, or
a later one, on any platform:

```sh
dotnet node_modules/@dabay6/yak-reader-csharp/reader/yak-reader-csharp.dll
```

A store's hand-off file names that command in the reader's entry; yakshaver writes it.

The reader is released on its own, apart from yak-analyzer, from
[`readers/CSharp`](https://github.com/dabay6/yak-analyzer/tree/main/readers/CSharp) in the
yak-analyzer repository. A change to the protocol library or the readers' shared settings that
changes what this reader does is noted here, so that it is released.
````

````markdown path=readers/Sql/README.md
# yak-reader-sql

yak-analyzer's reader of T-SQL: it reads `.sql` files, from their source alone, and hands
yak-analyzer the stored procedures they declare and the tables they read. It never connects to a
database, runs a script or uses the network.

yak-analyzer starts it as a program of its own, which speaks the reader protocol on its standard
input and output. The package holds a framework-dependent build that runs on the .NET 10 runtime, or
a later one, on any platform:

```sh
dotnet node_modules/@dabay6/yak-reader-sql/reader/yak-reader-sql.dll
```

A store's hand-off file names that command in the reader's entry; yakshaver writes it.

The reader is released on its own, apart from yak-analyzer, from
[`readers/Sql`](https://github.com/dabay6/yak-analyzer/tree/main/readers/Sql) in the
yak-analyzer repository. A change to the protocol library or the readers' shared settings that
changes what this reader does is noted here, so that it is released.
````

```gitignore edit path=.gitignore
<<<<<<< find
/npm/platforms/*/LICENSE
/npm/platforms/*/yak-analyzer
/npm/platforms/*/yak-analyzer.exe
=======
/npm/platforms/*/LICENSE
/npm/platforms/*/yak-analyzer
/npm/platforms/*/yak-analyzer.exe
/npm/readers/*/LICENSE
/npm/readers/*/README.md
/npm/readers/*/reader/
>>>>>>> replace
```

- [ ] **Step 4: Run it and see it pass, and pack the readers**

```bash
node --test scripts/readers.test.mjs
node scripts/pack-readers.mjs
printf '{"type":"hello","protocols":[1]}\n{"type":"shutdown"}\n' | dotnet npm/readers/csharp/reader/yak-reader-csharp.dll
```

Expected: the seven tests pass; `dist/` holds `dabay6-yak-reader-csharp-0.1.0.tgz` and
`dabay6-yak-reader-sql-0.1.0.tgz`, each with `reader/`, `LICENSE`, `README.md` and `package.json`; the
packed C# reader answers `{"type":"hello","protocols":[1],"name":"csharp","version":"0.1.0",...}`.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add scripts npm/readers readers/CSharp/README.md readers/Sql/README.md .gitignore
git commit -m "build(readers): pack each reader as an npm package of its own"
```

Expected: every gate passes; the commit touches both readers' folders, as its own guard asks.

### Task 2: Each reader released on its own

**Implements:** VERS-2

**Test:** `node --test scripts/release-settings.test.mjs scripts/publishing.test.mjs`

**Files:**
- Modify: `release-please-config.json`, `scripts/lib/run.mjs`, `scripts/release-facts.mjs`,
  `scripts/dry-run-publish.mjs`, `scripts/check-published.mjs`, `scripts/release-settings.test.mjs`,
  `scripts/publishing.test.mjs`

**Interfaces:**
- Consumes: task 1's `READERS` and `BUILD`.
- Produces: `RELEASES`, `git`, `thisCommit` and `taggedCommit` in `scripts/lib/run.mjs`; the publishing
  script's output `tags`, which replaces `tag`; release-please's components `readers/CSharp` and
  `readers/Sql`.

- [ ] **Step 1: Write the failing tests**

The readers' components and the analyzer's left-out paths; the releases in publishing order.

```js edit path=scripts/release-settings.test.mjs
<<<<<<< find
import { join, relative } from 'node:path';
import { test } from 'node:test';

import { MAIN_DIR, manifest, PACKAGE_DIRS, ROOT } from './lib/run.mjs';

/**
=======
import { join, relative } from 'node:path';
import { test } from 'node:test';

import { READERS } from './lib/readers.mjs';
import { MAIN_DIR, manifest, PACKAGE_DIRS, ROOT } from './lib/run.mjs';

/**
>>>>>>> replace
<<<<<<< find
  assert.equal(settings['include-v-in-tag'], true);
});

test("release-please's own record of the version is the version in the tree", () => {
  assert.deepEqual(JSON.parse(read('.release-please-manifest.json')), { '.': manifest(MAIN_DIR).version });
});

test('pull requests move the Cargo pins, the actions and the Rust version (spec PUB-7)', () => {
=======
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

test("each reader is a release component of its own folder: its tag is its assembly's name and the version, and it bumps the project file and the npm package", () => {
  for (const reader of READERS) {
    const component = JSON.parse(read('release-please-config.json')).packages[reader.folder];

    assert.equal(component['release-type'], 'simple');
    assert.equal(component.component, reader.assembly);
    assert.equal(component['package-name'], reader.assembly);
    assert.equal(component['include-component-in-tag'], true);
    assert.equal(component['include-v-in-tag'], true);
    assert.equal(component['bump-minor-pre-major'], true);
    // A component release-please has never released starts at 1.0.0 unless it is told otherwise.
    assert.equal(component['initial-version'], '0.1.0');
    assert.deepEqual(component['extra-files'], [
      { path: reader.project.slice(reader.folder.length + 1), type: 'xml', xpath: '//Project/PropertyGroup/Version' },
      { jsonpath: '$.version', path: `/${reader.package}/package.json`, type: 'json' },
    ]);
  }
});

test('pull requests move the Cargo pins, the actions and the Rust version (spec PUB-7)', () => {
>>>>>>> replace
```

```js edit path=scripts/publishing.test.mjs
<<<<<<< find
import { basename, join } from 'node:path';
import { test } from 'node:test';

import { MAIN_DIR, PACKAGE_DIRS, PUBLISHER, REGISTRY, ROOT, TARGETS } from './lib/run.mjs';

/** The script that publishes, and tries the publishing. */
const SCRIPT = join(ROOT, 'scripts', 'dry-run-publish.mjs');
=======
import { basename, join } from 'node:path';
import { test } from 'node:test';

import { READERS } from './lib/readers.mjs';
import { MAIN_DIR, manifest, PACKAGE_DIRS, PUBLISHER, REGISTRY, RELEASES, ROOT, TARGETS } from './lib/run.mjs';

/** The script that publishes, and tries the publishing. */
const SCRIPT = join(ROOT, 'scripts', 'dry-run-publish.mjs');
>>>>>>> replace
<<<<<<< find
  assert.deepEqual(PACKAGE_DIRS.slice(0, 5).map((dir) => basename(dir)), TARGETS);
});

test('the targets are the folders under npm/platforms', () => {
  assert.deepEqual([...TARGETS].sort(), readdirSync(join(ROOT, 'npm', 'platforms')).sort());
});
=======
  assert.deepEqual(PACKAGE_DIRS.slice(0, 5).map((dir) => basename(dir)), TARGETS);
});

test("the analyzer's release is published first, then each reader's on its own, each tagged with its name and version (yak-graph spec VERS-2)", () => {
  assert.deepEqual(
    RELEASES.map(({ dirs, tag }) => ({ dirs, tag })),
    [
      { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
      ...READERS.map(({ assembly, dir }) => ({ dirs: [dir], tag: `${assembly}-v${manifest(dir).version}` })),
    ]
  );
});

test('the targets are the folders under npm/platforms', () => {
  assert.deepEqual([...TARGETS].sort(), readdirSync(join(ROOT, 'npm', 'platforms')).sort());
});
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
node --test scripts/release-settings.test.mjs scripts/publishing.test.mjs
```

Expected: they fail: `RELEASES` is not exported, and the config has no reader component.

- [ ] **Step 3: Write the code**

```json edit path=release-please-config.json
<<<<<<< find
        "npm/platforms/darwin-x64/package.json",
        "npm/platforms/linux-x64/package.json",
        "npm/platforms/linux-arm64/package.json"
      ]
    }
  }
=======
        "npm/platforms/darwin-x64/package.json",
        "npm/platforms/linux-x64/package.json",
        "npm/platforms/linux-arm64/package.json"
      ],
      "exclude-paths": [
        "readers",
        "npm/readers"
      ]
    },
    "readers/CSharp": {
      "release-type": "simple",
      "package-name": "yak-reader-csharp",
      "component": "yak-reader-csharp",
      "include-component-in-tag": true,
      "include-v-in-tag": true,
      "bump-minor-pre-major": true,
      "initial-version": "0.1.0",
      "extra-files": [
        {
          "type": "xml",
          "path": "CSharp.csproj",
          "xpath": "//Project/PropertyGroup/Version"
        },
        {
          "type": "json",
          "path": "/npm/readers/csharp/package.json",
          "jsonpath": "$.version"
        }
      ]
    },
    "readers/Sql": {
      "release-type": "simple",
      "package-name": "yak-reader-sql",
      "component": "yak-reader-sql",
      "include-component-in-tag": true,
      "include-v-in-tag": true,
      "bump-minor-pre-major": true,
      "initial-version": "0.1.0",
      "extra-files": [
        {
          "type": "xml",
          "path": "Sql.csproj",
          "xpath": "//Project/PropertyGroup/Version"
        },
        {
          "type": "json",
          "path": "/npm/readers/sql/package.json",
          "jsonpath": "$.version"
        }
      ]
    }
  }
>>>>>>> replace
```

```js edit path=scripts/lib/run.mjs
<<<<<<< find
import { appendFileSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

/** The repository's root. */
export const ROOT = join(import.meta.dirname, '..', '..');

=======
import { appendFileSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { READERS } from './readers.mjs';

/** The repository's root. */
export const ROOT = join(import.meta.dirname, '..', '..');

>>>>>>> replace
<<<<<<< find
  MAIN_DIR,
];

/** The binary's file name on this machine. */
export const BINARY = process.platform === 'win32' ? 'yak-analyzer.exe' : 'yak-analyzer';

=======
  MAIN_DIR,
];

/**
 * Each release and its packages' folders, in the order they are published: the analyzer's, whose tag is `v` and
 * the version, then each reader's, released on its own with a tag of its assembly's name, `-v` and the version
 * (spec PUB-2a; yak-graph spec VERS-2).
 */
export const RELEASES = [
  { dirs: PACKAGE_DIRS, tag: `v${manifest(MAIN_DIR).version}` },
  ...READERS.map(({ assembly, dir }) => {
    return { dirs: [dir], tag: `${assembly}-v${manifest(dir).version}` };
  }),
];

/** The binary's file name on this machine. */
export const BINARY = process.platform === 'win32' ? 'yak-analyzer.exe' : 'yak-analyzer';

>>>>>>> replace
<<<<<<< find
  return join(DIST, `${name.replace('@', '').replace('/', '-')}-${version}.tgz`);
}

/**
 * Runs npm or npx and waits for it. Both are batch files on Windows, which Node starts only through a shell, and
 * the shell splits an argument at its spaces unless it is quoted.
=======
  return join(DIST, `${name.replace('@', '').replace('/', '-')}-${version}.tgz`);
}

/**
 * Runs git and gives what it printed.
 *
 * @param {readonly string[]} args - git's arguments.
 * @returns {string} Its standard output, trimmed.
 */
export function git(args) {
  const ended = spawnSync('git', args, { encoding: 'utf8' });

  if (ended.status !== 0) {
    fail(`git ${args.join(' ')} failed: ${ended.error?.message ?? ended.stderr}`);
  }

  return ended.stdout.trim();
}

/**
 * The commit this run built.
 *
 * @returns {string} Its hash.
 */
export function thisCommit() {
  return process.env.GITHUB_SHA ?? git(['rev-parse', 'HEAD']);
}

/**
 * The commit a tag points at as the repository on GitHub has it, through a tag object when there is one. A tag
 * is still on its commit when a job is run again, so it says whether a release was made there (spec PUB-2a).
 *
 * @param {string} tag - The tag.
 * @returns {string | undefined} The commit's hash, or nothing when there is no such tag.
 */
export function taggedCommit(tag) {
  const listed = git(['ls-remote', '--tags', 'origin', `refs/tags/${tag}`, `refs/tags/${tag}^{}`])
    .split('\n')
    .filter((line) => {
      return line.length > 0;
    })
    .map((line) => {
      const [sha, ref] = line.split('\t');

      return { ref, sha };
    });

  return (listed.find(({ ref }) => ref.endsWith('^{}')) ?? listed[0])?.sha;
}

/**
 * Runs npm or npx and waits for it. Both are batch files on Windows, which Node starts only through a shell, and
 * the shell splits an argument at its spaces unless it is quoted.
>>>>>>> replace
```

```js path=scripts/release-facts.mjs
/**
 * Says whether this commit is a release with something left to publish, from two facts that are still true when
 * a job is run again (spec PUB-2a): a release's tag points at this very commit, and that release's packages are
 * not yet whole on npmjs.com. It asks for each release, the analyzer's and each reader's (yak-graph spec VERS-2),
 * and never asks release-please whether a release was just made.
 *
 * It hands the workflow `tagged` (a release's tag is on this commit) and `publish` (and a package of it is still
 * missing).
 */
import { isPublished, manifest, output, RELEASES, taggedCommit, thisCommit } from './lib/run.mjs';

/** The commit this run built. */
const commit = thisCommit();

/** The releases whose tag is on this commit. */
const here = RELEASES.filter(({ tag }) => {
  const tagged = taggedCommit(tag);

  console.log(`${tag} is ${tagged === undefined ? 'not a tag yet' : tagged === commit ? 'on this commit' : 'on another commit'}`);

  return tagged === commit;
});

/** Those of them with a package still missing from npmjs.com. */
const missing = here.filter(({ dirs, tag }) => {
  const isMissingOne = dirs.some((dir) => {
    const { name, version } = manifest(dir);

    return !isPublished(name, version);
  });

  console.log(`${tag}: ${isMissingOne ? 'a package is still to be published' : 'every package is published'}`);

  return isMissingOne;
});

output('tagged', String(here.length > 0));
output('publish', String(missing.length > 0));
```

```js path=scripts/dry-run-publish.mjs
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

import {
  DIST,
  fail,
  isPublished,
  MAIN_DIR,
  manifest,
  npm,
  output,
  packedFile,
  PUBLISHER,
  REGISTRY,
  RELEASES,
  sleep,
  taggedCommit,
  thisCommit,
} from './lib/run.mjs';

/** The marker the publishing job sets for this script, and nothing else does. */
const PUBLISHING_JOB = 'YAK_ANALYZER_PUBLISHING_JOB';

/** What npm's dry run says when the version is already published. */
const ALREADY_PUBLISHED = 'cannot publish over the previously published versions';

/** How many times, a quarter of a minute apart, npmjs.com is asked for a package that was just published. */
const TRIES = 20;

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

/** The commit this run built. Asked only when publishing. */
const commit = publishing ? thisCommit() : undefined;

/** The releases whose tag is on this commit: only theirs are published. Asked only when publishing. */
const here = publishing
  ? RELEASES.filter(({ tag }) => {
      return taggedCommit(tag) === commit;
    })
  : [];

/**
 * Stops unless every platform package of the analyzer's release is on npmjs.com at the version, for anyone to
 * install, so that the main package is never published without one (spec PUB-16). A package just published can
 * take a moment to show.
 *
 * @param {(typeof RELEASES)[number]} release - The analyzer's release.
 * @param {string} version - The version being published.
 */
const platformsArePublished = (release, version) => {
  for (const { isMain, name, release: its } of packages) {
    if (isMain || its !== release) {
      continue;
    }

    let found = false;

    for (let i = 0; i < TRIES && !found; i += 1) {
      if (i > 0) {
        sleep(15);
      }

      found = isPublished(name, version);
    }

    if (!found) {
      fail(`${name}@${version} is not on npmjs.com, so the main package is not published; put it right and run the job again`);
    }
  }
};

/** The packages this run published. */
const published = [];

/** The tags of the releases it published a package of. */
const tags = new Set();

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
    fail(`npm could not publish ${name}@${version}; put it right and run the job again`);
  }

  published.push(name);
  tags.add(release.tag);
}

if (publishing) {
  const stored = (process.env.NODE_AUTH_TOKEN ?? '') !== '';
  const way = stored
    ? 'A token was stored for this run, so it does not show which way npm took.'
    : 'No token was stored for this run, so they were published by trusted publishing.';

  output('tags', [...tags].join(' '));
  output('published', published.join(' '));
  output('line', published.length === 0 ? '' : `Published to npm by one run of the job: ${published.join(', ')}. ${way}`);
}
```

```js path=scripts/check-published.mjs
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
```

- [ ] **Step 4: Run them and see them pass, and try the publishing**

```bash
node --test scripts/release-settings.test.mjs scripts/publishing.test.mjs
node scripts/dry-run-publish.mjs
node scripts/release-facts.mjs
```

Expected: the tests pass; the dry run passes for both readers' packed files from task 1; the facts say
`v0.14.0 is on another commit`, `yak-reader-csharp-v0.1.0 is not a tag yet`, `tagged=false` and
`publish=false`.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add release-please-config.json scripts
git commit -m "build(release): release and publish each reader on its own"
```

Expected: every gate passes; the commit is made.

### Task 3: The workflow packs, publishes and checks the readers

**Implements:** VERS-2

**Test:** `node --test scripts/workflow.test.mjs`

**Files:**
- Modify: `.github/workflows/ci.yml`, `.github/rulesets/main.json`, `.github/rulesets/release-tags.json`,
  `scripts/workflow.test.mjs`

**Interfaces:**
- Consumes: task 1's `pack-readers.mjs` and `check-reader-commits.mjs`; task 2's publishing output
  `tags` and `check-published.mjs`.
- Produces: the job `pack-readers` (`Pack the readers`) and its artifact `pkg-readers`; the required check
  `Pack the readers`; the protected tags `yak-reader-*`.

- [ ] **Step 1: Write the failing tests**

The required checks, the protected tags, the readers' job and its guard, the jobs that take its files,
and the release notes of each release.

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
 */
const count = (text) => workflow.split(text).length - 1;

/** The two jobs a pull request runs that are not a target's. */
const NAMED = ['Pack the main package', 'Rehearse the publishing'];

test('the checks required on main are the seven jobs a pull request runs (spec PROT-1, PUB-17)', () => {
  const required = ruleset('main.json').rules[0].parameters.required_status_checks.map(({ context }) => context);
  const built = [...workflow.matchAll(/- \{ target: ([\w-]+), runner: [\w.-]+, image: /gu)].map(([, target]) => target);

=======
 */
const count = (text) => workflow.split(text).length - 1;

/** The three jobs a pull request runs that are not a target's. */
const NAMED = ['Pack the main package', 'Pack the readers', 'Rehearse the publishing'];

/**
 * A job's text in the workflow: from its key to the next job's.
 *
 * @param {string} key - The job's key.
 * @returns {string} Its text.
 */
const job = (key) => {
  const start = workflow.indexOf(`\n  ${key}:`);
  const next = workflow.slice(start + 1).search(/\n  [\w-]+:\r?\n/u);

  assert.ok(start >= 0, `the job ${key} is in the workflow`);

  return next < 0 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
};

test('the checks required on main are the eight jobs a pull request runs (spec PROT-1, PUB-17)', () => {
  const required = ruleset('main.json').rules[0].parameters.required_status_checks.map(({ context }) => context);
  const built = [...workflow.matchAll(/- \{ target: ([\w-]+), runner: [\w.-]+, image: /gu)].map(([, target]) => target);

>>>>>>> replace
<<<<<<< find

  assert.equal(tags.target, 'tag');
  assert.equal(tags.enforcement, 'active');
  assert.deepEqual(tags.conditions.ref_name.include, ['refs/tags/v*']);
  assert.deepEqual(tags.bypass_actors, [{ actor_id: 5, actor_type: 'RepositoryRole', bypass_mode: 'always' }]);

  for (const rule of ['creation', 'update', 'deletion']) {
=======

  assert.equal(tags.target, 'tag');
  assert.equal(tags.enforcement, 'active');
  // The analyzer's tags, and each reader's (yak-graph spec VERS-2).
  assert.deepEqual(tags.conditions.ref_name.include, ['refs/tags/v*', 'refs/tags/yak-reader-*']);
  assert.deepEqual(tags.bypass_actors, [{ actor_id: 5, actor_type: 'RepositoryRole', bypass_mode: 'always' }]);

  for (const rule of ['creation', 'update', 'deletion']) {
>>>>>>> replace
<<<<<<< find
});

test("every target builds and tests the readers, with the .NET SDK, before the Rust tests (yak-graph spec TEST-4, AMD-2)", () => {
  const sdk = workflow.indexOf('uses: actions/setup-dotnet@');
  const readers = workflow.indexOf('run: dotnet test --solution readers/Readers.slnx');
  const target = workflow.indexOf('\n  target:');
  const after = workflow.indexOf('\n  rehearse:');
  const cargo = workflow.indexOf('run: cargo test --release --locked');

  assert.equal(count('uses: actions/setup-dotnet@'), 1);
  assert.equal(count('run: dotnet test --solution readers/Readers.slnx'), 1);
  assert.ok(target >= 0, 'the target job is in the workflow');
  assert.ok(target < sdk, 'the .NET SDK is set up in the target job');
  assert.ok(sdk < readers, 'the .NET SDK is set up before the readers are tested');
  assert.ok(readers < cargo, 'the readers are tested before the Rust tests');
  assert.ok(readers < after, 'the readers are tested in the target job, before the rehearse job');
});
=======
});

test("every target builds and tests the readers, with the .NET SDK, before the Rust tests (yak-graph spec TEST-4, AMD-2)", () => {
  const target = job('target');
  const sdk = target.indexOf('uses: actions/setup-dotnet@');
  const readers = target.indexOf('run: dotnet test --solution readers/Readers.slnx');
  const cargo = target.indexOf('run: cargo test --release --locked');

  assert.equal(count('run: dotnet test --solution readers/Readers.slnx'), 1);
  assert.ok(sdk >= 0, 'the .NET SDK is set up in the target job');
  assert.ok(sdk < readers, 'the .NET SDK is set up before the readers are tested');
  assert.ok(readers < cargo, 'the readers are tested before the Rust tests');
});

test("the readers are packed once, after a pull request's commits are checked against their release components (yak-graph spec VERS-2)", () => {
  const packing = job('pack-readers');
  const checked = packing.indexOf('run: node scripts/check-reader-commits.mjs "$BASE" "$HEAD"');
  const packed = packing.indexOf('run: node scripts/pack-readers.mjs');

  // The check reads the pull request's commits, so the checkout has the whole history.
  assert.match(packing, /\n {10}fetch-depth: 0\r?\n/u);
  assert.match(packing, /\n {8}if: github\.event_name == 'pull_request'\r?\n {8}run: node scripts\/check-reader-commits\.mjs/u);
  assert.ok(packing.includes('BASE: ${{ github.event.pull_request.base.sha }}'));
  assert.ok(packing.includes('HEAD: ${{ github.event.pull_request.head.sha }}'));
  assert.ok(checked >= 0 && checked < packed, 'the commits are checked before the readers are packed');
  assert.ok(packing.indexOf('uses: actions/setup-dotnet@') < packed, 'the .NET SDK is set up before the readers are packed');
  assert.ok(packing.includes('run: node scripts/dry-run-publish.mjs\n') || packing.includes('run: node scripts/dry-run-publish.mjs\r\n'));
  assert.ok(packing.includes('name: pkg-readers'));
});

test("the rehearsal and the publishing take the readers' packed files too, and the check of a published reader starts it with .NET", () => {
  assert.match(job('rehearse'), /needs: \[pack-main, target, pack-readers\]/u);
  assert.match(job('publish'), /needs: \[release-facts, pack-main, target, pack-readers, rehearse\]/u);
  assert.ok(job('check-published').includes('uses: actions/setup-dotnet@'));
  assert.equal(count('uses: actions/setup-dotnet@'), 3);
});

test("the publishing job's one line goes to the notes of each release it published (spec PUB-13)", () => {
  const notes = job('release-notes');

  assert.ok(notes.includes('TAGS: ${{ needs.publish.outputs.tags }}'));
  assert.ok(notes.includes('for tag in $TAGS; do'));
  assert.ok(job('publish').includes('tags: ${{ steps.publish.outputs.tags }}'));
});
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
node --test scripts/workflow.test.mjs
```

Expected: they fail: the workflow has no job `pack-readers`, and the rulesets name neither the new check
nor the readers' tags.

- [ ] **Step 3: Write the workflow and the rulesets**

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
          path: dist/*.tgz
          if-no-files-found: error

  target:
    name: ${{ matrix.target }}
    needs: pack-main
=======
          path: dist/*.tgz
          if-no-files-found: error

  # The readers' packages, each a framework-dependent build that runs on the .NET runtime of every platform, so
  # each is packed once (yak-graph spec VERS-2). A pull request first has each of its commits that changes what a
  # reader is built from touch the reader's own folder, the only commits release-please releases the reader for.
  pack-readers:
    name: Pack the readers
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: 0
      - uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - name: Each commit that changes what a reader is built from touches the reader's folder
        if: github.event_name == 'pull_request'
        run: node scripts/check-reader-commits.mjs "$BASE" "$HEAD"
        env:
          BASE: ${{ github.event.pull_request.base.sha }}
          HEAD: ${{ github.event.pull_request.head.sha }}
      - uses: actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73 # v6.1.0
        with:
          dotnet-version: 10.0.x
      - run: node scripts/pack-readers.mjs
      - run: node scripts/dry-run-publish.mjs
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: pkg-readers
          path: dist/*.tgz
          if-no-files-found: error

  target:
    name: ${{ matrix.target }}
    needs: pack-main
>>>>>>> replace
<<<<<<< find
          path: dist/dabay6-yak-analyzer-${{ matrix.target }}-*.tgz
          if-no-files-found: error

  # The publishing job's own steps, on every pull request and push, without publishing (spec PUB-17): the six
  # packed files gathered as that job gathers them, and the dry run over all six in the order they are published.
  rehearse:
    name: Rehearse the publishing
    needs: [pack-main, target]
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
=======
          path: dist/dabay6-yak-analyzer-${{ matrix.target }}-*.tgz
          if-no-files-found: error

  # The publishing job's own steps, on every pull request and push, without publishing (spec PUB-17): every
  # packed file gathered as that job gathers them, and the dry run over all of them in the order they are
  # published.
  rehearse:
    name: Rehearse the publishing
    needs: [pack-main, target, pack-readers]
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
>>>>>>> replace
<<<<<<< find
  publish:
    name: Publish to npm
    if: needs.release-facts.outputs.publish == 'true'
    needs: [release-facts, pack-main, target, rehearse]
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    outputs:
      tag: ${{ steps.publish.outputs.tag }}
      line: ${{ steps.publish.outputs.line }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
=======
  publish:
    name: Publish to npm
    if: needs.release-facts.outputs.publish == 'true'
    needs: [release-facts, pack-main, target, pack-readers, rehearse]
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    outputs:
      tags: ${{ steps.publish.outputs.tags }}
      line: ${{ steps.publish.outputs.line }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
>>>>>>> replace
<<<<<<< find
          NODE_AUTH_TOKEN: ${{ secrets.NPM_TOKEN }}
          YAK_ANALYZER_PUBLISHING_JOB: 'true'

  # Adds one line to the release's notes: the packages that run published, and whether a token was stored for
  # it (spec PUB-13).
  release-notes:
    name: Say how it was published
    if: needs.publish.outputs.line != ''
=======
          NODE_AUTH_TOKEN: ${{ secrets.NPM_TOKEN }}
          YAK_ANALYZER_PUBLISHING_JOB: 'true'

  # Adds one line to the notes of each release the run published: the packages it published, and whether a
  # token was stored for it (spec PUB-13).
  release-notes:
    name: Say how it was published
    if: needs.publish.outputs.line != ''
>>>>>>> replace
<<<<<<< find
      contents: write
    steps:
      - run: |
          gh release view "$TAG" --json body --jq .body > notes.md
          printf '\n%s\n' "$LINE" >> notes.md
          gh release edit "$TAG" --notes-file notes.md
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          TAG: ${{ needs.publish.outputs.tag }}
          LINE: ${{ needs.publish.outputs.line }}

  # Installs the published packages by name from npmjs.com on every target, as a user's npm will, and reads
  # back their provenance (spec PUB-9, PUB-15). It runs whenever the tag is on this commit, so running it again
  # checks again.
  check-published:
    name: Published ${{ matrix.target }}
    if: always() && needs.release-facts.outputs.tagged == 'true' && (needs.publish.result == 'success' || needs.publish.result == 'skipped')
=======
      contents: write
    steps:
      - run: |
          for tag in $TAGS; do
            gh release view "$tag" --json body --jq .body > notes.md
            printf '\n%s\n' "$LINE" >> notes.md
            gh release edit "$tag" --notes-file notes.md
          done
        env:
          GH_TOKEN: ${{ github.token }}
          GH_REPO: ${{ github.repository }}
          TAGS: ${{ needs.publish.outputs.tags }}
          LINE: ${{ needs.publish.outputs.line }}

  # Installs the packages of each release made on this commit by name from npmjs.com on every target, as a user's
  # npm will, starts a reader with the .NET runtime as the hand-off file does, and reads back their provenance
  # (spec PUB-9, PUB-15; yak-graph spec VERS-2). It runs whenever a release's tag is on this commit, so running it
  # again checks again.
  check-published:
    name: Published ${{ matrix.target }}
    if: always() && needs.release-facts.outputs.tagged == 'true' && (needs.publish.result == 'success' || needs.publish.result == 'skipped')
>>>>>>> replace
<<<<<<< find
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - run: node scripts/check-published.mjs
=======
        with:
          node-version: 22.18.0
          package-manager-cache: false
      - uses: actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73 # v6.1.0
        with:
          dotnet-version: 10.0.x
      - run: node scripts/check-published.mjs
>>>>>>> replace
```

```json edit path=.github/rulesets/main.json
<<<<<<< find
        "do_not_enforce_on_create": false,
        "required_status_checks": [
          { "context": "Pack the main package", "integration_id": 15368 },
          { "context": "win32-x64", "integration_id": 15368 },
          { "context": "darwin-arm64", "integration_id": 15368 },
          { "context": "darwin-x64", "integration_id": 15368 },
=======
        "do_not_enforce_on_create": false,
        "required_status_checks": [
          { "context": "Pack the main package", "integration_id": 15368 },
          { "context": "Pack the readers", "integration_id": 15368 },
          { "context": "win32-x64", "integration_id": 15368 },
          { "context": "darwin-arm64", "integration_id": 15368 },
          { "context": "darwin-x64", "integration_id": 15368 },
>>>>>>> replace
```

```json edit path=.github/rulesets/release-tags.json
<<<<<<< find
  ],
  "conditions": {
    "ref_name": {
      "include": ["refs/tags/v*"],
      "exclude": []
    }
  },
=======
  ],
  "conditions": {
    "ref_name": {
      "include": ["refs/tags/v*", "refs/tags/yak-reader-*"],
      "exclude": []
    }
  },
>>>>>>> replace
```

- [ ] **Step 4: Run them and see them pass**

```bash
node --test scripts/workflow.test.mjs
```

Expected: every test passes.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add .github scripts/workflow.test.mjs
git commit -m "ci(readers): pack, publish and check each reader's release"
```

Expected: every gate passes; the pull request's run shows the job `Pack the readers` passing.

### Task 4: The guide says how a reader is released

**Implements:** VERS-2

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`, `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: tasks 1 to 3's packages, components, guard and jobs.
- Produces: CONTRIBUTING.md's "The readers' releases".

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
  }
});

test('the guide says how lints, formatting and blame work (lints spec DOC-1, DOC-2, LINT-5)', () => {
  for (const said of [
    "turns on clippy's pedantic group",
=======
  }
});

test("the guide says how a reader is released on its own, and how its first release is made (yak-graph spec VERS-2)", () => {
  const text = guide.replaceAll('\r\n', '\n');

  for (const said of [
    '### The readers\' releases',
    '`@dabay6/yak-reader-csharp` and `@dabay6/yak-reader-sql`',
    '`dotnet <package>/reader/<assembly>.dll`',
    '`yak-reader-csharp-v0.1.0`',
    'The analyzer\'s release leaves out\n`readers/` and `npm/readers/`',
    'touches the reader\'s folder too',
    'before npm stops publishing with tokens in January 2027',
  ]) {
    assert.ok(text.includes(said), said);
  }

  assert.ok(text.indexOf('### The readers\' releases') < text.indexOf('### When a release fails'));
});

test('the guide says how lints, formatting and blame work (lints spec DOC-1, DOC-2, LINT-5)', () => {
  for (const said of [
    "turns on clippy's pedantic group",
>>>>>>> replace
```

- [ ] **Step 2: Run it and see it fail**

```bash
node --test scripts/contributing.test.mjs
```

Expected: the new test fails: the guide has no "The readers' releases".

- [ ] **Step 3: Write the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
that is new, a later platform's for one, cannot start this way, since a setup needs a package
that exists: it is first published with a token, as the first six were.

### When a release fails

- **A target's job fails after the merge.** Nothing is published. Run the failed job again. If
=======
that is new, a later platform's for one, cannot start this way, since a setup needs a package
that exists: it is first published with a token, as the first six were.

### The readers' releases

The C# and SQL readers are released on their own, apart from the analyzer and from each other, as
the npm packages `@dabay6/yak-reader-csharp` and `@dabay6/yak-reader-sql`. Each holds the reader's
framework-dependent build, which runs on the .NET runtime of any platform, started as
`dotnet <package>/reader/<assembly>.dll`. Each reader's folder, `readers/CSharp` and `readers/Sql`,
is a release component of its own: release-please gives it its own version, written into its
project file and its package under `npm/readers/`, its own notes, its own entry in the release pull
request, and its own tag, `yak-reader-csharp-v0.1.0` for one. The analyzer's release leaves out
`readers/` and `npm/readers/`, so a reader's release never moves the analyzer's version.

release-please releases a reader only for the commits that touch its folder. A commit that changes
what a reader is built from, the protocol library in `readers/Protocol`, the readers' shared
`Directory.Build.props` and `Directory.Packages.props`, or the reader's package under
`npm/readers/`, touches the reader's folder too, such as a line in its `README.md` on what the
change brings. A pull request with a commit that does not is stopped by the job that packs the
readers.

A reader's release is made as the analyzer's is: the merge of the release pull request and the
approval of the publishing job, which publishes each release whose tag is on the merged commit,
and nothing else. Five jobs then install each reader published, start it with the .NET runtime and
read its `hello` back. A reader's first release is the first publish of a new package, so it is made
with a token, before npm stops publishing with tokens in January 2027: make an access token that can
write to `@dabay6`, with "Bypass 2FA" chosen and a life of days, and store it as the secret
`NPM_TOKEN` of the environment `npm` before approving the job. Afterwards delete the token, on
GitHub and on npmjs.com, set up trusted publishing for the new package as step 3 says, and set it
to refuse tokens.

### When a release fails

- **A target's job fails after the merge.** Nothing is published. Run the failed job again. If
>>>>>>> replace
```

- [ ] **Step 4: Run it and see it pass**

```bash
node --test scripts/contributing.test.mjs
```

Expected: every test passes.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add CONTRIBUTING.md scripts/contributing.test.mjs
git commit -m "docs(readers): say how each reader is released on its own"
```

Expected: every gate passes; the commit is made.

### Task 5: What is owed, filed in yakshaver and its content pack

**Implements:** OWED-1, OWED-2

**Check:** a work item exists in yakshaver listing OWED-1's four parts (the design spec amendments and the
format 2 schema's home; the engine writing a format 2 hand-off file for a store, with its projects, their
declarations, the readers it installed with the commands that start and update them, and each project's
rules from its packs; the impact question as a `yak` command and then its MCP tool, running
`yak-analyzer impact`; the tool-servers spec's non-goal and rejected alternative amended), and one in
yakshaver's content pack listing OWED-2's (the readers as pinned tools, `@dabay6/yak-reader-csharp` and
`@dabay6/yak-reader-sql`, started as `dotnet <package>/reader/<assembly>.dll`, with the .NET 10 runtime,
their extensions and the kinds each supplies; the generic pack's rules for minimal-API route calls and a
stored procedure call by command type; the organization's pack's rule for its endpoint group convention and
its mediator's handler type). Each names this item and its spec, and neither names a private repository.

- [ ] **Step 1: File the yakshaver item**

From a checkout of yakshaver, with the description written to a file first:

```bash
yak work open --slug yak-graph-owed --title "yak-graph: what the first slice owes yakshaver" --description "$(cat owed-1.md)"
```

Expected: a new item in yakshaver's queue, whose description lists OWED-1's four parts and links this item.

- [ ] **Step 2: File the content pack's item**

From a checkout of yakshaver's content pack:

```bash
yak work open --slug yak-graph-owed --title "yak-graph: the readers and rules the first slice owes the pack" --description "$(cat owed-2.md)"
```

Expected: a new item in the content pack's queue, whose description lists OWED-2's three parts, the two
packages and their command, and links this item.
