# What yakshaver's swap needs from the analyzer

**Status:** draft.

**Work item:** `2026-12-30-yakshaver-swap-needs`.

**Amends:**

- `docs/specs/2026-11-11-reading-a-project-design.md`: KEY-3, since in a checkout's file a pack's glob or path
  no longer applies in every folder yak lists (FOLD-1); and HO-2, whose table says what a project's
  declaration may hold (FORM-2).
- `docs/specs/2026-11-13-dead-code-findings-design.md`, ENTRY-4 to ENTRY-6 and COMMIT-5, and
  `docs/specs/2026-11-15-dead-code-comparison-design.md`, CONF-1 and CI-1: in a checkout's file, a "detection
  folder" is one that counts under FOLD-1, decided for each side of `--base` (FOLD-3).
- `docs/specs/2026-11-30-yak-graph-first-slice-design.md`, HO-2: what a project's declaration may hold in
  format 2 (FORM-4).

**Design spec:** HAND-9, HAND-15 and REL-8 of `docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the
yakshaver repository, called "the design spec" below. It is not on that repository's `main` yet, but on the
branch `feat/in-house-code-intelligence-engine`, pull request #213. A choice marked "Session's call" was made
while writing this spec, not by the owner. This spec is the analyzer's part of step 1 of that spec's ORDER-3.

## Intent

yakshaver is about to make this analyzer its audit, in place of fallow, the third-party analyzer it uses
today. It calls that **the swap**. yak, yakshaver's program, writes a **hand-off file** for each checkout: a
JSON file that tells the analyzer where the checkout is, in which folders yak found something it knows
(`detection.folders`), and the **declarations**, facts about how the project is wired, such as its **entry
points**, the files that something outside the code starts. A declaration comes from a **pack**, yak's content
about tools, or from the project itself. They are grouped by **stack**, yak's word for one technology a
project uses.

Three things here stand in the way of the swap:

- **Real findings are missed.** The analyzer applies a pack's globs once in every listed folder, as if each
  were a package. yak lists any folder where it found a stack, such as a test folder that holds only a
  `tsconfig.json`. On a made-up project with `test/` listed and no `package.json` in it, the released
  analyzer, 0.21.0, took `test/index.js` and `test/eslint.config.js` for entry points, because a pack's globs
  named `index.js` and `eslint.config.js`. Without `test` in the list, it reports both as unused.
- **One mistake gets the wrong advice.** A project that states a key only a pack may state, such as
  `commandFiles`, is told that the hand-off file is not format 1 and that yak should write it again. Writing
  it again changes nothing. The analyzer has the right message, which names the key, but the check of the
  file's form stops the run before it.
- **yakshaver can't read the interface version without running the release.** The **interface version** is the
  number that says which form of hand-off file, declarations and output a release speaks (`CONTRIBUTING.md`,
  "The commands"); yak refuses an analyzer with another one. A job there will look for a new release each day
  and open a pull request that moves yakshaver to it. That job holds a token that can write to the repository,
  so it must not run a release nobody has looked at.

The swap names a release of the analyzer that has these changes, so its plan waits for that release.

## Goals, non-goals and anti-goals

Goals:

- In a checkout's reading, a listed folder with no `package.json` changes nothing in what the analyzer
  reports.
- A project that states a key it may not state is told which key, and that only a pack may state it.
- From this release on, the npm registry says which interface version each release speaks.

Non-goals:

- Changing what yak lists. yak reports where it found a stack; which of those folders are packages is for the
  analyzer to say (design spec HAND-15).
- Timing the explain tools, the MCP server's `explain_export`, `explain_file` and `import_path`. The design
  spec's SWAP-12 asks that none is slower than fallow's. Pull request #137 timed them on Linux and Windows for
  0.20.4, and each was faster on every project.
- Accepting `unreported` from a pack. It is the key for files in which no finding is reported, and only a
  project may state it. yakshaver no longer hands over a pack's empty list, which was the only need for it.

Anti-goals:

- A finding lost in a folder that is a package.
- A change that breaks interface version 1 or hand-off format 1. Both keep their numbers.

## Requirements

### Folders that are not packages

- **FOLD-1** A folder of `detection.folders` other than the root counts only when the checkout has a
  `package.json` directly in it. The other folders are left out wherever the analyzer uses the list: for the
  globs of `entries`, `data` and `generated`, the paths of `internal`, and the configuration files and command
  files that `configEntries` and `commandFiles` name. A file in a folder that is left out belongs to the
  deepest folder above it that counts, as it would if yak had not listed the folder.
- **FOLD-2** "Has a `package.json`" means that the file is among the files the analyzer lists for that
  reading, which leaves out what git ignores. Whether a declaration calls the file data, or whether it can be
  parsed, makes no difference. Session's call: which files are data depends on the folders, so the folders
  can't depend on it.
- **FOLD-3** With `--base`, `audit` reads the checkout and the commit it is compared with, and each of the two
  decides from its own files. A branch that removes a folder's `package.json` so gets new findings for what
  the pack's globs had kept there. One that adds a `package.json` can change findings too, since the folder's
  files are then matched from it and not from the folder above. Either way the change is the branch's own.
  Session's call.
- **FOLD-4** The root always counts, with or without a `package.json`, so a repository whose only package is
  in a sub-folder reads as it does today.
- **FOLD-5** The analyzer adds no notice that it left a folder out: yak lists such folders in the ordinary
  course, and in most there is nothing to fix. Where a file there is now reported, the finding names it. The
  notices it gives today keep their rules, so a pack's glob that matches only in a folder left out is now said
  to match no file. The notice for a package that is in no listed folder stays as it is, since a package's
  folder always has a `package.json`. Session's call.
- **FOLD-6** A hand-off file in format 2 is read as it is today. It describes a **store**, several projects in
  any language, for the commands `impact` and `links`. A C#, SQL or Python project's folder has no
  `package.json` in the ordinary case, and its pack's `data` globs must go on applying there. Those commands
  use no entry points, so they have nothing to gain from FOLD-1. Session's call.
- **FOLD-7** Made-up projects in the tests cover each part of this. One holds a listed folder with a
  `tsconfig.json` and no `package.json`, and a second one that is a package. Files in the first that a pack's
  glob names are reported as unused, and the ones in the second are not. A pack's `data` glob marks a file in
  the second and none in the first. A test of a store holds a listed folder with no `package.json`, where a
  pack's `data` glob written relative to the folder still applies. With `--base`, a branch that removes a
  folder's `package.json` gets its files as new findings (FOLD-3). The `duplication` command, which marks data
  and generated files on a path of its own, looks for copies in the same files as `audit` does. Others cover,
  for a folder left out that lies under one that counts: a `generated` glob, an `internal` path, a
  `configEntries` file, and a command file, the last two matched from the folder above, with a value or a
  command's folder relative to it; a root with no `package.json` (FOLD-4); and the notice for a glob that now
  matches nothing (FOLD-5).
- **FOLD-8** Before this work is handed over, the build and 0.21.0 are run on the same hand-off files, for
  yakshaver and one other repository of the swap's comparison at the least, and for the rest where they are on
  the computer. The files are written by a yak built from yakshaver's branch
  `feat/analyzer-2-built-in-declarations` or a later one, whose pack holds the declarations, with each
  repository's own declarations set. Each file must list at least one folder that is left out and hold a
  pack's `entries` and `configEntries`, or its run shows nothing. Every finding that differs is judged against
  the code, and a false one is settled before the release.

### The hand-off file's schema

- **FORM-1** `tests/hand-off/hand-off-1.schema.json` becomes a copy of yakshaver's schema as its commit
  `038ad79cbe49f51ef7fb3f81a4886e800a9ba2f7` or a later one has it. The note beside it,
  `tests/hand-off/README.md`, names the commit, the pull request that carries it, dabay6/yakshaver#425, and
  the new digest. A project's declaration may then hold any JSON value.
- **FORM-2** The analyzer's check of the file's form takes any JSON value as a project's declaration. The
  check of the declarations, which comes after it and the interface version's, refuses each value it can't
  use, as it does for a pack's today. A project that states `commandFiles` is so told that only a pack may
  state that key and to change it in the project's own declarations.
- **FORM-3** Every value the analyzer refuses today is still refused, with exit 1, and only the message
  changes. The one exception is a whole number above 2^53 - 1, for a key that takes a number: a project's is
  then taken, as a pack's is today.
- **FORM-4** Format 2's schema and its check change in the same way, since format 2 says that it carries
  stacks as format 1 does, and one function reads both. Format 2's schema is this repository's own (the note
  beside it). Session's call.

### The interface version in npm

- **META-1** `npm/yak-analyzer/package.json` states the interface version (the design spec's REL-8) as
  `"yakAnalyzer": { "interfaceVersion": 1 }`. npm keeps a field it does not know and the registry serves it,
  as it does Angular's `ng-update`, so `npm view @dabay6/yak-analyzer@<version> yakAnalyzer.interfaceVersion`
  prints it with nothing installed. The name is the session's call. Only the main package has it: yakshaver
  names no other.
- **META-2** A test fails when that number and the one the analyzer is built with differ, so a change that
  raises one raises both.
- **META-3** `CONTRIBUTING.md` says that the number is also there, and that the field keeps its name and place
  in every later interface version, since a reader looks there to learn the version. No release before this
  one has the field, so a reader that finds none can't tell the version and stops there.

## Alternatives considered

- **yak lists only folders with a `package.json`.** Rejected by the design spec (HAND-15): yak would have to
  know what a package is to one tool, and its list serves others.
- **Leave a folder out only where a glob would match in it.** The same result for entry points, decided anew
  at each place that uses the list. One list, cut once, can't be forgotten at a new one.
- **A notice for each folder left out.** Rejected: it would appear on every run in a repository such as one
  with a .NET service beside a web app, and ask for nothing.
- **A notice only where a pack's glob would have matched a file in a folder left out.** It would explain the
  case in the first risk below. Rejected: it would also appear in every case this change is for, such as an
  unused `test/index.js`, and there it would point a person to a declaration that hides a true finding. The
  finding already names the file. Session's call.
- **Keep the form's check and change its message** to name the key. Rejected by the design spec (HAND-9): two
  checks would then hold the list of keys a project may state.
- **Put the interface version in the package's `keywords`, or in the release's notes.** Both can be read
  without running anything. Rejected: a keyword is for people who search, and notes are text with no form a
  job can rely on.

## Risks

- **A project loses what a pack said about a folder** with a `tsconfig.json` and no `package.json`. A file
  there that a pack's glob made an entry point is then called unused, and so are the files that a tool's
  configuration file there names, such as its tests. A repository with one `package.json` at its root and an
  app in each sub-folder would show this most. A file that a pack called data or generated is read and
  reported on again, and a broken `package.json` or `tsconfig.json` among such data can stop the run. In each
  case the project declares the file itself, with a glob from the root. No repository gates on this analyzer
  before the swap. The comparison before the swap (the design spec's PROOF-15) uses one release for both of
  its runs, so it can't show what this change does; FOLD-8 does. Tried with 0.21.0 on yakshaver and on one
  other repository, with and without the 2 and 9 folders in question, the findings and notices were the same.
  yakshaver's own pack states no `data` or `generated` glob.
- **yakshaver's schema changes again before its pull request merges.** The copy names its commit, and the test
  that compares digests fails only when the copy and its note disagree, so nothing here notices. The swap's
  plan compares the two files once more.
- **The registry drops the field.** Nothing promises that it keeps one. Once the release is published, the
  command in META-1 is run to read it back, before yakshaver relies on it.

## Left to the builder

- Where the list is cut, as long as it is in one place.
- The names of the tests, and which existing tests change.
- The order of the commits. Each is a change of its own in the changelog: the folders and the message are
  `fix`, and the interface version is `feat`.
