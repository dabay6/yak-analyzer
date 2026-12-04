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
  { assembly: 'yak-reader-csharp', folder: 'readers/dotnet/CSharp', package: 'npm/readers/csharp', project: 'readers/dotnet/CSharp/CSharp.csproj' },
  { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', package: 'npm/readers/sql', project: 'readers/dotnet/Sql/Sql.csproj' },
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
export const SHARED = ['readers/dotnet/Protocol/', 'readers/dotnet/Directory.Build.props', 'readers/dotnet/Directory.Packages.props'];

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
