import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { test } from 'node:test';

/** The repository's root, where the hook and CI run commitlint. */
const ROOT = import.meta.dirname;

/** commitlint's command line, as the repository installs it. */
const CLI = join(ROOT, 'node_modules', '@commitlint', 'cli', 'cli.js');

/**
 * Runs commitlint on a message from the root, with this project's config and words.
 *
 * @param {string} message - The message.
 * @returns {{ passed: boolean, output: string }} Whether it passed, and what commitlint printed.
 */
const lint = (message) => {
  const ran = spawnSync(process.execPath, [CLI, '--config', join(ROOT, 'commitlint.config.mjs')], {
    cwd: ROOT,
    encoding: 'utf8',
    input: message,
  });

  return { passed: ran.status === 0, output: `${ran.stdout}${ran.stderr}` };
};

/** A commit Dependabot made on `main`, 600448684f97f3d3d51cbfe08454c1097ccf92c1, as it wrote it. */
const DEPENDABOT = `chore(deps): bump regex from 1.13.1 to 1.13.2

Bumps [regex](https://github.com/rust-lang/regex) from 1.13.1 to 1.13.2.
- [Release notes](https://github.com/rust-lang/regex/releases)
- [Changelog](https://github.com/rust-lang/regex/blob/master/CHANGELOG.md)
- [Commits](https://github.com/rust-lang/regex/compare/1.13.1...1.13.2)

---
updated-dependencies:
- dependency-name: regex
  dependency-version: 1.13.2
  dependency-type: direct:production
  update-type: version-update:semver-patch
...

Signed-off-by: dependabot[bot] <support@github.com>
`;

test("this project's words pass the spell check (commits spec CONF-4, TEST-1a)", () => {
  const { passed, output } = lint('fix(reader): read the sarif report clippy and yakshaver write\n');

  assert.ok(passed, output);
});

test("a Dependabot commit from this repository's history, and release-please's commit, pass (RULE-8)", () => {
  for (const message of [DEPENDABOT, 'chore: release main\n', 'chore(main): release 0.19.0\n']) {
    const { passed, output } = lint(message);

    assert.ok(passed, output);
  }
});

test('three of the untyped commits that reached main are refused (TEST-1a)', () => {
  for (const message of [
    'List every direct use of a change with --direct\n',
    "Expect --direct in the guide's impact line\n",
    'Plan the impact cut by closeness\n',
  ]) {
    const { passed, output } = lint(message);

    assert.ok(!passed, message);
    assert.ok(output.includes('[type-empty]'), output);
  }
});

test("a refusal points to the guide's section on fixing a message (RULE-9)", () => {
  const { output } = lint('Plan the impact cut by closeness\n');

  assert.ok(output.includes('CONTRIBUTING.md#commits-and-pull-requests'), output);
});
