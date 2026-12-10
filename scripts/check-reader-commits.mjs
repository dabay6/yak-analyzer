/**
 * Stops a pull request with a commit that changes what a reader is built from (the .NET readers' shared protocol
 * library and build settings, or the reader's npm package) without touching the reader's own folder: that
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

for (const { component, folder, path, sha } of found) {
  console.error(
    `${sha.slice(0, 12)} changes ${path} but not ${folder}/, so release-please would not release ${component} for it; touch ${folder}/ in the same commit, such as a line in its README.md on what the change brings`
  );
}

if (found.length > 0) {
  process.exit(1);
}

console.log(`none of the ${commits.length} commits changes what a reader is built from without touching the reader's own folder`);
