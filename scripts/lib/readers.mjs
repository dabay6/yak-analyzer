import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/** The repository's root. It is found here, not taken from `run.mjs`, which reads this file's list. */
const ROOT = join(import.meta.dirname, '..', '..');

/**
 * The readers released as npm packages of their own (yak-graph spec VERS-2; yak-graph Python spec REL-1): the .NET
 * readers, each a framework-dependent build, and the Python reader, its source files. `component` is its
 * release-please component and its npm package's name after the scope; a release's tag is it, `-v` and the version,
 * and a .NET reader's assembly, which the hand-off file's reader entry starts with `dotnet`, is named the same.
 * `runtime` is what starts it, `folder` its release-please component's path, `project` the file that sets its
 * version, `package` its npm package's folder from the root and `dir` that folder on this machine.
 */
export const READERS = [
  {
    component: 'yak-reader-csharp',
    folder: 'readers/dotnet/CSharp',
    package: 'npm/readers/csharp',
    project: 'readers/dotnet/CSharp/CSharp.csproj',
    runtime: 'dotnet',
  },
  {
    component: 'yak-reader-sql',
    folder: 'readers/dotnet/Sql',
    package: 'npm/readers/sql',
    project: 'readers/dotnet/Sql/Sql.csproj',
    runtime: 'dotnet',
  },
  {
    component: 'yak-reader-python',
    folder: 'readers/python',
    package: 'npm/readers/python',
    project: 'readers/python/yak_reader/__init__.py',
    runtime: 'python',
  },
].map((reader) => {
  return { ...reader, dir: join(ROOT, reader.package) };
});

/** Where a packed reader's build, or its source files, lie inside its package. */
export const BUILD = 'reader';

/**
 * The paths every .NET reader is built from besides its own folder. release-please gives a commit only to the
 * components whose folders it touches, so a commit that changes one of these releases no reader unless it also
 * touches each reader's folder (yak-graph spec VERS-2). The Python reader is its own folder alone.
 */
export const SHARED = ['readers/dotnet/Protocol/', 'readers/dotnet/Directory.Build.props', 'readers/dotnet/Directory.Packages.props'];

/** How each runtime's project file sets the reader's version: a .NET project's `<Version>`, the Python reader's `VERSION`. */
const VERSIONS = {
  dotnet: /<Version>([^<]+)<\/Version>/u,
  python: /^VERSION = "([^"]+)"/mu,
};

/**
 * The paths a reader is built and packed from: its own folder, the shared paths of a .NET reader, and its npm
 * package's folder.
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @returns {string[]} The paths, from the repository's root, a folder's ending in `/`.
 */
export function sources(reader) {
  return [`${reader.folder}/`, ...(reader.runtime === 'dotnet' ? SHARED : []), `${reader.package}/`];
}

/**
 * The version a reader's project file sets, which its `hello` answers with.
 *
 * @param {(typeof READERS)[number]} reader - The reader.
 * @returns {string | undefined} The version, or nothing when the file sets none.
 */
export function projectVersion(reader) {
  return VERSIONS[reader.runtime].exec(readFileSync(join(ROOT, reader.project), 'utf8'))?.[1];
}

/**
 * The commits that change what a reader is built from without touching the reader's own folder, so that
 * release-please would release nothing of the change for it (yak-graph spec VERS-2).
 *
 * @param {readonly { files: readonly string[], sha: string }[]} commits - Each commit and the files it touches.
 * @returns {{ component: string, folder: string, path: string, sha: string }[]} One entry for each such commit and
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
        found.push({ component: reader.component, folder: reader.folder, path, sha });
      }
    }
  }

  return found;
}
