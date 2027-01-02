import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import { ROOT, TARGETS } from './lib/run.mjs';

/** The workflow's text. It is read as text: nothing here parses YAML, and nothing needs to. */
const workflow = readFileSync(join(ROOT, '.github', 'workflows', 'ci.yml'), 'utf8');

/**
 * Reads a ruleset that is sent to GitHub.
 *
 * @param {string} name - The file's name under `.github/rulesets/`.
 * @returns {Record<string, any>} The ruleset.
 */
const ruleset = (name) => JSON.parse(readFileSync(join(ROOT, '.github', 'rulesets', name), 'utf8'));

/**
 * How many times a piece of text is in the workflow.
 *
 * @param {string} text - The text.
 * @returns {number} The count.
 */
const count = (text) => workflow.split(text).length - 1;

/** The jobs a pull request alone runs: what is linted, tested, built and packed (pull request's build spec CI-10). */
const BUILDING = ['pack-main', 'pack-readers', 'target', 'rehearse'];

/** The four jobs a pull request runs that are not a target's. */
const NAMED = ['Pack the main package', 'Pack the readers', 'Rehearse the publishing', 'Commit messages'];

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

test('the checks required on main are the nine jobs a pull request runs (spec PROT-1, PUB-17; commits spec CHECK-5)', () => {
  const required = ruleset('main.json').rules[0].parameters.required_status_checks.map(({ context }) => context);
  const built = [...workflow.matchAll(/- \{ target: ([\w-]+), runner: [\w.-]+, image: /gu)].map(([, target]) => target);

  assert.deepEqual(built, TARGETS);
  assert.deepEqual([...required].sort(), [...NAMED, ...TARGETS].sort());

  for (const name of NAMED) {
    assert.match(workflow, new RegExp(`\\n    name: ${name}\\r?\\n`, 'u'), name);
  }
});

test("the commit messages job runs the commit config's one check on a pull request's whole history, and publishes nothing (commits spec CHECK-2, CHECK-3, CHECK-6; commit-config spec CI-1)", () => {
  const commits = job('commits').replaceAll('\r\n', '\n');

  for (const said of [
    '\n    name: Commit messages\n',
    "\n    if: github.event_name == 'pull_request'\n",
    '\n    runs-on: ubuntu-24.04\n',
    '\n          fetch-depth: 0\n',
    '\n          persist-credentials: false\n',
    '\n          node-version: 22.18.0\n',
    '\n          package-manager-cache: false\n',
    '\n      - run: npm ci --ignore-scripts\n',
    '\n        run: npx --no-install dabay6-commit-config check\n',
  ]) {
    assert.ok(commits.includes(said), said);
  }

  for (const absent of ['upload-artifact', 'permissions:', 'secrets.', 'environment:', 'needs:', 'npm run ']) {
    assert.ok(!commits.includes(absent), absent);
  }
});

test("what is linted, tested, built and packed runs on a pull request alone (pull request's build spec CI-10)", () => {
  for (const key of BUILDING) {
    assert.match(job(key), /\n {4}if: github\.event_name == 'pull_request'\r?\n/u, key);
  }

  assert.match(job('target'), /\n {4}timeout-minutes: 60\r?\n/u);
});

test("the pull request's run records the tree it built, once everything is packed (pull request's build spec CI-11)", () => {
  const rehearse = job('rehearse');

  assert.ok(rehearse.includes("run: git rev-parse 'HEAD^{tree}' > tree.txt"));
  assert.match(rehearse, /name: built-tree\r?\n {10}path: tree\.txt\r?\n {10}if-no-files-found: error/u);
});

test("every push to main takes the files of the pull request's run, tries their publishing and keeps them, reading and nothing more (pull request's build spec TAKE-1, TAKE-5)", () => {
  const take = job('take');
  const taken = take.indexOf('run: node scripts/take-built.mjs');
  const tried = take.indexOf('run: node scripts/dry-run-publish.mjs --all');
  const kept = take.indexOf('uses: actions/upload-artifact@');

  assert.match(take, /\n {4}if: github\.event_name == 'push'\r?\n/u);
  assert.match(
    take,
    /\n {4}permissions:\r?\n {6}actions: read\r?\n {6}contents: read\r?\n {6}pull-requests: read\r?\n {4}outputs:/u
  );
  assert.ok(taken >= 0 && taken < tried, 'the files are taken before their publishing is tried');
  assert.ok(tried < kept, 'they are kept once their publishing was tried');
  assert.match(take, /name: pkg-all\r?\n {10}path: dist\/\*\.tgz\r?\n {10}if-no-files-found: error/u);
  assert.ok(take.includes('built: ${{ steps.take.outputs.built }}'));
  assert.ok(job('publish').includes('YAK_ANALYZER_BUILT_BY: ${{ needs.take.outputs.built }}'));

  for (const absent of ['needs:', 'environment:', 'secrets.', 'cargo ', 'scripts/pack']) {
    assert.ok(!take.includes(absent), absent);
  }
});

test('a pull request merges only once it is up to date with main (spec GUARD-1)', () => {
  assert.equal(ruleset('main.json').rules[0].parameters.strict_required_status_checks_policy, true);
});

test('the published packages are checked on the same five targets (spec PUB-9)', () => {
  const checked = [...workflow.matchAll(/- \{ target: ([\w-]+), runner: [\w.-]+ \}/gu)].map(([, target]) => target);

  assert.deepEqual(checked, TARGETS);
});

test('the published packages are checked only after this run published them, or when all six were there (spec WAIT-6a)', () => {
  assert.equal(
    count(
      "    if: always() && needs.release-facts.outputs.tagged == 'true' && (needs.publish.result == 'success' || (needs.publish.result == 'skipped' && needs.release-facts.outputs.publish == 'false'))"
    ),
    1
  );
});

test('the check of the published packages stops after 40 minutes (spec WAIT-7, LAG-3a)', () => {
  assert.match(workflow, /\n {4}name: Published \$\{\{ matrix\.target \}\}\r?\n(?: {4}\S.*\r?\n)*? {4}timeout-minutes: 40\r?\n/u);
});

test('every action is pinned to a full commit hash, with its version beside it (spec CI-4)', () => {
  const uses = [...workflow.matchAll(/uses: (\S+)(.*)/gu)];

  assert.ok(uses.length > 0);

  for (const [, action, rest] of uses) {
    assert.match(action, /^[\w./-]+@[0-9a-f]{40}$/u, action);
    assert.match(rest.trimEnd(), /^ # v\d+\.\d+\.\d+$/u, action);
  }
});

test("no trigger runs a fork's code with the repository's rights (spec CI-2)", () => {
  assert.equal(count('pull_request_target'), 0);
  assert.equal(count('workflow_run'), 0);
});

test('one job can ask for an identity token, and one other can write the contents (spec CI-3)', () => {
  assert.equal(count('id-token: write'), 1);
  assert.equal(count('contents: write'), 1);
  assert.equal(count('\npermissions:\n  contents: read\n') + count('\r\npermissions:\r\n  contents: read\r\n'), 1);
});

test('the publishing job alone has the marker, the npm token and the publishing environment (spec CI-5, PROT-2)', () => {
  assert.equal(count("YAK_ANALYZER_PUBLISHING_JOB: 'true'"), 1);
  assert.equal(count('secrets.NPM_TOKEN'), 1);
  assert.equal(count('environment: npm'), 1);
  assert.equal(count('--publish'), 1);
});

test("release-please alone has the token that opens the release pull request, in its own environment (spec PUB-1a)", () => {
  assert.equal(count('secrets.RELEASE_PLEASE_TOKEN'), 1);
  assert.equal(count('environment: release'), 1);
});

test('a job turns every run on main red while a merged release pull request waits for its tag, reading and nothing more (untagged spec CATCH-1, CATCH-2, CATCH-6)', () => {
  const untagged = job('untagged');

  assert.ok(untagged.includes('name: No merged release pull request left untagged'));
  assert.ok(untagged.includes("if: github.event_name == 'push' && !cancelled()"));
  assert.ok(untagged.includes('needs: release-please'));
  assert.match(untagged, /\n {4}permissions:\r?\n {6}contents: read\r?\n {6}pull-requests: read\r?\n {4}steps:/u);
  assert.ok(untagged.includes('fetch-depth: 0'));
  assert.ok(untagged.includes('run: node scripts/check-untagged.mjs'));
  assert.ok(untagged.includes('GH_TOKEN: ${{ github.token }}'));
  assert.ok(untagged.includes('RELEASE_PLEASE_RESULT: ${{ needs.release-please.result }}'));
  assert.ok(!untagged.includes('environment:'));
  assert.ok(!untagged.includes('RELEASE_PLEASE_TOKEN'));
});

test('only administrators can make, move or delete a release tag (spec PROT-1a)', () => {
  const tags = ruleset('release-tags.json');

  assert.equal(tags.target, 'tag');
  assert.equal(tags.enforcement, 'active');
  // The analyzer's tags, and each reader's (yak-graph spec VERS-2).
  assert.deepEqual(tags.conditions.ref_name.include, ['refs/tags/v*', 'refs/tags/yak-reader-*']);
  assert.deepEqual(tags.bypass_actors, [{ actor_id: 5, actor_type: 'RepositoryRole', bypass_mode: 'always' }]);

  for (const rule of ['creation', 'update', 'deletion']) {
    assert.ok(
      tags.rules.some(({ type }) => type === rule),
      rule
    );
  }
});

test("every target builds and tests the readers, with the .NET SDK, before the Rust tests (yak-graph spec TEST-4, AMD-2)", () => {
  const target = job('target');
  const sdk = target.indexOf('uses: actions/setup-dotnet@');
  const readers = target.indexOf('run: dotnet test --solution readers/dotnet/Readers.slnx');
  const cargo = target.indexOf('run: cargo test --release --locked');

  assert.equal(count('run: dotnet test --solution readers/dotnet/Readers.slnx'), 1);
  assert.ok(sdk >= 0, 'the .NET SDK is set up in the target job');
  assert.ok(sdk < readers, 'the .NET SDK is set up before the readers are tested');
  assert.ok(readers < cargo, 'the readers are tested before the Rust tests');
});

test('every target tests the Python reader with Python 3.11, and names that Python to the Rust tests (yak-graph Python spec TST-4)', () => {
  const target = job('target');
  const setUp = target.indexOf('uses: actions/setup-python@');
  const named = target.indexOf('run: echo "YAK_TEST_PYTHON=${SET_UP:-/opt/python/cp311-cp311/bin/python}" >> "$GITHUB_ENV"');
  const tested = target.indexOf('"$YAK_TEST_PYTHON" -m unittest discover -s readers/python/tests -t readers/python');
  const cargo = target.indexOf('run: cargo test --release --locked');

  // Windows and macOS set it up; a manylinux image ships its own, which the next step names.
  assert.match(
    target,
    /uses: actions\/setup-python@\S+ # v\S+\r?\n {8}id: python\r?\n {8}if: matrix\.image == ''\r?\n {8}with:\r?\n {10}python-version: '3\.11'\r?\n/u
  );
  assert.ok(target.includes('SET_UP: ${{ steps.python.outputs.python-path }}'));
  assert.ok(setUp >= 0 && setUp < named, 'Python is set up before it is named');
  assert.ok(named < tested, 'it is named before the Python reader is tested');
  assert.ok(tested < cargo, 'the Python reader is tested before the Rust tests');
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

test("the rehearsal and the publishing take the readers' packed files too, and the check of a published reader starts it with .NET or Python", () => {
  assert.match(job('rehearse'), /needs: \[pack-main, target, pack-readers\]/u);
  assert.match(job('publish'), /needs: \[release-facts, take\]/u);
  assert.ok(job('check-published').includes('uses: actions/setup-dotnet@'));
  assert.equal(count('uses: actions/setup-dotnet@'), 3);
  assert.match(job('check-published'), /uses: actions\/setup-python@\S+ # v\S+\r?\n {8}with:\r?\n {10}python-version: '3\.11'\r?\n/u);
  assert.equal(count('uses: actions/setup-python@'), 2);
});

test("each release it published gets the publishing job's line for that release in its notes (spec PUB-13)", () => {
  const notes = job('release-notes');

  assert.ok(notes.includes("if: needs.publish.outputs.tags != ''"));
  assert.ok(notes.includes('TAGS: ${{ needs.publish.outputs.tags }}'));
  assert.ok(notes.includes('LINES: ${{ needs.publish.outputs.lines }}'));
  assert.ok(notes.includes('for tag in $TAGS; do'));
  assert.ok(notes.includes(`line=$(jq -r --arg tag "$tag" '.[$tag]' <<< "$LINES")`));
  assert.ok(notes.includes(`printf '\\n%s\\n' "$line" >> notes.md`));
  assert.ok(job('publish').includes('tags: ${{ steps.publish.outputs.tags }}'));
  assert.ok(job('publish').includes('lines: ${{ steps.publish.outputs.lines }}'));
});
