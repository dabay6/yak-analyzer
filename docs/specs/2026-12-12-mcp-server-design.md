# The MCP server: the analyzer's tools for an agent

**Status:** draft.

**Work item:** `2026-12-12-mcp-server`. It answers no issue.

**Covers:** stage 5 of the design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md` in
the yakshaver repository: STAGE-5, MCP-1, MCP-1a, MCP-2, MCP-3, MCP-3a, MCP-4, IF-1's MCP server and
its command-line forms, IF-6 for the tools' names and arguments, and ENT-6's "says so when asked why
something is unused". It also settles what two specs of this repository left to stage 5: the
complexity spec's SOLO-5 (`docs/specs/2026-11-21-complexity-findings-design.md`) and the duplication
spec's SHOW-5 (`docs/specs/2026-11-23-duplication-findings-design.md`). It changes no earlier spec's
text; the design spec amendment it owes is OWE-1.

How to read the marks: a choice the owner made says so; every other choice is the **session's
call**, made by the Claude session that wrote this spec, and the owner rules on it by approving the
spec. **The playback** is the summary of the work the owner confirmed in the brainstorm, and **the
idea review** is the three fresh readers who reviewed the idea before this spec was written. The
brainstorm record behind both is printed by `yak work brainstorm-show --item 2026-12-12-mcp-server`.
**The builder** is whoever plans and carries out this spec.

## Intent

yak-analyzer is taking over from fallow in yakshaver (design STAGE-6, "the swap"). Today four reviewer
roles in yakshaver's generic pack tell an agent to prefer fallow's MCP tools for "what's unused /
duplicated / too complex" (design SWAP-2). After the swap fallow is gone, so those lines would send
agents to tools that no longer exist (the owner's reason for the work). This work builds the
analyzer's own MCP server, so the swap can rewrite those lines to name the analyzer's tools, and so the
swap's rehearsal (design PROOF-7) can try them before the release.

Terms:

- **MCP** is the Model Context Protocol: a host (Claude Code, for one) starts a **server** program and
  talks to it in JSON-RPC 2.0 messages, one per line, over the program's standard input and output
  (**stdio**). A server offers **tools**: each has a name, a description and a JSON schema of its
  arguments, and the host's agent calls them (`tools/call`) and reads the answer.
- **A reading** is what `reading::working` in `src/reading.rs` returns: one pass over a checkout's
  files that finds their imports, where each leads (`resolved`), the entry points with their sources
  (`entries`), every use of an export (`uses`), and the notices. `graph`, `audit`, `complexity` and
  `duplication` all start from one.
- **The hand-off file** is the JSON file yak writes for a checkout and a tool (design HAND-2, HAND-3):
  the checkout's root, the declarations of the stacks in force, the base the gate would use (`base`),
  and the folder where yak writes the hand-off files of the repository's other checkouts
  (`siblings`). `src/hand_off.rs` reads and checks it today; `base` and `siblings` are checked and
  not yet used.
- **A checkout** is a working tree of the repository, the main one or a worktree, named by the
  folder at its top, as `git worktree list` prints it. **The root** is the folder the analyzer reads:
  the hand-off file's `root`, or without a file the folder the analyzer was started in (reading spec
  LIST-1). The root may be a folder below its checkout's top, as a web app's folder in a repository
  with other folders is; **the root's place** is that folder from the checkout's top, as `git
  rev-parse --show-prefix` gives it (`git::prefix`), written `.` at the top. **The server's
  checkout** is the checkout that holds the server's root, whose top `git rev-parse --show-toplevel`
  run in the root gives.
- **An import that cannot be followed** is a call of `import(…)` or `require(…)` whose argument is
  not a literal, so what it loads is unknown. The reading counts them for each file (`computed` in
  `src/imports.rs`; reading spec IMP-2).
- **The report folder** is a folder yak keeps for the work item beside the repository's git data,
  outside every tracked file (reading spec, its terms). **The judged list** is the comparison's
  written result there (FLOOR-5), as the earlier comparisons' were (dead-code comparison spec).
- **A stop** is a run that cannot go on: `Stop` in `src/stop.rs`, one line that says what failed and
  what fixes it.
- **fallow** is the analyzer being replaced. Its MCP server offers `audit`, `check_health`,
  `find_dupes`, `trace_export`, `trace_file`, `trace_import_path` and others.

What exists: the `audit`, `complexity` and `duplication` commands, and `graph`, whose document lists
the entry points with their sources, each file's imports and where they lead, and every use of an
export. No server exists, and nothing answers "who imports this file" or "what is the import path from
a to b" without reading `graph`'s whole document.

The bar is the owner's two fears: the tools must not be slow and must not be wrong. A wrong answer
includes a stale one, about code an agent edited a moment ago.

## Goals, non-goals and anti-goals

**Goals:**

- A `serve` command that speaks MCP over stdio and offers seven tools: the audit against a base,
  complexity, the duplicates of a piece of code, the entry points, why an export is used or unused,
  a file's place in the import graph, and the import path between two files (owner: the full set the
  design lists, with the complexity tool SOLO-5 added, not only what the swap's reviewer line needs).
- A command-line form of each tool, printing the document the tool's answer is built around (design
  IF-1; CLI-1).
- Answers about the checkout as it is on disk at the moment of the call (owner).
- The three explain tools checked against fallow's matching tools, with fallow as the floor (owner).
- Every tool timed beside fallow's matching tool, with fallow's time as the bar (owner).
- Two stacked pull requests: the server with the four tools over what exists, then the three explain
  tools (owner).

**Non-goals:**

- An `impact` tool. yak's own command and its MCP tool answer impact across a store (yak-graph spec,
  `docs/specs/2026-11-30-yak-graph-first-slice-design.md`, the owed work on the yak command).
- A resident cache, or any memory kept between calls (owner). A measured miss of the time bar opens
  the work for one (PACE-4); this item does not build it.
- Architecture boundaries, fallow's `list_boundaries`. The swap drops them from the reviewer line
  (design SWAP-2, SWAP-3).
- Setting out to change what `audit`, `complexity` or `duplication` find. The tools show those
  findings. A fault in the reading that the comparison finds is the exception, fixed here (FLOOR-4b).
- Any change in yakshaver's engine or pack. Declaring the server in the pack is the swap's (design
  SWAP-1).
- Transports other than stdio, and MCP's resources, prompts, sampling and other capabilities.

**Anti-goals,** failures even if it technically works:

- A stale answer: a tool that answers about the code as it was before an agent's last edit.
- A server that a fault in one call, or a stray line on standard output, takes down for the rest of
  the session.
- A tool that changes code, writes inside a checkout, or answers about a folder that is not one of
  the repository's checkouts (design MCP-2, MCP-3a).
- An answer so long that it floods the agent's context with no word that it was cut.
- An explain tool trusted because it agrees with itself: one that was never checked against fallow on
  real repositories.
- A private repository's name, files or code committed here (CONTRIBUTING.md).

## Requirements

### The server

- **SRV-1** `yak-analyzer serve [--hand-off <file>]` starts the server. The option is taken at most
  once. yak fills the hand-off file's path into the pack's `serve` command (design HAND-1). Without a
  file, the server reads each checkout from its own standard files, with no declarations, as every
  command does (design IF-5), and its root is the folder it was started in. Session's call for the
  name, after design SWAP-1's "`serve` command".
- **SRV-2** It speaks MCP over stdio through `rmcp` (SRV-4), offering the `tools` capability alone,
  with the name `yak-analyzer` and the binary's version in its `initialize` answer. `rmcp` answers
  the protocol's own requests (`initialize`, `ping`, `tools/list`) and its errors. Whatever `rmcp`
  does with a line that is not a valid message, the server goes on taking the next one: a test sends
  a line that is not JSON and one that is JSON but not a message, and then a tool call that must be
  answered. Session's call.
- **SRV-3** It serves the MCP protocol versions the pinned `rmcp` supports, which include
  `2026-07-28` and `2025-11-25`, and negotiates the version as `rmcp` does; `rmcp`'s own default
  (`ProtocolVersion::LATEST`) is not relied on to be the newest, so the server states the newest it
  serves. Moving to a protocol version `rmcp` adds is moving the pin (SRV-4a).
- **SRV-4** The protocol comes from the Rust MCP SDK, `rmcp`, pinned to one exact version with `=`,
  as every dependency is (CONTRIBUTING.md), with its `server` and `transport-io` features and
  `macros` where the builder uses its `#[tool]` attribute. It brings tokio, also pinned exactly, for
  its stdio transport; tokio runs the protocol alone, and each reading still runs on a thread of its
  own (SRV-8). The owner's choice, replacing the session's earlier call of a protocol written here:
  MCP has been revised four times in about a year, `2026-07-28` the latest, and `rmcp` follows each
  revision (its 3.0.0 came with `2026-07-28`), where a protocol written here would fall behind.
- **SRV-4a** `rmcp` releases about once a week, with two major versions between June and July 2026.
  The pin moves only on purpose, in a pull request of its own that runs the gates and the server's
  protocol tests (SRV-2, SRV-9), and a major version's migration notes are read in it. Session's
  call.
- **SRV-5** It starts without reading the hand-off file or the project, and answers `initialize` and
  `tools/list` without either, so it is ready inside a host's connect timeout (design MCP-4).
- **SRV-6** Tool calls run one at a time, in the order they arrive; a call that arrives while another
  runs waits its turn. `ping`, `initialize` and `tools/list` are answered at once, even while a call
  runs. A `notifications/cancelled` for a call still waiting, as `rmcp` passes it on, removes it, and
  it gets no answer; one
  for the call running lets it finish, within SRV-6a's time, and its answer is not sent, so
  cancelling never ends the server however often it happens.
  Session's call: a burst of calls
  queues rather than running several readings at once, which would multiply memory and processor
  use while yak's audit after an edit is running beside them.
- **SRV-6a** A call that runs longer than 120 seconds is answered as a tool error saying that it ran
  over its time and which arguments narrow it, and the next call starts. Rust cannot stop a thread
  from outside, so the call's thread is left to end by itself, and its result is dropped; while one
  such thread is still running, a second call that runs over its time ends the server with exit code
  1 and one line on standard error, so no more than two calls' work ever runs at once and a host sees
  a server that has stopped rather than one that never answers. Session's call, from the critic review:
  120 seconds is four times the slowest first run measured (26 to 33 seconds after a restart of the
  machine, parallel cold reading spec), so only a call that hangs should reach it. A call that reaches
  it in the comparison's runs (FLOOR-1, PACE-1) is written in the judged list, and the limit is
  revisited there before the server is released.
- **SRV-7** Each call reads afresh: the hand-off file it needs (CHK-3) and the checkout, with nothing
  kept from an earlier call (owner). Reading the hand-off file at every call is how a changed file
  reaches the server without a restart (design MCP-3).
- **SRV-8** A fault in one call does not end the server. Each call runs on a thread of its own with
  the stack every reading has (`STACK` in `src/main.rs`); a panic there answers that call as a tool
  error, "a fault in the analyzer itself, not in the project", with the fault's text, and the server
  takes the next call. Session's call, from the idea review.
- **SRV-9** Standard output carries protocol messages and nothing else. The only things the server
  writes on standard error are the one line of a fault (SRV-8), from the panic hook `main` sets today,
  and the line it ends with after a second call over its time (SRV-6a);
  MCP lets a server write on standard error, and a host may show or log it. A test runs every tool
  through the server and checks that every line on standard output is one JSON-RPC message.
- **SRV-10** The server ends, with exit code 0, when its standard input closes, after the call
  running, if any, has ended or reached SRV-6a's time; waiting calls are dropped. The npm launcher's watch (`launcher::watch`)
  still ends it when the launcher ends (dead-code spec LIFE-1).

### The checkout

- **CHK-1** Every tool takes an optional argument `checkout`: an absolute path, naming a checkout by
  its top folder. Left out, the tool answers about the server's checkout (design MCP-3a).
- **CHK-2** A `checkout` other than the server's own is accepted only when `git worktree list
  --porcelain`, run in the server's checkout at that call, names it. The two paths are compared after
  each is made canonical by the file system (`std::fs::canonicalize`), so letter case, separators,
  short names and links on Windows do not decide it. A path git does not name is refused as a tool
  error (ANS-4) that names the path and lists the checkouts git names. Session's call: running git at
  each call sees a worktree made a moment ago, and costs one short git run.
- **CHK-3** For the server's own checkout, the call reads the hand-off file the server was started
  with, and its root. For another checkout, it looks in the folder the server's file names as
  `siblings` for the file whose `root` lies in that checkout: that checkout's top or a folder under
  it, compared as CHK-2 compares paths, and not inside another checkout git lists that lies within
  it, as a worktree under the main checkout's `.worktrees` folder does. A root belongs to the
  checkout whose top holds it most closely. To find it, each file there is parsed as JSON and only its
  top-level `root` read; a file that does not parse, or has no `root` that is a path (a store's file,
  format 2, has none), is passed over without a word, since it cannot be about the checkout asked
  for. yak writes one file for each checkout and tool, and the files of one repository's checkouts
  for one tool lie together in one folder (design HAND-3), so the folder holds this tool's files
  alone, and one file for the checkout is expected; when
  several have a `root` in that checkout, the call is refused (ANS-4), naming the files, since yak
  never leaves two and a guess could read with the wrong declarations. The file found is then read and
  checked as `hand_off::read` checks the server's own, and one that fails its check stops the call,
  as the server's own would. When the folder holds none for that checkout, the call reads it with
  the server's own file's declarations, at the root with the same place in that checkout as the
  server's root has in its own, with a notice of the kind `no-hand-off-for-checkout` saying so
  (design MCP-3a). A server started without a file reads every other checkout at that same place,
  with no declarations (SRV-1). When the root worked out this way is not a folder in the checkout
  asked for, the call is refused, naming the folder, saying that the checkout has no hand-off file of
  its own, and that yak writes one when it runs an audit or launches the server there. Session's call for how the file is found: yak's file names
  in the folder are yak's own business, and `root` is in every checkout's file.
- **CHK-4** Every answer names the checkout it is about, as `checkout`, in the form `git worktree list`
  prints it, and the root's place in that checkout, as `place` (`.` at its top), so an agent sees
  when it asked about the wrong tree (design MCP-3a).
- **CHK-5** A path argument (`path`, `from`, `to`) is relative to the root the call reads, with `/`
  between folders. One that leaves the root, as `hand_off::leaves_its_folder` judges, is refused as a
  tool error, and so is one that holds a `\`, which that check, splitting on `/` alone, does not
  see, and which on Windows can step out of the root as `..\` or `\\server`.

### The answers

- **ANS-1** A tool's answer is MCP's tool result with one text item that holds one JSON document,
  written compactly, with no indentation. The tools declare no output schema. Session's call: a host passes text to its agent as it is, and the
  documents' shapes are not part of the interface version (VER-2).
- **ANS-2** Every tool's document is its command's document (CLI-1) with three fields the server
  adds: `checkout` and `place` (CHK-4), and `cut` (ANS-3). The `audit` tool's is the exception: the
  command's SARIF report goes whole into its `report`, beside those three and `base` (TOOL-1). Every
  command's document holds `interfaceVersion` and `notices`, written as `graph` writes them, as `complexity` and `duplication` already do; the
  `audit` tool's notices stay where the `audit` command puts them, in its report's notifications.
- **ANS-3** Each list a tool names as cut (TOOL-1 to TOOL-7) is cut at 500 entries, after the
  narrowing arguments are applied and in the list's own order. The answer's text is also kept under
  60,000 characters: while it is over and a cut list still has entries, an entry is taken from the
  end of the cut list that has the most left. When none has any left, the answer is sent as it is,
  over the bound, since what remains (notices, settings, a report's notifications) is what an agent
  needs to read the rest. `cut`
  then holds, for each list that was cut, how many of its entries were left out, as `impact`'s `Cut`
  keeps a count for each of its lists, and one line saying which of the tool's arguments narrow the
  question. Uncut, `cut` is `null`. The command-line forms never cut: a person can page the output.
  Session's call: 500 is the limit yak-graph's `impact` already cuts at (yak-graph spec IMP-6), and
  entries vary too much in size for a count alone to bound the text, so the characters bound it;
  Claude Code's default limit on a tool's answer is 25,000 tokens, which 60,000 characters of JSON
  stays under.
- **ANS-4** A call that cannot run is a tool result with `isError` true and one text item: the stop's
  one line, which says what failed and what fixes it. That covers a refused checkout or path, a base
  that cannot be found (design BASE-6), a hand-off file that fails its check, and a file or export the
  checkout does not hold. An argument of the wrong type, a missing one or an unknown one is refused
  the same way, naming the argument and what the tool takes. A call to a tool the server does not
  offer gets JSON-RPC's "invalid params" (-32602), as MCP says. Session's call.
- **ANS-5** No tool changes a file, and each declares MCP's annotation `readOnlyHint` true (design
  MCP-2).

### The tools

Each tool's description, which the host shows its agent, says what the tool answers, when to use it
rather than the others, and which arguments narrow it. Every tool also takes `checkout` (CHK-1).
Names are the session's call; under IF-6 they are fixed once released (VER-1).

- **TOOL-1** `audit`, with `base` (a commit's name), `path` and `rule` (a rule name, as the `audit`
  command's report names them), each optional. It reads as `audit --base` does and answers `base`,
  the full commit it compared with and where that commit came from (`argument`, `hand-off` or
  `merge-base`), and `report`, the same SARIF 2.1.0 document the `audit` command prints. Left out,
  the base is the one the checkout's own hand-off file states; when it states none, or the checkout
  has no file of its own and is read with the server's declarations (CHK-3), the merge base
  of `HEAD` with `origin/HEAD`; and when the repository has no `origin/HEAD`, the call is refused,
  asking for `base` (design MCP-1a). `path` keeps the results whose first location is that file or
  under that folder, and `rule` the results of that rule. The list cut is the report's results, with
  the new findings first, in the report's order, then the unchanged, so a cut never drops a new
  finding while an inherited one stays.
  Session's call: the audit tool always compares, as design MCP-1 says "the audit against a base".
- **TOOL-2** `complexity`, with `path` and `all`, each optional. It answers the document the
  `complexity` command prints (complexity spec SOLO-2), with `all` as its `--all`, and `path` keeping
  the functions in that file or under that folder. The list cut is `functions`.
- **TOOL-3** `duplicates`, with `path`, `startLine`, `endLine` and `all`, each optional. It answers
  the document the `duplication` command prints (duplication spec SHOW-2), with `all` as its `--all`.
  With `path`, it keeps the groups with a copy in that file or under that folder; with `startLine`,
  `endLine` or both as well, the groups with a copy in that file whose lines overlap the range, a
  missing end standing for the file's start or end. A line without `path`, or with a `path` that is
  a folder, is refused. The list cut
  is `groups`. Session's call: "the duplicates of a piece of code" is a file and a range of lines.
- **TOOL-4** `entry_points`, with `path` optional. It answers `entries`, each entry point with every
  source that made it one, as `graph` prints them (design ENT-1), and `entryFaults`, as `graph`
  prints them. `path` keeps the entry points in that file or under that folder. The list cut is
  `entries`. Session's call: `graph` keeps listing entry points too, so nothing leaves the interface.
- **TOOL-5** `explain_export`, with `path` and `name`, both needed. It answers about each export of
  that name that the file declares, which is one, or two where a value and a type share the name;
  for each: its kind (value or type) and line; whether it is used; each use,
  where it counts from (a file and line, or an entry point's source), as `graph` prints a use; whether
  its own file refers to it; whether the file is an entry point, with its sources; whether the entry
  points reach the file, and whether only as text (dead-code spec USE-6,
  `docs/specs/2026-11-13-dead-code-findings-design.md`); and its dead-code finding (TOOL-8), by rule
  and fingerprint, or none. When it is unused, the answer also lists the
  checkout's files with imports that cannot be followed, each with its count, since what they load is
  unknown (design ENT-6). A name the file does
  not export is refused, listing the names it does. The lists cut are the uses and the files with
  imports that cannot be followed, each apart.
- **TOOL-6** `explain_file`, with `path` needed. It answers the file's kind, package, whether git
  tracks it, and whether the declarations mark it data, generated or unreported; whether it is an
  entry point, with its sources; whether the entry points reach it, and whether only as text; the
  files that import it, each with the import's line and specifier; its own imports, each with where it
  leads as `graph` prints an import; its exports, each with whether it is used; its count of imports
  that cannot be followed; and its dead-code findings (TOOL-8), by rule and fingerprint. The lists
  cut are the importers, the imports and the exports, each apart.
- **TOOL-7** `import_path`, with `from` and `to`, both needed. It answers `reachable` and `hops`: the
  shortest chain of imports from the first file to the second, each hop with the importing file, the
  file it leads to, the import's line and specifier, and whether it is type-only. Every import that
  leads to files counts, static, dynamic, re-export and type-only alike. Among chains of one length,
  the one found first when each file's imports are taken in their order in the file and files in the
  file list's order. A file to itself is `reachable` with no hops; no chain is `reachable` false with
  no hops. A hop list is never cut. Session's call, after fallow's `trace_import_path`.
- **TOOL-8** The explain tools (TOOL-5 to TOOL-7) are views of one reading, computed from what it
  already holds (`resolved`, `uses`, `entries` and the scripts' exports and their counts of imports that cannot be followed), with no
  reading of their own. The dead-code findings they show are the ones the reading's uses give alone:
  `unused-file`, `unused-export`, `unused-type` and `unresolved-import` on that file or export, as
  `audit` without a base reports them, with no base read and no complexity, duplication or cycle
  looked for. The duplicates filter is a filter of `duplication::groups`' result. Session's call, from
  the idea review and the zoom-out review: the explain tools must stay as cheap as one reading, which
  is what fallow's trace tools are timed against (PACE-1).

### The command-line forms

- **CLI-1** Each tool has a command that prints its document on standard output, built from the same
  function the server calls (design IF-1): `audit --base`, `complexity` and `duplication` as today,
  and `entry-points`, `explain-export`, `explain-file` and `import-path`. A command's document has no
  `checkout`, `place` or `cut`; the server adds them (ANS-2). The `audit` tool's base when `base` is left
  out (TOOL-1) is the tool's alone: the `audit` command without `--base` keeps printing every finding,
  as yak relies on, and a person names the base. Each command takes `--hand-off <file>` and an
  option for each argument of its tool but `checkout`, named as the argument in lower case with
  hyphens (`--start-line`), taken at most once, in any order; a true-or-false argument, as `all`, is
  an option with no value, true when it is given. A command reads its root as every command does
  (reading spec LIST-1), so it takes no `checkout` option. Session's call.
- **CLI-2** The `audit` command gains `--path` and `--rule`, which narrow its report as TOOL-1's
  arguments do; without them it prints what it prints today. Its document stays the SARIF report
  alone: the server adds `checkout`, `place`, `cut` and `base` around it (ANS-2). `complexity` gains `--path`, and
  `duplication` gains `--path`, `--start-line` and `--end-line`. Session's call: only adds, so yak's
  audit command is unchanged.
- **CLI-3** The new commands exit as `audit` does: 0 when they ran, 1 with the stop's line on standard
  error when they could not, 2 for a command line they refuse. The refusal's list of what the binary
  accepts names them, and `serve`.

### The interface version

- **VER-1** The interface version stays 1: a new command, new options and new tools only add (design
  IF-6). From the release that brings each tool, its name and its arguments' names and meanings are
  fixed under IF-6, and so are its command's name and options; `complexity`'s and `duplication`'s
  drafts end there for their names and options (complexity spec SOLO-5, duplication spec SHOW-5).
  Their documents end their drafts as VER-2 says. Session's call: SOLO-5 left it to this stage to fix
  them, and design IF-6 covers the tools' names and arguments, not what they answer.
- **VER-2** The tools' documents, and the documents of the new commands, are not part of the interface
  version: an agent or a person reads them, and yak parses none. A field may be added at any time; a
  field removed or renamed is said in the release's notes. The `audit` tool's `report` is the
  `audit` command's report, which IF-6 already covers. This holds for the `complexity` and
  `duplication` commands' documents too, whose draft ends here in this way; their findings' property
  bags in the SARIF report stay where `CONTRIBUTING.md` puts them. Session's call.
- **VER-3** `CONTRIBUTING.md`'s "The commands" gains `serve` and the four new commands, and the new
  options of the other three; its paragraphs on interface version 1 say what VER-1 and VER-2 say, and
  drop "a draft until the analyzer's stage 5" from `complexity` and `duplication`. The test that holds
  those paragraphs (`scripts/contributing.test.mjs`) changes to match.

### Checking against fallow

- **FLOOR-1** The explain tools are compared with fallow's matching tools: `explain_export` with
  `trace_export`, `explain_file` with `trace_file`, `import_path` with `trace_import_path` (owner). The
  runs use the dead-code comparison's named repositories and roots (dead-code comparison spec CMP-2,
  `docs/specs/2026-11-15-dead-code-comparison-design.md`), each pinned at one commit on the day the
  comparison starts, with the analyzer and fallow set up for each root as that spec's CMP-3 and CMP-4
  set them up, and fallow at the version yakshaver's pack pins that day.
- **FLOOR-2** The questions, for each root: the exports and the files that the analyzer's audit or
  fallow reports unused, all of them up to 50 of each, and beyond 50 a choice of 50 made evenly
  through their sorted list; 50 more exports and 50 more files chosen evenly through the sorted list
  of each; and 50 pairs of files for the import path, each an entry point both tools list and a file
  chosen evenly from those either tool says the entry points reach, so the choice leans to neither, with 10 more pairs fallow answers as not reachable. Session's call: the reported
  ones are where an agent asks first, and the even choice covers the rest without asking every file.
- **FLOOR-3** What is compared are the facts underneath, not the wording (owner): for a file, the set
  of files importing it, the set of files it imports, whether it is an entry point and whether it is
  reached; for an export, whether it is used and the set of files whose references count; for a path,
  whether one exists and its number of hops. Before the runs, the builder finds out from fallow's
  documentation and a made-up project which imports fallow's path counts (type-only, dynamic,
  re-exports) and writes it in the judged list; a path difference that comes only from that is
  written down, not judged a fault of either.
- **FLOOR-4** Fallow is the floor (owner). Where the two agree, the question is done. Where they
  differ, the code decides: the analyzer must be right, and a wrong answer of the analyzer's is fixed,
  with a fixture that holds the case, before the tool is trusted. Where fallow is wrong and the
  analyzer right, it is written down. Where both are wrong, it does not block, but an attempt is made
  to make the analyzer right, and its outcome is written down.
- **FLOOR-4a** A difference of the same kind as one the dead-code comparison's judged list already
  judged (the same rule of either tool at work) is judged by pointing to that judgment, once checked
  against the code at the new commit.
- **FLOOR-4b** When an explain tool is wrong because the reading under it is wrong (an import not
  followed, a use not seen), the reading is fixed in this item, in the second pull request, with a
  fixture that holds the case, since the owner's floor is that the analyzer must be right where the
  two differ. The fix changes what `audit` finds on the same code; every finding of the dead-code
  comparison's kinds that it changes on FLOOR-1's roots is listed in the judged list beside the fix,
  and the fixtures of the earlier specs pass unchanged, or each change to one is judged against the
  code there too. Session's call, from the owner's answer in the brainstorm ("where they differ, as
  long as yak-analyzer is correct we're good"; "we'd want to tweak to see if yak-analyzer can be
  right").
- **FLOOR-5** The comparison's judged list stays in the item's report folder, never in the repository
  (CONTRIBUTING.md): the pinned commits, fallow's version, per root and tool the counts agreed and
  differing, each difference with its judgment, and each fix with its fixture. The owner reads it
  before the second pull request leaves draft.

### Speed

- **PACE-1** Every tool is timed beside fallow's matching tool, on FLOOR-1's roots and commits and the
  owner's Windows machine: `audit` with fallow's `audit`, `complexity` with `check_health`,
  `duplicates` with `find_dupes`, the explain tools as FLOOR-1 pairs them, and `entry_points` with
  fallow's tool that lists entry points, when the builder finds one (Left to the builder). Both are
  timed through their MCP servers over stdio, from the moment a call is sent to the moment its answer
  is read, with fallow as an agent gets it, its own cache included.
- **PACE-2** Each pair is timed for the first call after the server starts and for warm calls. The
  first call is timed three times for each tool, each from a server started for it, the two tools
  taking turns, with the operating system's file cache and fallow's own cache as a run just before
  left them, as an agent meets them in a session; the median of the three counts. The warm calls are
  five calls straight after a first, whose median counts, as the cold and warm measurements spec defines
  warm (`docs/specs/2026-11-19-cold-warm-measurements-design.md`). The same question is asked of
  both, one for each tool and root: `audit` with the pinned commit's first parent as its base, as
  the complexity spec's VS-6 times it; `complexity`, `duplicates` and `entry_points` with no
  narrowing argument; and each explain tool with the first question of FLOOR-2's even choice for that
  root. Session's call: one question per tool and root keeps the timing to minutes, and the whole
  answers are the slowest ones.
- **PACE-3** The bar is fallow (owner): a tool is too slow on a root where its first call, or its warm
  median, is slower than fallow's there, and it misses the bar when it is too slow on any root. Where
  the two medians are within a tenth of each other, that pair is timed once more in the same way, and
  the second timing decides, so noise alone does not decide a miss. The times, both tools', go in the judged list (FLOOR-5).
- **PACE-4** A tool that misses the bar is written in the judged list and opens a work item for a
  resident cache, bound by design CACHE-2 to CACHE-4, through `yak work open`; this item does not
  build one. Session's call, on the owner's "a resident cache only if a measured call misses the
  bar".

### The two pull requests

- **PR-1** The first pull request holds the server (SRV-1 to SRV-10), the checkout (CHK-1 to CHK-5),
  the answers (ANS-1 to ANS-5), the tools over what exists (TOOL-1 to TOOL-4) and their commands and
  options (CLI-1 to CLI-3), VER-1 to VER-3 for what it adds, and PACE-1 to PACE-4 for its four tools
  (owner).
- **PR-2** The second pull request, stacked on the first, holds the explain tools (TOOL-5 to TOOL-8)
  and their commands, VER-3 for what it adds, the comparison (FLOOR-1 to FLOOR-5) and PACE-1 to PACE-4
  for its three tools (owner).

### Owed outside this repository

- **OWE-1** The design spec's amendment that the complexity spec's SOLO-5 owes: MCP-1's six tools
  become seven with the complexity tool, STAGE-5's "six tools" becomes seven, and SWAP-2's line names
  the tools by the names this spec gives them, including `complexity` for "too complex". It is made
  in yakshaver, through the work item SOLO-5 names or its successor, not here. This item closes only
  once the amendment is made there or written in the judged list as still owed.

## Alternatives considered

- **Only the three tools the reviewer line needs** (audit, complexity, duplicates), the rest later.
  Rejected by the owner: build what the design lists.
- **Keep the reading in memory between calls.** Fast after the first call, but it answers about code
  an agent may have just edited, and a burst of questions is exactly when an agent is editing.
  Rejected by the owner, until a measured call misses fallow's time (PACE-4).
- **The protocol written here, on `serde_json`.** No async runtime and no weekly-moving dependency,
  and the surface used is four requests and two notifications. But each revision of MCP would be this
  repository's to read and follow, and the spec as first written already missed `2026-07-28`.
  Rejected by the owner for `rmcp` (SRV-4).
- **Run calls at once.** Answers a burst faster, but each reading's memory and threads add up, beside
  yak's audit after an edit. Session's call (SRV-6).
- **Check fixtures alone for the explain tools.** Cheaper, but a fixture only holds the patterns
  someone thought of; the audit, complexity and duplication were each trusted only after the
  comparison on real repositories. Rejected by the owner.
- **Agreement with fallow as the bar for the explain tools.** Fallow is wrong in places the dead-code
  comparison found; matching it would copy its faults. The owner chose fallow as the floor instead
  (FLOOR-4).
- **A fixed number of seconds as the time bar** (design SPEED-1's 3 seconds). The owner chose fallow's
  time: the tools replace fallow's, and what an agent loses is what matters.
- **One pull request.** Ties the server and the four tools the swap needs to the slowest part, the
  comparison. Rejected by the owner for a stack (PR-1, PR-2).
- **The explain tools as a new reading pass.** A reading already holds every edge they show
  (`resolved`, `uses`, `entries`); a second pass would be more code to keep in step and could disagree
  with the audit. Session's call (TOOL-8).
- **An audit tool that may run without a base.** `audit` without `--base` exists, but design MCP-1 is
  "the audit against a base", and MCP-1a gives a base whenever one can be found. Session's call
  (TOOL-1).
- **Cutting the command-line forms too.** A person at a terminal can page or filter the output; the
  cut is there for an agent's context. Session's call (ANS-3).

## Risks

- **A fault ends the server for the rest of the session.** Today a panic on the work thread becomes
  the program's exit code (`src/main.rs`). Handled by SRV-8, with a test that a call which panics is
  answered as a tool error and the next call is answered.
- **A stray line on standard output breaks the protocol.** Nothing in the reading prints today; the
  documents are printed by `main`. Handled by SRV-9: the server writes its messages itself, and a test
  checks every line.
- **A first call is slow.** Measurements put a reading at about 1 to 2 seconds warm, about 4 seconds
  for an audit with a base, and 26 to 33 seconds for the first run after a restart of the machine
  (parallel cold reading spec). A host's tool-call timeout may be shorter than the worst of these.
  Handled by measuring the first call beside fallow's (PACE-2, PACE-3); a miss opens the cache's work
  (PACE-4). The server itself starts without reading (SRV-5), so connecting is never slow.
- **A call hangs.** One call at a time means a hung call would block every call after it. Handled by
  SRV-6a: past 120 seconds the call is answered as an error and the next call runs; a second hang
  while the first still runs ends the server, so the host sees it stopped.
- **The hand-off file is read while yak rewrites it.** yak replaces the file whole, so a reader never
  sees half a file (design HAND-3); a call reads either the old file or the new one.
- **A burst of calls waits behind one slow call.** Accepted (SRV-6): each waits at most one reading
  per call ahead of it, and running them at once would compete with yak's audit after an edit.
- **The checkout check is the boundary of what the server reads.** A path outside the repository's
  checkouts must be refused. Handled by CHK-2: git's own list, compared after the file system makes
  both paths canonical, run at each call; and CHK-5 for paths within a checkout. A test refuses a
  folder outside, a folder inside a checkout, and the same checkout written in another case or with
  other separators is accepted, on Windows.
- **Another checkout's hand-off file is missing or stale.** yak writes it at each audit and launch
  (design HAND-3), so it can lag a declaration change in that checkout. Handled by reading it afresh at
  each call (SRV-7) and by CHK-3's notice when there is none.
- **The explain tools are wrong in ways the fixtures do not show.** Handled by the comparison
  (FLOOR-1 to FLOOR-5), before the tools are trusted; real use may still find more, which the owner
  accepts.
- **fallow's tools and the analyzer's answer different questions.** fallow's `trace_export` also
  answers about class members, and credits framework rules; the analyzer knows neither. Handled by
  comparing the facts FLOOR-3 names only, and judging each difference against the code (FLOOR-4).
- **The MCP protocol moves.** Handled by `rmcp`, which follows each revision (SRV-4), and by moving
  its pin on purpose (SRV-4a).
- **`rmcp` moves fast and breaks.** Two majors in six months, and behaviour changes in minor releases
  (3.11.0 refuses methods a server did not advertise; 3.13.0 refuses null fields in a tool call).
  Handled by the exact pin and SRV-4a: a release reaches the server only through a pull request whose
  protocol tests pass.
- **tokio's stdin cannot be interrupted.** A shutdown waits for input to end. Handled by SRV-10, which
  ends the server when its input closes.
- **The design spec's amendment is forgotten.** Handled by OWE-1, which holds the item open.
- **A private repository's name reaches the repository.** The comparison's roots are private in part.
  Handled by FLOOR-5: the judged list stays in the report folder, and fixtures are made-up projects.

## Left to the builder

- The `rmcp` version to pin, its newest release when the plan is written, and how the server states
  the newest protocol version it serves (SRV-3).
- How `rmcp`'s handlers hand a call to the queue and its one worker (SRV-6), and how a cancellation
  `rmcp` passes on reaches the queue.
- The module layout of the server, the queue and the worker, and how a call's thread is joined.
- A way to read a checkout at a root the server works out, with a hand-off file's declarations but
  another root (CHK-3); `reading::working` takes a hand-off file's path and its root today.
- Each tool's description text and its arguments' JSON schemas, within TOOL-1 to TOOL-7.
- The shapes of the fields the server adds, `base` (TOOL-1) and `cut` (ANS-3), and the wording of
  each `cut`'s narrowing line and of each refusal, within ANS-3 and ANS-4.
- The field names of the new documents (TOOL-4 to TOOL-7), within VER-2, following `graph`'s names
  where `graph` prints the same fact.
- Which fallow tool lists entry points for PACE-1, if any; with none, `entry_points` has no time bar,
  and the judged list says so.
- How the comparison drives both servers or their command-line forms (a script in the report folder
  is enough), and how FLOOR-2's even choice is made, as long as it is the same for both tools and
  written in the judged list.
- The fixtures for each tool and for the server's protocol, made-up projects as CONTRIBUTING.md asks.
