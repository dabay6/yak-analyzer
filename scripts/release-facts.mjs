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
