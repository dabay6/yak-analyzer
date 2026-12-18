<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo/yak-mark-dark.svg">
    <img src="docs/brand/logo/yak-mark-light.svg" alt="yak-analyzer logo: a yak's head with a magnifying glass over its face" width="160">
  </picture>
</p>

# yak-analyzer

A static analyzer for TypeScript and JavaScript, and through reader programs for other
languages, built for [yakshaver](https://github.com/dabay6/yakshaver). It is being written to take the place of the
third-party analyzer yakshaver wraps today, so that yakshaver depends on an interface it designs.

## Status

The first release, 0.1.0, is a walking skeleton: a binary that answers its version, built and
tested on five targets and published to npm with provenance.

The code since then reads a project and reports what it finds. It lists the files git lists,
reads the packages and the tsconfig files, finds every import of the scripts, Vue components, MDX
documents and HTML pages, and works out where each import leads, with build output mapped back to
its source. `yak-analyzer audit` reports the five dead-code kinds, from the entry points the
project's files and the hand-off file name: unused files, unused exports and unused types,
unresolved imports, and circular dependencies, as one SARIF 2.1.0 report. With `--base <commit>`
it reads that commit from git as well, and marks each finding new or unchanged.
`yak-analyzer graph` prints what it read, as JSON, and `yak-analyzer interface` prints the
interface version and the hand-off formats it reads.

It also reads a store: the projects yakshaver registers, each in its own repository, in C#, SQL
and Python as well as TypeScript and JavaScript. `yak-analyzer impact` says what changing a file or a
symbol affects across them, through uses, HTTP routes and calls, dispatched messages, stored
procedures and packages, and says what it could not see; `yak-analyzer links` prints how the
projects link.

## Install

yakshaver will install the analyzer by itself, at one pinned version, once its content pack
declares it. To try the released binary by hand:

```bash
npm install @dabay6/yak-analyzer
npx yak-analyzer --version
```

It needs Node 22.18 or later, and there is a binary for Windows on x64, macOS on arm64 and x64,
and Linux with glibc on x64 and arm64. No package runs a script when it is installed.

It reads a checkout's files itself, as git would list them, and what git ignores, so a command
that reads only the working tree (`graph`, `entry-points`, `complexity`, `duplication`, the
`explain` commands and the MCP tools that answer them) starts no git and needs none.

Reading a commit, as an audit reads its base, needs `git` 2.15 or later on the `PATH`, and it
stops with one line naming both versions when the git it finds is older. An audit with `--base`
in a partial clone needs git 2.44 or later, the first that reads a commit's files without
fetching what the clone left out.

A repository it cannot be sure it reads as git would (a split or sparse index, an index that
fails its checksum, a format it does not know, a sparse checkout where something is on disk at a
path it left out) is read through git as before, with a `read-through-git` notice saying why, and
with git's needs above. `YAK_ANALYZER_READ_THROUGH_GIT=1`
makes every run read through git. One known limit: the system settings file is read only where
`GIT_CONFIG_SYSTEM` names it, or at `/etc/gitconfig` on Linux and macOS, so a `core.excludesFile`
set only in git for Windows' or Homebrew's own system file is not seen. Name that file in
`GIT_CONFIG_SYSTEM`, or read through git.

If your own npm settings map the `@dabay6` scope to another registry, npm looks for the package
there and does not find it. Remove that setting first:

```bash
npm config delete @dabay6:registry --location=user
```

## What it will do

It reports seven kinds of finding, each marked new on a branch or inherited from the branch's
base:

- unused files, unused exports and unused types
- unresolved imports
- circular dependencies
- functions over a complexity limit
- duplicated code

yakshaver runs it in two places: once over a whole branch before work is handed over for
validation, and in the background after each edit. It also serves its findings to an agent over
the Model Context Protocol (MCP).

## How it is designed

- **Rust, on the oxc libraries** (parser, semantic analysis, module resolver), each pinned to an
  exact version.
- **Entry points are data.** What a tool starts (a test runner's files, a bundler's entries, a
  configuration file found by name) is declared in yakshaver's content packs, and what one project
  wires by hand is declared by that project. yakshaver hands both to the analyzer in a hand-off
  file on every run. The analyzer holds no list of tools and has no plugin registry.
- **No configuration file in a project,** and no setting a person edits by hand.
- **The same findings everywhere.** Results do not depend on whether dependencies are installed,
  the project is built, or a cache is warm.
- **It only reads.** It never runs a project's code, writes nothing inside a checkout, and uses
  no network. The programs it may start are `git` and the reader programs a store's hand-off file
  names. A reader it starts is trusted not to run the project's code or use the network: the C#,
  SQL and Python readers in `readers/` are tested for it. Since it starts the programs the hand-off
  file names, the file is trusted as yakshaver's tool installs are.
- **SARIF 2.1.0** is its report format.
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript,** and for duplication Vue template markup and plain CSS too: Vue
  components' templates, stylesheets, and Vue components' plain-CSS style blocks. It reads syntax,
  scopes and imports; it is not type-aware. Other languages come through readers: a reader program,
  such as the C#, SQL and Python readers in `readers/`, reads its own language's files and hands
  the facts over a protocol of their own.

## What it will not do

- Fix code.
- Report unused class members, unused or unlisted dependencies, duplicate exports, or
  architecture boundaries.

## Where the design lives

The spec is `docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the yakshaver
repository, which is not public yet. Until it is, this README is the public summary of it.

## License

[MIT](LICENSE). The logo and the other images in `docs/brand/` are not covered by it: the terms
for them are in [docs/brand/NOTICE.md](docs/brand/NOTICE.md).
