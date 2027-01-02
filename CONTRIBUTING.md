# Contributing

This file holds the rules that shape every change here, the toolchain, and the gates a change
passes before it is reviewable.

## The design comes first

The analyzer is built from a written spec,
`docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the
[yakshaver](https://github.com/dabay6/yakshaver) repository. Every requirement there has an ID,
and a change here names the IDs it implements. The spec fixes the contract between three
repositories: this one, yakshaver's engine, and yakshaver's content pack. A change to that
contract is made in the spec first.

## Rules that shape every change

- **A tool's convention is a declaration, never code here.** When a declaration can state what a
  tool starts, the analyzer does not learn the tool's name.
- **Tests use made-up projects.** Each fixture is a small project written for the test, with its
  expected findings written down. No code is copied from a real project.
- **No private names.** Nothing committed here names a machine, or a private repository other
  than yakshaver, which this program is built for; and nothing copies a private repository's
  code. That includes the repositories the analyzer is checked against.
- **It only reads.** A change that makes the analyzer run a project's code, write inside a
  checkout, or use the network is not accepted. The programs it may start are `git` and the reader
  programs a store's hand-off file names. A reader is held to the same rule: it reads the files it
  is given, and never runs the project's code, writes inside a checkout or uses the network. The
  readers in `readers/` have a test each that reading a project changes no file in it; a reader
  that breaks the rule is not accepted.
- **Dependencies are pinned to exact versions.** oxc changes in ordinary weekly releases.

## Toolchain

- Rust, at the one exact version `rust-toolchain.toml` names. With `rustup` installed, `cargo`
  fetches that version by itself the first time it runs here.
- Node 22.18 or later, for the launcher, its tests and the scripts in `scripts/`. They need no
  package beyond Node itself.
- The npm package [`@dabay6/commit-config`](https://github.com/dabay6/commit-config), for the commit check
  and the spelling check only, pinned in the root `package.json`, with `package-lock.json` committed. Run
  `npm ci` once in each checkout and each new worktree: it installs the package and turns on its two hooks,
  `commit-msg` and `pre-commit`, which git runs from `.githooks/`. Until it has run, a fresh clone checks no
  commit, and a new worktree refuses every one and says to run it. Run it once more in a checkout from
  before the move to version 2, which otherwise checks no commit. What happens on a branch from before the
  move is in [the package's README](https://github.com/dabay6/commit-config#moving-onto-the-package). On each
  machine, `yak project carry-add '!/node_modules/'`, run once, keeps yak from offering to copy that folder
  into the worktrees it makes.
- The .NET 10 SDK or later, for the C# and SQL readers in `readers/dotnet/`. `global.json` runs
  their tests on Microsoft.Testing.Platform, and their packages are pinned in
  `readers/dotnet/Directory.Packages.props`.
- Python 3.11 or later, for the Python reader in `readers/python/` and the Rust tests that start
  it. It uses the standard library alone, so nothing is installed for it. The Rust tests take the
  Python that `YAK_TEST_PYTHON` names, else the first of `python3` and `python` on the `PATH` that
  is 3.11 or later, never the `py` launcher.

`readers/` holds one folder for each runtime a reader is written for. `readers/dotnet/` holds the
.NET readers: their solution `Readers.slnx`, their shared `Directory.Build.props` and
`Directory.Packages.props`, the protocol library, each reader's project and their tests.
`readers/python/` holds the Python reader: its main file `main.py`, its package `yak_reader`, and
its tests. A reader written in another language goes in a folder of its own beside them, with its own
build and its own tests, so no reader's build reaches another's.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and
`Cargo.lock` is committed.

## The gates

Seven commands. All seven pass before a change is reviewable. The last needs the npm packages, so run
`npm ci` first; the others need none.

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/dotnet/Readers.slnx
python -m unittest discover -s readers/python/tests -t readers/python
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
npx --no-install dabay6-commit-config check
```

`dotnet test` builds the readers and leaves them under `target/readers/`, where the Rust tests
that start a reader look for them, so it runs before `cargo test`. A Rust test that needs a reader
and finds none built fails with one line naming that command; it never skips. The Python reader has
no build: its tests run from its folder, which `-t readers/python` puts on their import path, and
the Rust tests start it from there. A Rust test that finds no Python 3.11 or later fails with one
line naming it and `YAK_TEST_PYTHON`.

CI runs the first six on all five targets, each on a runner of its own operating system and
processor, and `npx --no-install dabay6-commit-config check` once, on Linux, in the
`Commit messages` job. On each target it then packs the npm packages, installs the packed files into a
new folder with no registry to reach, and runs the launcher there. The same steps run locally:

```bash
cargo build --release
node scripts/pack.mjs main
node scripts/pack.mjs platform
node scripts/packed-install.mjs
node scripts/check-floor.mjs
```

`check-floor.mjs` fails when the binary asks for a newer system than the Node yak needs: glibc
2.28 on Linux, macOS 11.0, and no separately installed C runtime on Windows.

### Lints

`Cargo.toml` turns on clippy's pedantic group and the compiler's `missing_docs`, both at `warn`,
and the lint gate's `-D warnings` fails on every warning. A warning is fixed. Where the fix would
read worse than the code it replaces, the lint is silenced on the smallest item that covers it,
with `#[expect(clippy::<lint>, reason = "<why>")]`, never with an `allow` for the whole crate. An
expectation that stops firing is a warning of its own, so none is left behind. A lint that fires on
only some targets, in code every target builds, is silenced with
`#[cfg_attr(<those targets>, expect(...))]`.

Three lints are set on their own: the compiler's `unsafe_code`, at `deny`, which fails every build and
not only the lint gate, and clippy's `unwrap_used` and
`undocumented_unsafe_blocks`, at `warn`. `clippy.toml` lets test code call `unwrap()`. Other code
returns an error where input, the file system or a caller can cause the missing value, and otherwise
calls `expect()` with a message that says why the value is always there. Code that truly needs
`unsafe` silences `unsafe_code` there, as above, and says in a `// SAFETY:` comment on each block why
it is sound.

A Rust update that brings new pedantic lints, such as Dependabot's `rust-toolchain` pull request,
fails the lint gate until it fixes them in that same pull request.

### Formatting and blame

`rustfmt.toml` sets the edition and a width of 120 columns. `.git-blame-ignore-revs` lists the
commits that only reformatted the code. GitHub's blame view skips them by itself; for a local
`git blame` to skip them too, run this once in the checkout:

```bash
git config blame.ignoreRevsFile .git-blame-ignore-revs
```

A branch begun before a reformat is rebased in three steps, not merged by hand. With `F` the
formatting commit's hash, as `.git-blame-ignore-revs` lists it:

1. `git rebase F^`, onto the commit just before the reformat, settling conflicts as usual;
2. `git rebase -X theirs F --exec "cargo fmt && git commit -a --amend --no-edit --allow-empty"`:
   each conflicting hunk keeps the branch's own side, and every replayed commit is formatted as it
   lands;
3. `git rebase main`, settling conflicts as usual.

Step 2 stops, to be settled by hand, on a conflict `-X theirs` cannot settle (a file deleted or
renamed on one side) and on a commit `cargo fmt` cannot parse; after settling it, run `cargo fmt`,
`git add` and `git rebase --continue`.

### Spelling

`npx --no-install dabay6-commit-config check` checks the spelling of every file git tracks, in American
English, and that the package's setup is as it wrote it. The rules, and the words always allowed, are the
package's: [its README](https://github.com/dabay6/commit-config#what-it-checks) says them.
`commit-config.jsonc` adds the words that belong to this repository, and names the few files left out. A new
file is checked only once `git add` has added it.

A refused word is read, then settled:

- A misspelling or a British spelling is corrected. A British spelling stays only where it is a name someone
  else controls, where the text is about the word itself, or where it quotes someone else. It is then allowed
  for that file alone, by a `cspell:ignore` comment in it, or by `britishWords` in an exception for the file
  where the file cannot hold a comment or is an approved spec or plan. `commit-config.jsonc` has no
  `britishWords` of its own outside the exceptions, though the README and the refusal suggest one: it would
  allow the word in every file and every commit message.
- A correct word that more than one file uses, or that a commit message is likely to use, goes in `words`, on
  a line of its own, in alphabetical order.
- A correct word that only one file uses, such as a made-up name in a test, goes in a `cspell:ignore`
  comment near the top of that file, or, where the file cannot hold a comment, in `words` in an exception
  for it.
- A correct word in a spec or a plan goes in `words` in the exception for `docs/plans` and `docs/specs`, unless
  the repository's own `words` holds it. Commit messages are not checked against that exception. While a spec
  or a plan is being written, yak refuses an edit to any file that is not Markdown, so the word goes in a
  `cspell:ignore` comment in the document instead.

Check a new spec or plan before asking for its approval. An approved one whose work has merged changes in
two cases only, each in an ordinary commit that changes nothing else in it: to correct the spelling alone,
when the check comes to refuse a misspelling or a British spelling, and to take out the name of a private
repository, which a description replaces. One whose work is still open needs the owner's correction
instead, which `yak work correct` asks for.

An update of the package can refuse text that passed before. The update's own pull request settles it.
Where that text is an approved document whose work is still open, the update waits until the owner's
correction has merged. A new major version also needs `npx --no-install dabay6-commit-config setup`, and the
files that writes committed in the same pull request.

## The commands

- `yak-analyzer --version` prints the version.
- `yak-analyzer interface` prints one line of JSON: the interface version, the hand-off formats
  the analyzer reads, the declaration keys it knows, the reader protocol versions it speaks, and the
  kinds of link rule it knows.
- `yak-analyzer graph` reads the project in the folder it is started in and prints what it read,
  as one JSON document: the packages, the files, each file's imports and where each leads, the
  entry points with what made each one, the files they reach, the uses of each export, and the
  notices. `yak-analyzer graph --hand-off <file>` reads the project the hand-off file names, with
  its declarations. A run that cannot go on prints one line on standard error and exits 1.
- `yak-analyzer audit` reads the project as `graph` does and prints one SARIF 2.1.0 report of seven
  kinds, the five dead-code kinds, complexity and duplication, with the notices as the run's notifications. `yak-analyzer audit
  --hand-off <file> --base <commit>` reads with the hand-off file's declarations, reads the base
  commit from git as well, and marks each finding new or unchanged. `--path <path>` keeps the
  findings in that file or under that folder, and `--rule <rule>` the findings of that rule. A command
  line it refuses exits 2.
- `yak-analyzer complexity` reads the project as `audit` does and prints one JSON document: the
  limits the declarations give `cyclomaticLimit` and `cognitiveLimit`, each function over a limit
  with its scores, the measures it is over and the fingerprint of its finding, and the notices.
  `yak-analyzer complexity --hand-off <file> --all` reads with the hand-off file's declarations
  and lists every function; `--path <path>` keeps the functions in that file or under that folder. A
  command line it refuses exits 2. yak never runs it: it is for a person or an agent, and the server's
  `complexity` tool answers the same document.
- `yak-analyzer duplication` reads the project as `audit` does and prints one JSON document: the
  settings the declarations give duplication, each group of copies with its kind, its size, its copies
  and the fingerprint of its finding, and the notices.
  `yak-analyzer duplication --hand-off <file> --all` reads with the hand-off file's declarations and
  lists the groups a person accepted too; `--path <path>` keeps the groups with a copy in that file or
  under that folder, and with `--start-line <line>`, `--end-line <line>` or both, a copy in that file
  whose lines overlap the range. A command line it refuses exits 2. yak never runs it: it is for a
  person or an agent, and the server's `duplicates` tool answers the same document.
- `yak-analyzer entry-points` reads only what the entry points need, parsing no script, so a script
  that does not parse does not stop it and gives no notice, and prints one JSON document: the entry
  points, each with every source that made it one, as `graph` prints them, the packages whose entry
  points could not all be found, and the notices. `--hand-off <file>` reads with the hand-off
  file's declarations, and `--path <path>` keeps the entry points in that file or under that folder. A
  command line it refuses exits 2. The server's `entry_points` tool answers the same document.
- `yak-analyzer explain-export --path <path> --name <name>` reads the project as `audit` does and
  prints one JSON document: the export of that name the file declares, with its kind, its line,
  whether it is used, whether its own file refers to it and its dead-code finding; every use of the
  name, as `graph` prints a use; whether the file is an entry point and whether the entry points reach
  it; when nothing uses it, the files whose imports cannot be followed; and the notices.
  `yak-analyzer explain-file --path <path>` prints a file's place in the import graph: its kind,
  package and marks, whether it is an entry point and whether it is reached, the files that import it,
  its imports with where each leads, its exports with whether each is used, and its dead-code findings.
  `yak-analyzer import-path --from <path> --to <path>` prints the shortest chain of imports from the
  first file to the second, counting every import that leads to a file. Each takes `--hand-off
  <file>`, stops on a file the checkout does not hold or a name the file does not export, and exits 2
  on a command line it refuses. The server's `explain_export`, `explain_file` and `import_path` tools
  answer the same documents.
- `yak-analyzer serve` starts an MCP server over standard input and output, for an agent, with the
  tools `audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file`,
  `import_path` and `explain`. Each tool but `explain` answers its command's
  document, compact, about the server's checkout or another checkout of the repository named by its
  `checkout` argument, with the checkout and the root's place in it, and cuts a long answer, saying
  what it left out and how to narrow the question. `yak-analyzer serve --hand-off <file>` reads with
  the hand-off file's declarations, afresh at each call. It ends with exit 0 when its standard input
  closes. `explain` has no command: it takes 1 to 20 `questions` about one checkout, each with an `ask`
  of `explain_export`, `explain_file` or `import_path` and that tool's own arguments, and answers them
  all from one reading, in the order asked. Each question has an `answer`, which is that tool's
  document without the fields that stand once at the top, or an `error` of its own.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json] [--direct]`
  reads every project of the store a format 2 hand-off file describes, with the built-in reader and
  the reader programs the file names, links them with the rules it carries, and prints what changing
  the file, or the symbol in it, affects: each place once, with the chain that reaches it, and the
  call sites that may reach it, to check by hand. It also prints what it could not see: each
  project's folder, commit and changes not committed, its files not read with why and the fix, the
  files that did not parse, the names not resolved, and the call ends that matched nothing. It
  prints text for a person, or with `--json` one JSON document for yak. An answer is cut at 500
  places, keeping those nearest the change; with `--direct` it lists every direct use of the change
  instead, the places an edit such as a rename must change, and nothing further away, uncut. A question
  the store cannot
  answer, such as a path no project holds, stops the run with one line and exit 1; a command line it
  refuses exits 2.
- `yak-analyzer links --hand-off <file>` reads the store as `impact` does and prints one JSON
  document: every link end, every link with its state, and every end that matched nothing. It is the
  builder's, the tests' and a person's view of what the rules made, as `graph` is of a reading, and
  is outside the interface version.

Interface version 1 covers what yak relies on, fixed when the analyzer's stage 2 ended on
2026-11-17: the hand-off format the analyzer reads; the declaration keys and their shapes,
`entries`, `data`, `generated`, `internal`, `cyclomaticLimit`, `cognitiveLimit`,
`duplicationMinimum`, `configEntries`, `scriptCommands` and `commandFiles`; the rule names `audit`
reports, `unused-file`, `unused-export`, `unused-type`, `unresolved-import`,
`circular-dependency` and `complexity`; the fingerprint scheme it marks each finding with,
`yakAnalyzer/v1`; `audit`'s options; and what `interface` prints. A change that breaks any of them
raises the interface version, which `interface` prints and yak checks before it runs the analyzer.
A change that only adds, such as a new rule name, does not raise it.

The MCP server adds to interface version 1 and breaks nothing in it: the command `serve`; its tools'
names, `audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file` and
`import_path`, and their arguments' names and meanings; and the names and options of the commands
`complexity`, `duplication`, `entry-points`, `explain-export`, `explain-file` and `import-path`, and of
`audit`'s `--path` and `--rule`. From the release that brings them they are fixed, and a change that
breaks them raises the interface version. The documents the tools answer, and the documents
`complexity`, `duplication`, `entry-points`, `explain-export`, `explain-file` and `import-path` print,
are not part of the interface version: an agent
or a person reads them, and yak parses none. A field may be added at any time, and a field removed or
renamed is said in the release's notes. The `audit` tool's report is `audit`'s report, which interface
version 1 already covers.

The server's eighth tool, `explain`, is a draft, outside interface version 1: its name, its arguments,
the fields of a question and the values of `ask` may change in any release, whose notes say so. The
draft ends by a change of its own, once the calls agents make after the swap have been counted.

A `complexity` finding carries its function's scores in its property bag, `complexity`:
`function`, `cyclomatic`, `cognitive`, `cyclomaticLimit`, `cognitiveLimit` and `over`, and with a
base `base`. Interface version 1 covers those names and meanings, since the engine will read them,
and the rules that name a function in the finding's fingerprint, its name path, as part of the
scheme. Both are a draft until the swap, the pack release that replaces fallow with the analyzer in
yak: nothing yak runs reads them before then, so changing them raises nothing. From the swap they
are fixed, and a change that breaks them raises the interface version.

Duplication adds to interface version 1 and breaks nothing in it: the rule name `duplication`; the
unit of `duplicationMinimum`, tokens, which no pack declared before; the keys
`duplicationMinimumLines`, `duplicationCopies`, `duplicationIgnore`, `duplicationTestCallees` and
`duplicationAccepted`; and a `duplication` finding's property bag, `duplication`: `tokens`, `lines`,
`kind`, `length` and `copies`, each copy's `path`, `startLine` and `endLine`, in the order of the
finding's locations. A copy is a run of statements, a run of pieces, an object literal's properties
or a JSX element's children, a run of markup in a Vue component's template, or a run of CSS rules,
in a stylesheet or a Vue component's plain-CSS style block, and `kind` says which: `statements`,
`properties`, `children`, `markup` or `rules`, a set a later release may add words to; `length`
counts the statements, pieces, markup items or rules in each copy.
`duplicationIgnore` loosens runs of statements only.
The property bag's names, and the form of a run that a group's fingerprint is made from, which is part
of the fingerprint scheme, are a draft until the swap: from then, a change that breaks either raises
the interface version, and a change to the form stops every accepted group and recorded reason from
matching.

Ignoring files adds to interface version 1 and breaks nothing in it: the key `unreported`, a list of
globs that only a project states, whose files are read like any other but in which no finding is
reported; and the list of declaration keys `interface` prints, from which yak can tell that a
project states a key newer than the analyzer its pack pins. `audit`, `complexity` and `duplication`
say in notices of the kind `findings-unreported` how many findings each glob left out; a notice's
kind is not part of the interface. The analyzer release that knows a new key comes before any
project writes it, and the pack pins that release first.

A store adds to interface version 1 and breaks nothing in it: hand-off format 2, which describes
a store's projects, its reader programs and the link rules each project's packs state; the reader
protocol, version 1; the rule kinds `httpRoute`, `httpCall`, `dispatch` and `procedure`; and the
`impact` command and its options. `interface` lists the hand-off formats, 1 and 2, the reader
protocol versions and the rule kinds, from which yak can tell what the analyzer its pack pins takes.
`impact`'s JSON document is part of the interface from the release that yak first reads it in;
until then it is a draft, and changing it raises nothing. The commands that read a checkout refuse
a store's file, and `impact` and `links` refuse a checkout's.

The npm package states the interface version too, as `yakAnalyzer.interfaceVersion` in its
`package.json`, so that yakshaver can read a release's version from the registry without running it:
`npm view @dabay6/yak-analyzer@<version> yakAnalyzer.interfaceVersion`. A change that raises the version
changes both places, which a test compares. The field keeps its name and place in every later interface
version, since a reader looks there to learn the version.

What `graph` prints is the builder's and the tests' view of a reading, not part of the interface
version; its form may change. When it does, the fixtures' written-down output changes in the same
change, and none of the facts they hold: each file, and each import's outcome.

## Fixtures

The tests in `tests/` run the built binary on made-up projects, one small project for each
pattern a real repository wires imports with. A test writes its project into a temporary folder,
makes it a git repository of its own there, with the tracked, untracked and ignored files it
needs, runs `graph` on it, and compares what is printed with what it expects, written in the
test. `tests/common/project.rs` holds the helpers: `Project::new`, `write`, `commit`, `git`,
`hand_off`, `graph` and `run`. Git and the binary run with the machine's and the user's own git
settings shut out, so a result does not depend on the machine.

Cargo finds each `tests/<name>.rs` by itself, so a new file needs no entry in `Cargo.toml`. Its name
has no second dot, since Cargo cannot build `tests/<name>.test.rs` without one. One file's tests run
with its name:

```bash
cargo test --release --locked --test resolve
```

## Releasing

A release is two acts of the owner's: merging a release pull request, and approving the
publishing job. Nothing else publishes. release-please keeps one release pull request open for
each package with something to release, the analyzer's and each reader's, up to date from the
commits on `main`; each holds its package's next version, written into every file that carries
it, and its notes. Merging one releases that package alone. Each merge is its own commit and its own run on
`main`, whose publishing job publishes only the releases tagged on that commit, so each release
waits for its own approval.

1. Read npm's page on trusted publishers again (docs.npmjs.com/trusted-publishers), and its page
   on access tokens. If a rule has changed so that the steps below no longer work, stop: the work
   item that makes the release amends the spec first. One change is already announced: npm stops
   publishing with an access token in January 2027, and from then the rescue below needs another
   way.
2. Merge the release pull request. On `main`, release-please makes the tag and the GitHub
   release, and another job takes the files the pull request's run built and tested, once it is
   sure that run built exactly what was merged; nothing is built again. The publishing job then
   waits for the owner's approval, within a few minutes of the merge.
3. While it waits, set up trusted publishing on npmjs.com for each package that has not yet been
   published that way; the notes of earlier releases say which have. A setup npm has voided is
   deleted first. Each setup names the repository `dabay6/yak-analyzer`, the workflow file
   `ci.yml` and the environment `npm`, and allows direct publishing. Read each setting back on
   all six packages.
4. Approve the publishing job. It publishes the platform packages first and the main package
   last, and adds a line to the release's notes saying which packages it published, whether a
   token was stored, and which run built them, since npm's provenance names the run on `main`. Five more jobs then install the published packages from npmjs.com, one on
   each target, and check their provenance.

A reminder shows when a Claude Code session is started or resumed here while a release waits for the
approval. `.claude/settings.json` runs it, and it asks GitHub with `gh`.

A package's setup stands once that package has been published by trusted publishing. A package
that is new, a later platform's for one, cannot start this way, since a setup needs a package
that exists: it is first published with a token, as the first six were.

### The readers' releases

The C# and SQL readers are released on their own, apart from the analyzer and from each other, as
the npm packages `@dabay6/yak-reader-csharp` and `@dabay6/yak-reader-sql`. Each holds the reader's
framework-dependent build, which runs on the .NET runtime of any platform, started as
`dotnet <package>/reader/<assembly>.dll`. Each reader's folder, `readers/dotnet/CSharp` and
`readers/dotnet/Sql`, is a release component of its own: release-please gives it its own version,
written into its project file and its package under `npm/readers/`, its own notes, its own
release pull request, and its own tag, `yak-reader-csharp-v0.1.0` for one. The analyzer's release leaves out
`readers/` and `npm/readers/`, so a reader's release never moves the analyzer's version.

The Python reader is released the same way, as `@dabay6/yak-reader-python`, from its folder
`readers/python`, a release component of its own whose first tag is `yak-reader-python-v0.1.0`. Its
package holds the reader's Python files, started as
`python -I -S -B -X utf8 <package>/reader/main.py`. release-please writes its version into
`yak_reader/__init__.py`, on the line it marks, and into its package. It is built from its folder
alone, so only a commit that changes its package under `npm/readers/` also has to touch its folder.

release-please releases a reader only for the commits that touch its folder. A commit that changes
what a reader is built from, the protocol library in `readers/dotnet/Protocol`, the readers' shared
`Directory.Build.props` and `Directory.Packages.props`, or the reader's package under
`npm/readers/`, touches the reader's folder too, such as a line in its `README.md` on what the
change brings. A pull request with a commit that does not is stopped by the job that packs the
readers.

A reader's release is made as the analyzer's is: the merge of its release pull request and the
approval of the publishing job, which publishes each release whose tag is on the merged commit,
and nothing else. Five jobs then install each reader published, start it with the .NET runtime, or
with Python for the Python reader, and read its `hello` back. A reader's first release is the first publish of a new package, so it is made
with a token, before npm stops publishing with tokens in January 2027: make an access token that can
publish to `@dabay6`, with "Read and write (publish and stage)" chosen under "Packages and scopes",
not "Read and write (stage only)", which cannot publish a new package, with "Bypass 2FA" chosen
and a life of days, and store it as the secret
`NPM_TOKEN` of the environment `npm` before approving the job. Afterwards delete the token, on
GitHub and on npmjs.com, set up trusted publishing for the new package as step 3 says, and set it
to refuse tokens.

### When a release fails

- **The pull request's files cannot be taken.** The job "Take the pull request's files" fails, saying
  why, and nothing is published. When it says GitHub did not answer, run the job again. When no run
  passed, or files have expired or are missing, run every job of the pull request's run again, not
  only the failed ones, which would make no new files for the jobs that passed; then run the failed
  job on `main` again. GitHub allows this for 30 days after the run first started. When that is not
  possible, or the run built something other than what was merged, edit the GitHub release to say
  the version was not published to npm: the next version carries its changes. When the merge
  released nothing there is nothing to edit, and the next push to `main` runs the job afresh.
- **An approval was forgotten.** Approve it late. When a newer version of the same package is out or
  about to be, reject it instead, and edit the GitHub release to say the version was not published
  to npm: the newer one carries its changes. A reader's skipped version is made up for only by that
  reader's own next version, never by the analyzer's. GitHub fails a run that has waited 30 days.
- **The publishing job fails part of the way.** Run it again: it skips what is on npmjs.com and
  publishes the rest. It never publishes the main package before all five platform packages are
  there: it waits up to 20 minutes for npmjs.com to show all five, and its log names the ones still
  missing, so a job that runs long there is waiting, not stuck. Run again soon after, it may be
  refused by npm as already published for a package the failed run published, while npmjs.com
  catches up: run it again some minutes later.
- **Trusted publishing fails.** A wrong setting on npmjs.com is put right and the job run again.
  When that does not cure it: let the packages still unpublished accept tokens again, make an
  access token that can publish to `@dabay6`, with "Read and write (publish and stage)" chosen
  under "Packages and scopes", "Bypass 2FA" chosen and a life of days, store it as the secret
  `NPM_TOKEN` of the environment `npm`, and run the job again. If npm still does
  not fall back to the token, delete the setup of those packages and run the job once more.
  Afterwards delete the token, on GitHub and on npmjs.com, and set the packages to refuse tokens
  again. Those packages were not published by trusted publishing, so step 3 is done for them
  again at the next release.
- **A `Published` job runs long.** The check waits up to 15 minutes for npmjs.com to serve a new
  version or a new package, to its install and again to the read of its provenance, so a job that
  runs long after a release is waiting, not stuck. When it still fails after the wait, or GitHub
  stops it at its time limit of 40 minutes, run the failed `Published` jobs again later.
- **A published package cannot be installed.** One of the five check jobs fails. Mark that
  version deprecated on npmjs.com with a line saying why, and fix it in the next version.
- **A merged release pull request is not tagged.** The job "No merged release pull request left
  untagged" fails on every push to `main` while one is, naming it. When that run's release-please
  job failed, run it again: it tags the pull request as usual. When it passed, release-please will
  not tag it, and the owner does it by hand with `gh`, as an administrator, whom the rule on the
  release tags lets through:
  1. Make the tag and the GitHub release together on the pull request's merge commit, with that
     version's section of the package's `CHANGELOG.md` in a file as the notes:
     `gh release create <tag> --target <merge commit> --title <title> --notes-file <file>`. The
     tag and title are release-please's: `v0.18.1` for both, for the analyzer; the tag
     `yak-reader-csharp-v0.2.0` with the title `yak-reader-csharp: v0.2.0`, for a reader.
  2. Relabel the pull request, so release-please stops aborting:
     `gh pr edit <number> --remove-label "autorelease: pending" --add-label "autorelease: tagged"`.
  3. Run every job of the merge commit's CI run again. It publishes the version after the usual
     approval, and its release-please job opens the next release pull request.

  Then find why release-please left it untagged before the next release, since the next release
  pull request may meet the same cause.
## Commits and pull requests

- Commits follow [Conventional Commits](https://www.conventionalcommits.org/):
  `type(scope): description`, in the imperative, with no trailing period. The `commit-msg` hook checks
  each message as it is written, and the `Commit messages` job checks each commit a pull request brings.
  The types, the limits and what is not checked are in
  [the package's README](https://github.com/dabay6/commit-config#a-commit-message), and change there.
- The `pre-commit` hook checks the spelling of the files in each commit.
- release-please writes the notes from the types: `feat`, `fix`, `perf`, `revert` and `deps` are
  listed, and the rest, `wip` among them, are not. A feature committed as `wip` is left out of the
  notes.
- To check a branch's commits before pushing, run
  `npx --no-install dabay6-commit-config check --from origin/main --to HEAD`. The README says
  [how to fix a refused message](https://github.com/dabay6/commit-config#fixing-a-refused-message), one
  already pushed too. What to do with a refused word is under [Spelling](#spelling); a word added to
  `commit-config.jsonc` goes in the same pull request.
- Work reaches `main` through a pull request, from a topic branch.
- Pull requests are merged with a merge commit or a rebase, never a squash, so each commit's type
  stays visible to the release tooling.

## License

By contributing you agree that your contribution is licensed under the [MIT license](LICENSE).
