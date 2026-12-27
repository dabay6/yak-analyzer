# entry_points at fallow's time: cut its reading, read the working tree without git

**Status:** draft.

**Work item:** `2026-12-12-mcp-entry-points-resident-cache`. It answers no issue. The item was opened
under the title "Resident cache for the MCP server's entry_points tool"; the brainstorm moved it away
from a cache, and work items cannot yet be retitled, so this spec's title names the real scope.

**Amends:**

- `docs/specs/2026-11-11-reading-a-project-design.md` (**the reading spec**), its section "The file
  list": LIST-2's "the analyzer asks git for the list", LIST-4's "asks git the same question about
  that one path", LIST-5's "with git's own answer" and LIST-11's "git is asked". What git would answer
  stays the rule; who answers it changes (WT-1 to WT-7). RUN-6 and RUN-6a stand: git is still the one
  program the analyzer starts, now only for a commit and for the fallback (WT-8), and the in-process
  reader keeps RUN-6a's pinned settings (WT-4).
- `docs/specs/2026-12-12-mcp-server-design.md` (**the MCP server spec**): CHK-2's "`git worktree list
  --porcelain`, run in the server's checkout at that call" and CHK-4's "in the form `git worktree list`
  prints it": the same list and the same form, read without starting git (WHERE-1). PACE-4's resident
  cache for `entry_points` is not built; this work takes its place (BAR-3).

**Builds on:** the MCP server item's work, merged into `main` by pull requests #100 and #101.
`entry_points`, the checkout check and the MCP server spec are on `main`, and this item's branch is
based on `main` after those merges, so the first pull request is built from `main`. Every source
file and symbol this spec names is cited as it stands on `feat/mcp-server` at `822c898`; of those
files only `src/serve/tools.rs` changed before the merge, gaining the explain tools, which this spec
does not touch: among them `src/entry_points.rs`,
`src/serve/checkout.rs`, `reading::read_as` with its `Mode::Checkout` and `Mode::Store`
(`src/scripts.rs`), `git::default_base`, `git::state`, `src/store_reading.rs` and
`src/readers/run.rs`. **The yak-graph store** is the reading of every project of a store's hand-off
file for yak's code graph (`src/store_reading.rs`, the `links` and `impact` commands; this repository's
`docs/specs/2026-11-30-yak-graph-first-slice-design.md` on that branch).

**Names used below.** The analyzer's commands are `audit`, `complexity`, `duplication`, `graph` and
`entry-points`; the MCP server's tools are `audit`, `complexity`, `duplicates`, `entry_points` and
**the explain tools**, `explain_export`, `explain_file` and `import_path` (MCP server spec TOOL-1 to
TOOL-8). **The MCP server item's report folder** is
`<git common dir>/yak-reports/2026-12-12-mcp-server/`, where `<git common dir>` is what `git rev-parse
--path-format=absolute --git-common-dir` prints; it lives on each of the owner's machines and is never
committed. Its `pace/judged-pace.md` (Linux) and `pace/judged-pace-windows.md` (Windows) hold the
times quoted here, the six roots and the commits they were pinned at. **gix** is gitoxide, a reading of git's repositories written in Rust (the `gix` crate).
**The marks** are the files the hand-off file's declarations mark as data, generated or unreported
(`src/marks.rs`). **The hand-off file** is the JSON file yak writes for each run, naming the root and
the declarations (reading spec, "The hand-off file"). **The letters** `S` and `R` are what `git
ls-files -t` prints for a skip-worktree entry and a deleted one. **The five targets** are the
platforms CI builds and tests on: Windows on x64, macOS on arm64 and x64, and Linux with glibc on
x64 and arm64. **Reading a base** is how `audit --base` reads the files git stores at a commit
(`Tree::base` in `src/tree.rs`). **The judged list** is the
file of times and judgments a measuring run writes in an item's report folder (MCP server spec
FLOOR-5); this item's is `judged-pace.md` in its own report folder (BAR-5).

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository (**the design spec**). It covers no new design requirement: it keeps AN-4
(what is read) and AN-6 (git is the one program the analyzer may start, to read) as they are, and it
leaves CACHE-1 to CACHE-4 unbuilt.

How to read the marks: a choice the owner made says so; every other choice is the **session's call**,
made by the Claude session that wrote this spec, and the owner rules on it by approving the spec.
**The playback** is the summary of the work the owner confirmed in the brainstorm. **The spike** is a
throwaway program the brainstorm used to time three ways of listing a checkout; nothing of it is kept.
The record behind both is printed by `yak work brainstorm-show --item
2026-12-12-mcp-entry-points-resident-cache`. **The builder** is whoever plans and carries out this
spec.

## Intent

The MCP server item timed each of its tools against fallow's matching tool (MCP server spec PACE-1 to
PACE-3). `entry_points` missed on every root on both machines: 4 to 10 times slower than fallow's
`project_info` (with `entry_points: true`) on Windows, 2.5 to 6 times on Linux. On yakshaver on
Windows it took 2.59 s for the first call and 2.34 s warm, against fallow's 0.48 s and 0.44 s; on the
smaller roots fallow answers in 0.11 s to 0.18 s. A run of fallow with its cache off was just as fast:
fallow wins by doing less, not by caching. The owner's reason for the work: yak-analyzer is at times
many times slower than fallow on the same question, and fallow is the floor.

Where the time goes, measured on Windows on yakshaver (the MCP server item's report folder,
`pace/judged-pace-windows.md`):

- **Reading it does not need.** `entry_points` (`src/entry_points.rs`) runs
  the whole reading `audit` runs (`reading::read`) and keeps only the entry points. Parsing every
  script, resolving every import and finding every use cost about 1.6 s of the 2.4 s. The answer
  needs only the files, the packages, the tsconfig files, the HTML pages and the entries stage
  (`src/entries.rs`, `find`): an HTML page's `<script src>` is the only import an entry comes from.
- **Starting git.** On Windows, starting git costs about 0.15 s before it does anything (`git
  --version`: 146 ms to 153 ms). The file listing (`src/files.rs`, `list`) runs `git ls-files -z -t
  --stage --cached --others --exclude-standard --deleted`, which took 0.47 s to 0.74 s on yakshaver
  when the owner ran that exact line by hand, and 0.47 s as the analyzer's `files` stage. (The spike's
  git column below is lower because it ran a narrower line, `git ls-files -z --cached --others
  --exclude-standard`, on a later, warmer checkout; the comparisons in this spec use the analyzer's
  own 0.47 s.)
  Each MCP tool call also starts git three times before reading, to find which checkout it is about
  (`src/serve/checkout.rs`, `asked`: `rev-parse --show-prefix`, `rev-parse --show-toplevel`,
  `worktree list --porcelain`), about 0.45 s together. The resolver and the tsconfig reader start it
  again to ask whether a path is ignored (`git check-ignore`). Each start alone is more than fallow's
  whole answer on the smaller roots.

Fallow lists files without git: a parallel walk with the `ignore` crate (fallow's
`crates/core/src/discover/walk.rs`, `build_parallel`). The spike listed yakshaver and yak-analyzer
three ways and compared each with git's list:

| Checkout, machine | `git ls-files` | git's index read in-process + gix's walk | git's index read in-process + a parallel `ignore` walk |
|---|---|---|---|
| yakshaver, Linux | 11 ms to 13 ms | 9 ms | 7 ms |
| yakshaver, Windows | 185 ms to 234 ms | 79 ms to 93 ms | 27 ms to 35 ms |
| yak-analyzer, Windows | 107 ms to 118 ms | 18 ms to 26 ms | 15 ms to 17 ms |

Both in-process lists matched git's path for path on every checkout (4,433 and 347 paths on Windows,
none missing, none extra). The spike compared paths only, not modes, links, submodules or missing
files; SAME-1 to SAME-4 compare everything.

So the work is two things (the playback, owner): `entry_points` reads only what it needs, and the
working tree is read without starting git: the listing, the questions about ignored paths, and the
MCP tool call's checkout check. Every command gets the faster reading, since the listing is shared
(owner).

## Goals, non-goals and anti-goals

**Goals:**

- `entry_points`, through the MCP server, within 10% of fallow's `project_info` time on every root
  measured, on both machines, for the first call and for warm calls (owner; BAR-1, BAR-2). Faster is
  welcome, not required.
- One shared, in-process reading of the working tree, used by every command that reads one (owner).
- The same file list and the same answers about ignored paths as git gives, on every repository the
  in-process reader reads (owner).

**Non-goals:**

- No resident cache; design CACHE-1 to CACHE-4 stay unbuilt (session's call: the spike puts the
  listing well under the bar without one).
- No cut to the reading of any other command or tool: `audit`, `complexity`, `duplication` and
  `graph`, the tools `duplicates` and the explain tools, and the yak-graph store. They
  get the faster listing and nothing else (the playback, owner).
- No change to reading a commit: reading a base for `--base`, renames and the yak-graph
  store's state stay on git (owner).
- No promise that the analyzer works without git. git stays a need of the binary at run time for a
  commit and for the fallback (reading spec DEP-2, narrowed by WT-11).

**Anti-goals,** failures even if it technically works:

- A file list or an ignore answer that differs from git's, even once: an ignore pattern, a disk that
  ignores letter case, a submodule, a nested repository (the playback, owner).
- Any command's output changing, other than the notices this spec names (CUT-3, WT-3b, WT-8, WT-9) and a run that
  no longer stops for a missing or old git when it needs none (WT-11).
- A fallback to git that happens without saying so (owner; WT-8).
- Another command, `audit` above all, getting slower.

## Requirements

### Cutting entry_points' reading

- **CUT-1** `entry_points`, the MCP tool and the `entry-points` command alike (both go through
  `entry_points::document`), reads only: the hand-off file and the root; the file list; the marks
  (data, generated, unreported), which feed the packages, the tsconfig files and the unreported
  entries; the `package.json` and tsconfig files; the HTML pages, and where each page's `<script
  src>` leads; the resolver, built as today (`Resolver::new`), which the entries stage asks for
  packages' targets as well as for the pages' imports; the entries stage with everything it reads
  itself, the configuration files and command files the declarations name (`configEntries`,
  `commandFiles`) among them; and the unreported entries. It does not parse scripts, Vue
  components or MDX documents, read stylesheets, resolve any import other than a page's, or find
  uses (the playback, owner; session's call to keep the marks).
- **CUT-2** Its `entries` and `entryFaults` are the same as today's on every project, the hand-off
  file's declarations included: no entry comes from a script's content.
- **CUT-3** A tracked script that does not parse no longer stops `entry_points`, and the notices that
  only the stages it skips give leave its output: for scripts, Vue components and MDX documents,
  `file-gone`, `untracked-file-skipped`, the skip notice of a tracked file that does not parse at a
  base (`Notice::skipped`), `vue-block-not-read` and `mdx-line-not-read`; and for stylesheets and style
  blocks, `duplication-block-not-read`. A `file-gone` for an HTML page stays, since pages are still
  read. `audit` keeps reporting them (owner). The notices of the stages it still runs
  stay, word for word. Beside the changes every command shares (WT-8, WT-9, WT-11), this is the one
  change to its output.
- **CUT-4** The cut is a third way of reading beside the two that exist (`Mode::Checkout` and
  `Mode::Store` in `src/scripts.rs`, both driven by `reading::read_as`), so the order of the stages
  stays written in one place (session's call).
- **CUT-5** A fixture holds a tracked script that does not parse beside an HTML page with a `<script
  src>`: `entry-points` lists the page's entries and does not stop, while `graph` and `audit` still
  stop on the script. It shows CUT-1's "reads only" where it matters: the cut does not parse.

### Reading the working tree without git

- **WT-1** The file list of the working tree comes from git's index, read in-process, and a parallel
  walk of the root, with no git process. It is the same list as today's: the same files, each with
  whether it is tracked, the same folders of nested repositories, submodules and other worktrees
  (LIST-3), the same symbolic links, and the same notices, apart from WT-9 (owner).
- **WT-2** The tracked files are the index's entries under the root. An entry recorded as a symbolic
  link (mode `120000`) is a link and one recorded as a submodule (`160000`) is a folder never
  entered, whatever the disk holds (LIST-3). An entry marked skip-worktree (sparse checkout), and one
  whose path is not on disk, is missing and is not in the list, as git's `S` and `R` letters make it
  today.
- **WT-3** The untracked files are the files under the root that git's ignore rules do not ignore,
  and nothing else decides. The rules, for gix's walk and for the reserve alike: every `.gitignore`
  from the top of the work tree down to each folder, above the root included when the root is a
  sub-folder; the `info/exclude` file of the repository's common folder (`.git/info/exclude` in the
  main checkout, the main checkout's in a linked worktree); and the file `core.excludesFile` names,
  or git's default for it, `$XDG_CONFIG_HOME/git/ignore` (or `~/.config/git/ignore`). A
  `.gitignore` that is tracked but marked skip-worktree, and so not on disk, is read from the index,
  as git reads it. The home folder behind `~` is found as git finds it: `HOME`, and on Windows,
  where `HOME` is unset, `HOMEDRIVE` with `HOMEPATH`, then `USERPROFILE`. `.ignore`,
  `.rgignore` and any rule of a walker's own are never applied. A folder git would not enter is not
  entered: an ignored folder, `.git`, and a folder that holds a `.git` of its own, which is recorded
  as a nested repository. A tracked file is never also listed as untracked, whatever the rules say of
  it. A symbolic link found by the walk is recorded as one and not followed (LIST-3).
- **WT-3a** The walk is gix's (`gix::dirwalk`) (session's call, from the spec review: fidelity to git
  is the anti-goal, and gix's walk is inside the bar in the spike, 79 ms to 93 ms on yakshaver on
  Windows against fallow's warm 0.44 s). That gix gives git's answer is an assumption, not a given:
  gix is written to match git and aims to, and the spike found its list path-for-path equal to
  git's on two checkouts, but nothing proves it in every corner. SAME-1 to SAME-3 are what hold it,
  and a corner they find different is fixed, or else read through git by a WT-8 reason added for it. A parallel walk with the `ignore` crate, given the same rules alone, is the reserve, taken
  only when BAR-1's timing misses, the stage timings (`YAK_ANALYZER_TIMINGS=1`, `files` stage) show
  the walk is where the miss is, and SAME-1 to SAME-3 pass with it. If it is taken, WT-5's ignore
  answers move to the same crate's matcher with the same rules, so the list and the answers still come
  from one source.
- **WT-3b** A folder the walk cannot open, and a tracked file whose presence cannot be checked for a
  reason other than its absence, are handled as git handles them: git warns and goes on, a folder it
  cannot open being left out and such a tracked file kept as present. The in-process reader does the
  same, and adds one notice of the kind `paths-not-read`, naming how many and the first (session's
  call: it keeps what `git-warning` told a person, WT-9).
- **WT-4** The in-process reader keeps RUN-6a's pinned settings: letter case counts in every ignore
  pattern (`core.ignorecase` false), no file-system monitor and no untracked cache are used, and the
  variables of the `REPOSITORY_VARIABLES` list in `src/git.rs` (`GIT_DIR`, `GIT_INDEX_FILE`,
  `GIT_WORK_TREE` and the rest) are not honored, so the root decides the repository. The
  configuration it reads to find `core.excludesFile` is the one git would read with the same
  environment, in git's order, with their includes: the system file; the global files
  (`$XDG_CONFIG_HOME/git/config`, or `~/.config/git/config`, then `~/.gitconfig`); the
  repository's `config`; and its `config.worktree` where `extensions.worktreeConfig` is on; with
  `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM` and `GIT_CONFIG_NOSYSTEM` honored as git honors them.
  Finding the repository from the root honors `GIT_CEILING_DIRECTORIES` and
  `GIT_DISCOVERY_ACROSS_FILESYSTEM` as git does, since today's git, started in the root, honors
  them.
  One exception: the system file is looked for only where `GIT_CONFIG_SYSTEM` names it, or, on Linux
  and macOS, at `/etc/gitconfig`; on Windows, with no `GIT_CONFIG_SYSTEM`, no system file is read.
  It is never found by asking git where it is installed. A git built with another prefix keeps its system file
  elsewhere: git for Windows in its installation folder, Homebrew's git under Homebrew's prefix
  (`/opt/homebrew/etc/gitconfig`). Asking git is the only sure way to find it (gix's `gix-path`
  starts git for it). So a `core.excludesFile` set only in such a system file is not seen
  (session's call: neither git for Windows nor Homebrew's git sets one there, and
  asking would cost the start this work removes; see Risks). It writes nothing, inside `.git` or
  anywhere else (reading spec RUN-6).
- **WT-5** Whether git ignores a path that is not in the list (reading spec LIST-5) is answered
  in-process, from WT-3's rules through gix's exclude matcher, whether or not the path is on disk,
  with the answer `git check-ignore` gives. As git's, it is "not ignored" for any path the index
  holds, a deleted or skip-worktree entry included, whatever the patterns say; only a path the index
  does not hold is matched against them. This serves every question asked today through `git::ignored`: the resolver's
  (`src/resolve.rs`), the tsconfig reader's (`src/tsconfig.rs`), and the base tree's
  (`src/tree.rs`, `Tree::above`, which asks the working tree's rules). The list and every later stage
  answer from one set of rules, so they never disagree (session's call).
- **WT-6** What git says of a path above the root (reading spec LIST-4, CFG-3; `git::above` and
  `git::prefix` as the working tree's reading calls them) is answered in-process: the root's place in the work tree from the repository's
  layout, a file from the index or the disk, and ignored from WT-5.
- **WT-7** The root-spelling check (reading spec LIST-11) asks the index, not git, for the tracked
  paths under the root's place compared without letter case, and stops the run with today's line
  when it finds another spelling of the same folder.
- **WT-8** When the in-process reader cannot be sure it reads the repository as git would, the run
  reads the working tree through git, as today, and adds one notice of the kind `read-through-git`
  that names the reason (owner). The reasons are at least: no repository found at or above the root;
  a repository git would refuse to read, such as one owned by another user and not listed in
  `safe.directory`; an index of a version the reader does not read, or with a mandatory extension it
  does not read (git's index format marks an extension optional when its name begins with an
  upper-case letter, and those, such as the untracked cache `UNTR` and the monitor's `FSMN`, are
  passed over as git passes them over), a split index (`link`) and a sparse index (`sdir`) among
  them; an index that fails its checksum or does not parse; and a
  repository whose format the reader does not support: a `core.repositoryformatversion` above 1, or
  an `extensions.*` setting gix refuses, a SHA-256 repository (`extensions.objectFormat=sha256`)
  among them where gix's pinned version does not read one; an `includeIf` condition gix cannot
  evaluate as git would; and a trust gix grants differently from git (gix's reduced trust for a
  repository owned by another user is taken as git's refusal, unless `safe.directory` lists it).
  `includeIf "onbranch:"` is evaluated from `HEAD`, the one reference the working tree's reading
  reads, and only where references are stored as files; in a repository whose references are in
  reftable (`extensions.refStorage=reftable`) a configuration with an `onbranch:` condition falls
  back. `includeIf "hasconfig:remote.*.url:"` is evaluated as git evaluates it, from the
  configuration alone, where the pinned gix evaluates it, and falls back where it does not (session's
  call). No other reference is read. The choice is made for each working tree (a checkout: the main one, or a linked
  worktree, which has its own index, `config.worktree` and owner), before anything in it is listed,
  by whichever part reaches it first. In the MCP server, the checkout check of each tool call
  (WHERE-1) judges the reasons it can see without the index (finding the repository, its trust, its
  format, its configuration) for the server's checkout; the reading then judges the rest for the
  checkout it reads: the index reasons for the server's own, and every reason for a sibling
  checkout, which the check has not judged (its owner and trust, its `config.worktree`, its
  includes, its index) (session's call). A command, and each project of the
  yak-graph store (`src/store_reading.rs`, `src/readers/run.rs`), judges all of them when its
  reading starts. A fallback by any of them sends every later question about that working tree (the
  listing, the ignore answers, the paths above the root, the root's spelling) to git, and every
  question already answered for it is asked of git again, so none mixes the two; the notice is given
  once. The yak-graph store's reading prints no notices at all today (`src/readers/run.rs` drops the
  listing's, and `src/store_reading.rs` keeps none), so there a fallback is not reported, like every
  other notice of the listing there; it is still read correctly, through git (session's call: giving
  the store a place for notices is a change to its output and work of its own, and the owner's
  notice rule is for the commands and tools a person reads). Where git then stops the run
  (no work tree, a refused repository), its stop is the one printed, as today. The environment
  variable `YAK_ANALYZER_READ_THROUGH_GIT=1` makes every run fall back, with the same notice naming
  the variable as the reason (session's call: an escape hatch for a person who meets a difference,
  and the switch SAME-1 needs).
- **WT-9** The in-process reader gives no `git-warning` notice, since no git runs. That notice is still
  given by a run that falls back (WT-8). Apart from it and `read-through-git`, every command's output
  on a repository the reader reads is the same as today's. WT-3b's `paths-not-read` stands where git
  would have warned, so on a repository with a folder that cannot be opened, the in-process run
  gives `paths-not-read` where a run through git gives `git-warning`, and SAME-1 compares them as
  that pair.
- **WT-10** Reading a commit stays on git: `files::stored`, the batch that hands out a base's files,
  renames, `git::commit`, `git::default_base`, `git::partial`, the root's place a base's tree takes
  from `git::prefix` (`Tree::base`), and the yak-graph store's `git::state` (owner). A base's
  questions about ignored paths, which ask the working tree's rules, follow WT-5.
- **WT-11** A run that reads only the working tree, in-process, starts no git, so it no longer stops
  when git is missing or older than 2.15; it still stops so wherever it starts git (a commit, the
  fallback), with today's line. This narrows the reading spec's DEP-2 to those runs, and the README's
  lines on git say so (session's call: checking git's version costs the start this work removes).

### The MCP tool call's checkout check

- **WHERE-1** The checkout check of every MCP tool call (MCP server spec CHK-1 to CHK-4;
  `src/serve/checkout.rs`, `asked`) answers the root's place, the checkout's top and the list of the
  repository's worktrees in-process, from the repository's files, with the same answers and in the
  same form as `git rev-parse --show-prefix`, `git rev-parse --show-toplevel` and `git worktree list
  --porcelain` give: forward slashes on Windows, and every worktree git lists, one whose folder is
  gone included. It is still worked out at each call, so a worktree made a moment ago is seen
  (MCP server spec SRV-7). Where WT-8 would fall back, it asks git, and the `read-through-git`
  notice joins the call's other notices in the tool's answer, once, whether the check, the reading or
  both fell back.

### Showing it gives git's answer

- **SAME-1** Every fixture that runs `graph` today runs twice, once in-process and once with
  `YAK_ANALYZER_READ_THROUGH_GIT=1`, and the two outputs are the same apart from the notices WT-9
  names. The fixtures run on all five targets, so a disk that ignores letter case (Windows,
  macOS) is covered.
- **SAME-2** New made-up fixtures cover each case where the two could differ, each run both ways as
  SAME-1 runs them: a negated pattern in a nested `.gitignore`; a negated pattern under an ignored
  folder, which git does not enter; a tracked file inside an ignored folder; a tracked file that an
  ignore pattern matches; `info/exclude`, read from the main checkout and from a linked worktree,
  whose listing is compared too; a linked worktree with a split index while the main checkout has
  none; a `core.excludesFile` with `~` in it, found through `HOME` with `GIT_CONFIG_GLOBAL` unset (and
  on Windows through `USERPROFILE`); a skip-worktree `.gitignore`; a tracked file deleted from disk,
  and a skip-worktree one, that an ignore pattern matches, each then imported, so the ignore answer
  of WT-5 is compared; `core.excludesFile` set in a global configuration
  file the test points `GIT_CONFIG_GLOBAL` at, and its XDG default; a pattern whose letter case
  differs from the path; an untracked nested repository; a folder holding a `.git` file; a
  submodule; a tracked and an untracked symbolic link, and a tracked link checked out as an ordinary
  file; a tracked file deleted from disk; a sparse checkout that leaves files out; a root that is a
  sub-folder with ignore rules above it; a `.ignore` file, which must have no effect; and a path
  above the root asked about as LIST-4 asks; an unmerged entry (a merge left in conflict, stages 1 to
  3 of one path); an intent-to-add entry (`git add -N`); a name that is not valid UTF-8 (on Linux,
  where a test can make one); a name in decomposed Unicode on macOS, with `core.precomposeUnicode`
  on and off; a folder holding a `.git` file that names no repository; an `includeIf "gitdir:"`
  section that sets `core.excludesFile`, and an `includeIf "onbranch:"` one, each on and off its
  branch; and a folder the walk cannot open (on Linux and macOS).
- **SAME-3** For each fixture of SAME-1 and SAME-2, the listing is compared in full, not only by
  path: the files with whether each is tracked, the nested repositories and submodules, the links
  and the notices. They are everything git's records (mode, letter, a nested repository's trailing
  `/`) decide today (session's call; it puts the brainstorm's "record by record" on what the reading
  uses).
- **SAME-4** Each reason of WT-8 has a fixture that shows the fallback and its `read-through-git`
  notice, at least: a split index, a sparse index, a corrupt index, a repository format gix refuses
  (a `core.repositoryformatversion` of 2), and `YAK_ANALYZER_READ_THROUGH_GIT=1`. Two reasons end
  in git's stop rather than a notice, since a stopped run prints none, and their fixtures show the
  stop is today's line: a root outside any work tree, and a repository owned by another user (on
  the targets where a test can make one).
- **SAME-5** A fixture with two worktrees, one of them removed from disk without `git worktree
  remove`, compares WHERE-1's three answers with git's own, at the main checkout and in a worktree;
  with the root also reached through a symbolic link to it (Linux and macOS), and spelled in other
  letter case (Windows and macOS). In each, the answer is whatever git prints there, which is what
  "the same form" in WHERE-1 means.
- **SAME-6** A fixture runs `graph`, `entry-points` and the MCP `entry_points` tool with a `PATH` that
  holds no git, on a repository the in-process reader reads: each succeeds with the same output as
  with git on the `PATH`, which shows no git is started in the reading or the checkout check (WT-11,
  WHERE-1). The same run with `YAK_ANALYZER_READ_THROUGH_GIT=1` stops with today's line for a git
  that cannot be started. On Windows, gix can find git's installation without the `PATH`, so there
  SAME-6 is not proof: a test of the reader's own also checks that the gix options it opens each
  repository with turn off every way gix has of starting git (DEP-1), on every target.

### Meeting the bar

- **BAR-1** `entry_points` is timed beside fallow's `project_info` (with `entry_points: true`) as the
  MCP server spec's PACE-1 and PACE-2 time a pair: through both MCP servers over stdio, first call
  three times from a fresh server, the tools taking turns, then five warm calls, medians counting; on
  the same roots and pinned commits as the MCP server item's run, on the owner's Linux and Windows
  machines, with fallow at the version yakshaver's pack pins on the day (as the MCP server spec's
  FLOOR-1 takes it; the MCP item's run used 3.39.0) (session's call: the same
  roots and commits make the times comparable with the MCP item's).
- **BAR-2** The bar is met when, on every root and both machines, `entry_points`' first-call median
  and its warm median are each at most 1.1 times fallow's (owner). Where one is within a tenth of
  the limit, the pair is timed once more and the second timing decides, as PACE-3 does.
- **BAR-3** A root that misses the bar after both pull requests is written in the judged list with its
  stage timings (`YAK_ANALYZER_TIMINGS=1`) and brought to the owner, who decides whether a resident
  cache (design CACHE-2 to CACHE-4) is still needed; the item is not closed as met (session's call).
- **BAR-4** The same run times the tools `audit`, `complexity` and `duplicates` as BAR-1 times
  `entry_points`, twice in the same sitting on the same machine: once with this work's build, and
  once with a build of the commit this item's first pull request is stacked on. A tool whose
  first-call or warm median is slower with this work by more than a tenth is timed once more, and if
  still slower is a fault fixed before the second pull request leaves draft (session's call; it holds
  the anti-goal). The commands `audit`, `complexity` and `duplication` run the same reading the tools
  do, so the tools' times stand for them.
- **BAR-5** The times, both tools', and each judgment go in the judged list in the item's report
  folder (`<git common dir>/yak-reports/2026-12-12-mcp-entry-points-resident-cache/`), never in the
  repository (CONTRIBUTING.md's rule on private names).

### Dependencies

- **DEP-1** Everything WT-1 to WT-8 and WHERE-1 read in-process is read with `gix`: finding the
  repository and its layout, its configuration with includes, the `safe.directory` and format
  checks, the index, the excludes, the walk and the worktree list (session's call: one crate that
  follows git, rather than several readers of the analyzer's own). It is pinned to one exact version,
  with only the features those need. The plan lists the features, and the build time and binary size
  they add on the five targets. No crate that reaches the network is compiled in, and the
  in-process reading never starts a program: gix's ways of starting git (finding its installation,
  and any other) are turned off or left out (reading spec RUN-6; SAME-6 shows it). The `ignore` crate is added only if WT-3a's reserve is taken.

### The two pull requests

- **PR-1** The first pull request holds the cut (CUT-1 to CUT-5), with `entry_points` timed on Linux
  beside fallow and the times written in the judged list (BAR-5), so the cut's gain is known before
  the listing changes (session's call).
- **PR-2** The second, stacked on the first, holds the in-process reading (WT-1 to WT-11) with the
  README's lines on git, the checkout check (WHERE-1), its fixtures (SAME-1 to SAME-6), its dependencies (DEP-1) and the
  measuring against the bar (BAR-1 to BAR-5).

## Alternatives considered

- **A resident cache** (design CACHE-2 to CACHE-4), which the MCP server spec's PACE-4 named. Rejected
  by the owner's order of work (cut first, cache only if still needed) and by the measurements: fallow
  is as fast with its cache off, so the gap is work done, not work repeated; and a cache must still
  list the files to know what changed, which is where the time goes on Windows.
- **Only the cut, keeping git's listing.** Rejected: on Windows the listing alone (0.47 s) is above
  fallow's whole answer on yakshaver (0.44 s warm), and the three git starts of the checkout check (about
  0.45 s) are three times fallow's answer on the smaller roots. The bar cannot be met while git starts
  on each call.
- **The listing in a work item of its own.** Rejected by the owner: the listing is shared, and the bar
  needs it.
- **The `ignore` crate's parallel walk as the default**, as fallow does. Fastest in the spike on
  Windows (27 ms to 35 ms against gix's 79 ms to 93 ms on yakshaver), but it does not follow git's
  rules by construction: git's rule sources would be rebuilt by hand around it, where a difference
  from git is the anti-goal. Kept as WT-3a's reserve, should the timing miss because of the walk
  (session's call, from the spec review).
- **An index reader of the analyzer's own.** Rejected (session's call, from the spec review): the
  index is the smallest part of what must be read in-process; configuration with includes, the
  repository checks and the worktree list would each need a reader too (DEP-1).
- **Fewer git starts instead of none**, such as one `git ls-files` with the checkout check folded into
  it. Rejected: one start alone is about 0.15 s on Windows, above fallow's answer on four of the six
  roots.
- **A fallback that stops the run, or one that says nothing.** Rejected by the owner: stopping would
  refuse repositories git reads fine, and silence would hide a different reading.
- **Keeping the parse in entry_points to keep its parse notices.** Rejected by the owner: finding a
  file that does not parse takes the parse, about 1.1 s of the time on yakshaver on Windows; `audit`
  reports it.

## Risks

- **The in-process list differs from git's.** Ignore rules have corners (negation under an ignored
  folder, a trailing `/`, `**`, letter case, rules above a sub-folder root). Handled by gix's walk,
  which follows git's rules by construction (WT-3a), by the fixtures run both ways on all five targets
  (SAME-1 to SAME-3), and by the escape hatch (WT-8).
- **A repository layout the reader does not read** (split or sparse index, a newer index version, a
  format extension). Handled by the fallback with its notice (WT-8, SAME-4); such a repository is
  read as today, at today's speed.
- **The ignore answer and the list from two sources.** Today the list comes from `git ls-files` and
  the ignore answers from `git check-ignore`; after this work both come from one set of rules (WT-5),
  the reserve walk keeps them together (WT-3a), and a fallback moves both to git together (WT-8).
- **A system configuration file away from `/etc/gitconfig` is not read** (WT-4): a
  `core.excludesFile` set only in git for Windows' or Homebrew's system file would be missed, and the
  list would differ; and a `safe.directory` set only there would not be seen, so a repository it
  trusts falls back (WT-8) on each run, read correctly but at git's speed. Neither sets one there by
  default; a person who sets one meets it, and the escape hatch (WT-8) reads through git. Handled
  as a known limit, written in the README beside the escape hatch.
- **A dependency's weight.** gix is large, and some of its features reach the network. Handled by
  DEP-1: exact pins, only the features needed, no network crate, and the plan listing their cost.
- **The spike timed less than the reading does.** It did not check each tracked file's presence on
  disk, the root's spelling, trust, the configuration or the worktree list, and the smaller roots
  leave less room (fallow's warm 0.11 s). Handled by PR-1's Linux timing of the cut alone, by BAR-1's
  stage timings, and by WT-3a's reserve and BAR-3 should it still miss.
- **The bar is near run-to-run noise.** 10% of 0.12 s is 12 ms. Handled by PACE-2's medians and
  PACE-3's retime of a near pair (BAR-2), and by BAR-3: a miss goes to the owner, not into a cache
  by itself.
- **The cut drops a stage the entries need.** Handled by CUT-2 (same entries) and by keeping the marks
  (CUT-1); every fixture with entries checks that `entry_points` lists the entries `graph` lists.
- **The checkout check's form differs from git's** (slashes, a removed worktree, a root reached
  through a link or spelled in other letter case). Handled by SAME-5, which compares with git's own
  output in each case, and by the fallback.
- **A git that warned** gave a `git-warning` notice; the in-process reader gives none (WT-9). No
  command treats that notice as a finding, and a notice's kind is outside the interface version
  (CONTRIBUTING.md), so nothing raises it.

## Left to the builder

- Which gix features (DEP-1).
- How the walk is told about tracked files so it never lists one as untracked, and how a tracked
  file's presence on disk is checked (WT-2, WT-3).
- The wording of each `read-through-git` notice's reason (WT-8).
- How the third way of reading is named and shaped (CUT-4), and what the skipped parts of the reading
  hold for it (empty).
- Whether the yak-graph readers (`src/readers/run.rs`), which use `files::list`, need anything beyond
  getting the new listing.

## Amendments

### 2026-12-14: A third pull request takes tracked files' presence from the walk

The second pull request met the bar on Linux but missed it on Windows on two roots (named in the
judged list, since private names stay out of the repository): on one, the first
call took 1.43 times fallow's, and on the other 1.24 times (BAR-2), each after its retime. The `files`
stage was split into its steps by a probe build: a scratch build, never committed, that prints each
step's time. It showed the cause: the walk took 53 ms, but the check of each tracked file's presence on
disk, one system call a file in turn, took 171 ms of the 235 ms. That is about 60 µs a file on Windows,
against 2.5 µs on Linux, and a plain PowerShell `GetAttributes` loop over the same files costs the
same: the cost is the system's file call on that machine, not the analyzer's code around it. The times
and the split are in `judged-pace-pr2-windows.md` and in the notes on one root's miss, in the item's report
folder (BAR-5). Taking that check away saves about 170 ms on the first root, whose miss is
about 80 ms, and about 84 ms on the second, whose miss is 20 ms to 30 ms. Since the walk is not where
the miss is, WT-3a's reserve does not apply. Running the checks in parallel was considered and
rejected: it is still one system call a file, and what it gains depends on how the machine's endpoint
agent (security software that inspects each file call, running on the Windows machine) copes with
parallel calls. With the owner's decision of 2026-12-14, under BAR-3, the fix is a
third pull request, as follows. It settles the "Left to the builder" question of how a tracked file's
presence is checked. BAR-3's "after both pull requests" and BAR-4's "before the second pull request
leaves draft" now count the third too, and "The two pull requests" gains PR-3.

- **PRES-1** The walk that lists the root is told to report the tracked entries it finds on disk as
  well as the untracked ones (gix's `emit_tracked`, today turned off). The walk WT-6 uses for a path
  above the root keeps it off. A skip-worktree entry is missing whatever the walk reports, as WT-2's
  `S` makes it; this is decided first. Any other tracked entry the walk reports is present whatever
  kind the disk holds there, with one look (below) for each folder it was reported in, not one for
  each entry: the walk reports only names it read from a folder's listing, but a listing needs only
  leave to read the folder, while a look needs leave to go into it. So the first reported entry of
  each folder is looked at; when that look succeeds, the folder can be gone into and every entry the
  walk reported in it is present; when it fails, each of them is looked at as an entry the walk did not
  report (session's call, from the readiness review: one look a folder keeps every answer the second
  pull request gives, at about a fifteenth of the looks on the roots timed). The
  reader marks every index entry up to date, so gix's walk gives the index's kind for a tracked entry
  rather than the disk's; since no kind is compared, that does not matter (session's call, from the
  readiness review: a kind check would always pass, and dropping it changes no answer). A reported
  path matches an index entry only when the two are the same bytes, so letter case counts in the
  match. A submodule entry matches the nested repository the walk reports at its path.
  Every other tracked entry under the root is checked on disk as the second pull request checks it:
  one look at the path itself, not following a symbolic link at its end. The entry is present when
  the look succeeds, whatever the path holds; missing when the path or a folder on the way is not
  there; and missing, and counted in the `paths-not-read` notice (PRES-3), for any other failure,
  such as a folder on the way that cannot be entered (owner).
- **PRES-2** The list, its notices and every other output are the same as the second pull request's on
  every fixture, run both ways (SAME-1 to SAME-3). New fixtures pin, each with its answer:
  - a tracked file inside an ignored folder: listed, present, and nothing untracked listed there
    (WT-3). That gix's walk goes into an ignored folder holding tracked entries, as git does, is an
    assumption from its source (gix-dir 0.33.0 classifies a tracked path before it looks at the
    ignore rules); this fixture is what holds it;
  - a tracked file whose path the disk holds as a folder: listed, present, as the second pull request
    lists it, now because the walk reports the path;
  - a skip-worktree tracked file that is still on disk: missing, as WT-2's `S` makes it, though the
    walk reports it;
  - on Linux and macOS, where a folder's permissions can be taken away, a tracked file in a folder
    with none (mode `000`): missing, and the folder and the file both counted in `paths-not-read`;
    a tracked file in a folder that can be entered but not listed (mode `311`): present, since the
    look succeeds, with the folder counted in `paths-not-read`; and a tracked file in a folder that
    can be listed but not entered (mode `644`): missing, and counted in `paths-not-read`, since the
    folder's look fails;
  - where the file system ignores letter case (Windows and macOS), a tracked file whose name on disk
    differs from the index's only in case: the walk does not match it, the look succeeds, so it is
    listed, present; and the disk's spelling is also listed as untracked, as in the second pull
    request, since `core.ignorecase` is off (WT-4).
- **PRES-3** Replaces WT-3b's "such a tracked file kept as present": a tracked file whose presence
  cannot be checked for a reason other than its absence is listed as missing (owner, in approving the
  second pull request's plan, which departed from WT-3b in this because git 2.56.1 was seen to list
  such a file as deleted). The `paths-not-read` notice still names how many and the first.
- **PRES-4** The looks of PRES-1 are counted, and the count is part of what a test expects: on a
  checkout where every tracked file is on disk and the walk reaches it, one look for each folder that
  holds tracked files; one more for each tracked file the walk cannot match. The fixtures of PRES-2
  that rest on what gix's walk does (the ignored folder, the path the disk holds as a folder) expect
  their count too. Since the output alone is the same either way, a walk that stops reporting tracked
  entries then fails a test, not only a timing, and such a failure is a fault to fix, not a slower
  path to accept.
- **PRES-5** The third pull request is timed again as BAR-1 to BAR-5 say, on both machines, against
  fallow and, for BAR-4, against the commit the first pull request is stacked on. The saving assumes
  the walk adds no call of its own a tracked entry: gix-dir 0.33.0 takes each entry's kind from the
  folder's listing (`walk/readdir.rs`), which on Linux and Windows costs no call of its own; this
  timing is what checks it. BAR-3's stage timings show only the whole `files` stage, so
  where the split within it is needed, a probe build is used again. The second pull request, kept a
  draft since the Windows miss (session's call, as BAR-4 keeps it a draft for a slower tool), and the
  third are marked ready for review together once the bar is met, and merge in stack order; if the bar
  is still missed, BAR-3 applies again.
- **PR-3** The third pull request, stacked on the second, holds PRES-1, PRES-2, PRES-4 and PRES-5.
  PRES-3 changes no code: it brings the spec in line with what the second pull request already does. No dependency is
  added (DEP-1).

### 2026-12-14: The reader stops marking the index's entries up to date

Plan 3, the plan of the third pull request (PR-3), was first tried in a prototype. There a fixture for
PRES-2's "a tracked file whose path the disk holds as a folder" found that the second pull request lists
that case differently from git. With a tracked `held.md` deleted and a folder `held.md/` made in its
place holding `inner.ts`, git lists `held.md/inner.ts` as untracked, and the in-process reader leaves it
out. That is a gap of the second pull request against WT-1, which asks for the same list as git's.

The cause is a mark the reader puts on every entry of the index it reads, in memory: gix's `UPTODATE`
flag, which says the entry's file was checked and has not changed. The second pull request set it so
that gix's walk would take every index entry for tracked, as git does. But gix's walk also takes a
marked entry's kind (file, folder or link) from the index rather than from the disk, so it takes
`held.md` for a file and never goes into it. gix's walk does the same for an entry with git's
assume-unchanged mark (`git update-index --assume-unchanged`, which gix calls `ASSUME_VALID`). An entry
with neither mark is still taken for tracked when its kind on disk agrees with the index's in the one
way gix compares, both a folder or both not (a submodule and a folder holding entries in conflict are
taken for tracked either way), so dropping the marks changes only the paths where one is a folder and
the other is not. The same walk answers WT-6's question about a path above the root, so under such a
path that answer follows git's list too. The fixtures of PRES-8 pin those against
git's list, and so does SAME-2's existing fixture for nested repositories, submodules and links, which
already holds a tracked link checked out as a file and a checked-out submodule, and still passes both
ways.

In the prototype (a scratch copy, never committed, whose diff is the code plan 3 carries; its results
are in `pace/pr3-prototype/` in the item's report folder), dropping both marks fixed the case. All the working-tree fixtures still passed, both
ways. On the four repositories timed on Linux, which hold the six roots of the bar, the output stayed
the same, byte for byte, and the `files` stage was still faster than the second pull request's. gix's
walk says that without the up-to-date mark it may have to look at the disk to learn a path's kind. It
takes the kind from the folder's listing where the file system gives it there (Linux's usual file
systems, NTFS, APFS), and costs one look an entry where it does not, which PRES-4's count does not see.
That timing on Linux is not proof for Windows, where the miss was, so PRES-5's timing on both machines is what checks it. With the owner's
decision of 2026-12-14, the third pull request carries the fix: PR-3 holds PRES-6 to PRES-9 too.

- **PRES-6** The reader marks up to date only the skip-worktree entries, and it clears the
  assume-unchanged mark on the entries it reads, in memory only, so gix's walk takes every other path's
  kind from the folder's listing, as git takes it. A skip-worktree entry keeps the mark because,
  without it, gix takes a folder whose tracked files are all skip-worktree for one outside the sparse
  checkout and leaves the folder's untracked files out, where git lists them. Marking every entry (the
  second pull request's way) leaves PRES-7's gap, and marking none leaves this one, so the mark goes on
  the skip-worktree entries alone (session's call, from the critic review, which found the case in the
  prototype). A skip-worktree entry is missing whatever the disk holds (WT-2), but its kind still
  steers the walk where the disk holds the other kind: PRES-9 names those cases as known gaps. The reader never writes the index, and none of its answers
  reads either mark. This replaces PRES-1's sentence that begins "The reader marks every index entry up
  to date". A tracked entry whose kind on disk differs from the index's, such as a file the disk holds
  as a folder, is then not one the walk reports: it gets a look of its own, as PRES-1 says of an entry
  the walk did not report, and the walk goes into the folder as git does (owner; the assume-unchanged
  mark is the session's call, from the zoom-out review).
- **PRES-7** This replaces PRES-2's answer for a tracked file whose path the disk holds as a folder.
  The file is listed, present, since its own look succeeds, and the files in the folder are listed as
  untracked, as git lists them; on this case the list differs from the second pull request's, which is
  the gap PRES-6 fixes. What a command then does with the file is unchanged: one that reads it (a
  script for `graph` or `complexity`, or any other file a command reads) stops, both ways, with the
  line it gives today for a file it cannot read, such as `the file held.ts cannot be read (Is a
  directory (os error 21)); fix it, or declare it as data if it is broken on purpose`; one that does not
  read it, such as `entry-points`, which reads no scripts (CUT-1), goes on. The fixture uses a file no
  command reads (`held.md`) for the list, and a script for the stop. The unit test of PRES-4 counts the
  folder's own look. Every other fixture and output stays as PRES-2 says.
- **PRES-8** Dropping the marks changes how gix's walk classifies other paths too, so four more
  fixtures pin the list against git's, each run both ways, with the answers the prototype gave and git
  gave alike:
  - a folder whose two tracked files are both skip-worktree, and a folder whose one tracked file is,
    each holding a new untracked file: the untracked files are listed, the skip-worktree files are not
    (gix takes the two by different paths, so the fixture holds both; the prototype lists both as git
    does);
  - a folder holding a tracked file, which the disk holds as a file instead: the file on disk is listed
    as untracked, the tracked file in the folder is missing, and no `paths-not-read` notice is given;
  - a deleted file with the assume-unchanged mark: it is missing, as git lists it;
  - a file with the assume-unchanged mark that the disk holds as a folder: it is listed, present, and the
    folder's file (`kept.md/inner.ts`) is listed as untracked.
- **PRES-9** Two cases stay known gaps, shared with the second pull request, which lists them the same
  way, and queued as their own work item (`2026-12-14-sparse-checkout-kind-mismatch`), not fixed here
  (owner): a skip-worktree file whose path the disk holds as a folder, whose files git lists as
  untracked and the reader leaves out; and a folder holding a skip-worktree file whose path the disk
  holds as a file, which git lists and the reader leaves out, with a `paths-not-read` notice git does
  not give. No fixture pins either.

### 2026-12-14: A tracked name spelled differently on disk is listed once

The letter-case fixture of PRES-2 is new in the third pull request and runs only where the file system
ignores letter case, so CI's macOS and Windows runs were the first to run it, and it failed there, both
ways alike. The fixture commits `Name.ts` and renames it on disk to `name.ts`. PRES-2 says the disk's
spelling is "also listed as untracked", and the fixture expected the paths of `graph`'s `files` to be
`Name.ts`, `name.ts` and `src/main.ts`. Each reader does hand the file list both names, as PRES-2 says:
git's `ls-files` and gix's walk both run with `core.ignorecase` off (WT-4), so neither matches `name.ts`
to the index's `Name.ts`. But the file list then applies the reading spec's LIST-10, which was there
before this work: an untracked path that is the same file on disk as a listed tracked file is left out,
the tracked path stands for the file, and the run gives a `paths-differ-in-case` notice (the reading
spec's FIX-7). So both runs printed the paths `Name.ts` and `src/main.ts` with that notice, as the
second pull request's reader also does, since the file list is shared.

- **PRES-10** Corrects PRES-2's letter-case bullet. Where the file system ignores letter case (Windows
  and macOS), a tracked file whose name on disk differs from the index's only in case is listed,
  present, under the index's name. The disk's spelling reaches the file list as untracked, from either
  reader, and LIST-10 leaves it out of the list, as the same file as the tracked one, with a
  `paths-differ-in-case` notice. The fixture, renamed from
  `a_tracked_name_whose_letter_case_differs_on_disk_is_present_and_its_spelling_untracked` to
  `a_tracked_name_whose_letter_case_differs_on_disk_is_listed_once_by_its_tracked_name`, expects those
  two paths and that notice; the notice is what shows a reader handed on the disk's spelling. The
  analyzer's source does not change, only the fixture. PR-3 holds PRES-10 (owner).
