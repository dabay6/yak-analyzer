# Several explain questions in one call, answered from one reading

**Status:** draft.

**Work item:** `2026-12-30-mcp-waiting-calls-share-a-reading`. It answers no issue. The item was opened to let
calls waiting in the server's queue share a reading; the brainstorm moved it to this design, and its id and
this file's name stay.

**Amends:** `docs/specs/2026-12-12-mcp-server-design.md` (**the MCP server spec**): the server offers eight
tools, not seven, and CLI-1, CHK-5, SRV-6a, ANS-2, ANS-3, ANS-4, VER-1 and PACE-1 change for the new one
(DOC-3). That spec's text is not edited.

**Builds on:** `main` at `7ce371f`. Every source file and symbol named here is cited as it stands there.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the
yakshaver repository. It adds a tool to those MCP-1 there lists, as a draft outside the interface version
(DOC-1); DOC-4 says what that spec is owed. Its cache requirements, CACHE-1 to CACHE-4, stay unbuilt.

**Names used below.** **The server** is `yak-analyzer serve`, which offers the analyzer's tools to an agent
over MCP, the Model Context Protocol. **A host** is the program that runs the agent and starts the server, such
as Claude Code. **The single tools** are the server's `explain_export` (why an export is used or unused),
`explain_file` (a file's place in the import graph) and `import_path` (how one file reaches another through
imports). **A reading** is one pass over a project's files that finds their imports, where each leads and every
use of an export (`reading::read` in `src/reading.rs`); every call of a single tool makes one and answers from
it. **A stop** is a run that cannot go on, with one line saying why (`Stop` in `src/stop.rs`). **The hand-off
file** is what yakshaver's command, yak, gives the analyzer: which folder to read, and what the project
declares about it. **The root**, and an answer's `checkout`, `place` and `cut`, are as the MCP server spec
defines them; so is **the interface version**, the number that says what yak can rely on. **Notices** are what
a person should know about a run that did not stop it, such as that no hand-off file was given
(`src/notice.rs`). **The builder** is whoever plans and carries out this spec. **The live check** is the run a
person does on the built change, before the owner validates it, to see it work. **The swap** is yakshaver
starting to use the analyzer in place of fallow, the analyzer it uses today.

A choice the owner made says so. Every other choice is the **session's call**, made by the Claude session that
wrote this spec, and the owner rules on it by approving the spec. The owner confirmed the main ones, marked
**confirmed**, when they were played back. The record of the brainstorm is printed by `yak work
brainstorm-show --item 2026-12-30-mcp-waiting-calls-share-a-reading`.

## Intent

An agent exploring the code to see how a change fits, or walking someone through how a purchase is handled,
has several explain questions about the same code (owner). Today each is a call of its own, the server answers
calls one at a time, and each call reads the whole project again. Five questions cost five readings, though
the three tools are only different views of one reading.

This work adds one tool that takes several questions at once and answers them all from one fresh reading.

**Why now.** No agent uses the analyzer's tools yet: they come into use with the swap. So there are no habits
to change, and the first agents to meet the tools will ask in whatever way they offer (owner).

**Why agents may use it.** In the owner's past sessions on one machine, from 2026-08-16 to 2026-12-30, agents
sent 78% of their 86,773 file reads and searches in a message with at least one other. So they often know
several questions at once. Whether they will ask the analyzer this way is not known. It can be counted after
the swap.

**What one reading costs.** On yakshaver, on Linux, a call of a single tool took 0.15 s to 0.17 s through the
server in a trial on 2026-12-29 of the change `main` now holds (pull request #137), and 0.24 s to 0.44 s
through the command on 2026-12-30, on a busy machine, with about 1.4 s of processor time. So five questions in
one call should save four readings, about 0.6 s on Linux, and about 5 s of processor time (estimated). No time
on Windows has been measured for this spec.

## Goals, non-goals and anti-goals

**Goals:**

- An agent asks several explain questions about one checkout in one call, and one reading answers them all
  (owner).
- Five questions in one call are answered sooner than in five calls, on Linux and on Windows (confirmed).

**Non-goals:**

- Sharing a reading among separate calls that wait in the queue. It can follow if counts after the swap show
  such calls waiting together (owner).
- Asking questions of `audit`, `complexity`, `duplicates` or `entry_points` in the same call.
- A command for a person at a terminal (confirmed).
- Keeping a reading, or anything taken from one, after its call is answered.

**Anti-goals,** failures even if it technically works:

- A question that cannot be answered takes the others' answers with it (confirmed).
- A single tool that answers differently, or is slower, than today (confirmed).
- An answer cut short with no word of it.

## Requirements

### Asking

- **ASK-1** The server offers an eighth tool, `explain` (confirmed), listed after the seven. It takes
  `questions`, needed, a list of 1 to 20 questions (the most is confirmed), and `checkout`, optional, as every
  tool does. The whole call is about one checkout. It declares `readOnlyHint` true.
- **ASK-2** A question is an object. Its `ask` is the name of a single tool: `explain_export`, `explain_file`
  or `import_path`. Its other fields are that tool's own arguments without `checkout`, with the same names and
  meanings: `path` and `name`, `path`, or `from` and `to`. One call may mix the three (confirmed). For
  example:

  ```json
  {
    "questions": [
      { "ask": "explain_file", "path": "src/cart/checkout.ts" },
      { "ask": "explain_export", "path": "src/cart/checkout.ts", "name": "placeOrder" },
      { "ask": "import_path", "from": "src/index.ts", "to": "src/payment/charge.ts" }
    ]
  }
  ```

- **ASK-3** The input schema gives a question as one flat object: `ask` with its three values, and `path`,
  `name`, `from` and `to` as strings, each saying which `ask` it goes with. Only `ask` is marked needed there,
  and no other field is allowed. The schema uses no `oneOf`, since not every host is known to pass one on; the
  server checks which fields go together (REPLY-4).
- **ASK-4** The tool's description says that it answers several questions from one reading, that it is the one
  to use whenever there is more than one question, and what the three kinds answer. Each single tool's
  description gains one sentence that points to `explain` for more than one question (confirmed).

### Answering

- **REPLY-1** A call makes one reading, after it arrived, and lets it go once it is answered. It is one call
  under the MCP server spec: it takes its turn in the queue, runs on one thread and has one limit of 120
  seconds. The line for a call over its time says to ask fewer questions at once.
- **REPLY-2** The answer is one JSON document with `interfaceVersion`, `notices`, `checkout` and `place`, each
  once, and `answers`: one entry for each question, in the order asked (confirmed). An entry holds `question`,
  the question as it was given (LONG-3 names one exception), and either `answer` or `error`.
- **REPLY-3** `answer` is the document the question's single tool would answer on the same files, without the
  four fields that stand once at the top, and with a `cut` of its own. The two are the same until something is
  cut (LONG-1).
- **REPLY-4** `error` is one line that says what is wrong with the question. For a path that leaves the root, a
  file the checkout does not hold, a file whose imports and exports the analyzer does not read, or a name its
  file does not export, it is the line the single tool refuses with, cut only as LONG-3 says. For a field that
  is missing, unknown or of the wrong type, it names the field and lists what a question of that kind takes,
  which is not `checkout`. A question that is not an object, or whose `ask` is missing or not one of the three,
  has an `error` that says what a question holds. LONG-3 adds two errors about size. The other questions are
  answered (confirmed).
- **REPLY-5** What can be told without reading the project is checked first: that a question is an object and
  not too long (LONG-3), its `ask`, its fields, and that its paths do not leave the root. Whether the checkout
  holds a file, and what a file exports, is found only from the reading. When no question passes the first
  checks, the project is not read, and the document holds the errors, with the notices that working out the
  checkout gave.
- **REPLY-6** The whole call is refused, as a tool error with one line, when `questions` is missing, is not a
  list, is empty or holds more than 20, when an argument other than `questions` and `checkout` is given, when
  the checkout is refused, or when the reading stops. The line for more than 20 says to ask the rest in
  another call. A document with an `error` in some or all of its entries is not a tool error.
- **REPLY-7** A fault in the analyzer itself, or a run over the limit, is answered for the whole call, as for
  every tool. Neither is a mistake in a question, and an agent can still ask the questions one by one.

### Long answers

- **LONG-1** The limits of the MCP server spec's ANS-3 hold for the whole answer (confirmed): each list keeps
  at most 500 entries, and the text stays under 60,000 characters. The lists that can be cut are those the MCP
  server spec names for each single tool: the uses and the files with imports that cannot be followed of
  `explain_export` (TOOL-5), and the importers, imports and exports of `explain_file` (TOOL-6). `import_path`
  has none (TOOL-7). While it is over, an entry is taken from the end of the list with the most left, among the
  lists of all the answers. So long lists give way first, and short answers stay whole.
- **LONG-2** Each answer's `cut` says how many entries each of its own lists left out, or is `null`. Its line
  on narrowing is the single tool's, and adds that a call of its own may hold more.
- **LONG-3** What cannot be cut may not push the good answers out: the hops of an import path, a file's
  `findings`, an `error`, and the questions given back. Every size in this section is counted as
  `src/serve/cut.rs` counts today, in bytes of compact JSON text.
    - An `error` over 500 is cut there, and ends by saying that it was cut and that the single tool gives it
      whole. One that lists the many names a file exports can be that long.
    - A question over 700 is not looked up: its `question` is `null`, and its `error` says that it is too long.
    - Before any list is cut, each `answer` is measured with its lists that can be cut taken as empty. While
      these sizes add up to more than 25,000, the answer with the largest is replaced by an `error`, which says
      that the answer is too long to share a call and names the single tool to ask. Questions, errors and the
      call's own `notices` do not count here, so neither a bad question nor a project with many notices
      replaces an answer.
    - `src/serve/cut.rs` sets aside 2,000 for the fields added after the cutting; `explain` sets aside enough
      for every answer's `cut`.
    - So 20 questions and errors at their longest take 24,000, the answers' own fixed parts 25,000, and the
      bound holds with room for the cuts. Only `notices` have no limit of their own. Where they are so long
      that the document is over the bound with every list empty, it is sent as it is, as ANS-3 says of a single
      tool.
    - In a call of one question nothing is replaced, and ANS-3 holds as it does for a single tool.

### The documents and the interface

- **DOC-1** The interface version stays 1, since the change only adds. `explain` is a **draft**: its name, its
  arguments, a question's fields and the values of `ask` are not yet part of interface version 1, and may
  change in any release, which says so in its notes. `complexity` and `duplication` had such a draft before. It
  ends by a change of its own, once calls made after the swap have been counted in the hosts' session
  transcripts, as this work's brainstorm counted other tools. The count says how many calls of `explain` held
  more than one question, and how many calls of the single tools came in one message with another. The owner
  then decides whether `explain` is fixed as it is, changed, or taken out. When this work is handed over, the
  owner is asked whether to queue an item for that count.
- **DOC-2** `CONTRIBUTING.md` names the new tool where it lists the server's tools, says what it answers, and
  says, where it lists what interface version 1 covers, that `explain` is a draft. The test that holds those
  paragraphs (`scripts/contributing.test.mjs`) changes to match.
- **DOC-3** This changes the MCP server spec so, for `explain` alone but for the first:
    - Its count of seven tools becomes eight.
    - **CLI-1,** that each tool has a command, and **ANS-2,** that each tool's document is its command's:
      `explain` has no command, and its answers are the documents of the single tools' commands.
    - **ANS-3,** how a long answer is cut: the limits hold for the whole answer, `cut` stands in each answer
      and not at the top, and LONG-3 adds what is done with the parts that cannot be cut.
    - **CHK-5,** that a path that leaves the root is refused as a tool error, and **ANS-4,** that a refused
      argument, path, file or export makes the call a tool error: a mistake in one question is that question's
      `error`, in a normal document (REPLY-4). What refuses the whole call is still a tool error (REPLY-6).
    - **VER-1,** that a tool's name and arguments are fixed from the release that brings it: `explain` is a
      draft (DOC-1).
    - **SRV-6a,** that the line for a call over its time says which arguments narrow it: the line for `explain`
      says to ask fewer questions at once (REPLY-1).
    - **PACE-1,** that every tool is timed beside fallow's matching tool: fallow has none that takes several
      questions, so `explain` is timed as MEAS-1 to MEAS-4 say.

- **DOC-4** Owed in the yakshaver repository, not here: the design spec's list of tools (MCP-1) gains
  `explain`, along with the amendment the MCP server spec's OWE-1 already owes for the seventh; and where the
  swap names the tools for agents, it can name this one, knowing it is a draft. The owner is told of both when
  this work is handed over.

### Proof

- **CHECK-1** A test asks five questions of all three kinds in one call, through the tool's own code over a
  made-up project, and counts exactly one reading (confirmed). It fails if answering a question makes a
  reading of its own.
- **CHECK-2** Through the built server, on a project small enough that nothing is cut, each entry's `answer` in
  such a call, put together with the four fields at the top, equals the document of the matching single call. A
  second such test names another checkout of the repository.
- **CHECK-3** One call holds a good question of each kind and one of every mistake REPLY-4 names. The good ones
  are answered, each bad one has its error, equal to the single tool's where REPLY-4 says so, and the order is
  the one asked. A call with only questions refused before the reading makes none, and its document holds the
  notices of working out the checkout. The line for an `explain` call over its time is tested for REPLY-1's
  words.
- **CHECK-4** Each refusal of REPLY-6 is tested, 20 questions are accepted, and 21 are refused.
- **CHECK-5** Two calls whose answers are too long together are tested, and each stays under the bound of
  60,000. One has 20 questions of `explain_file` or `explain_export` whose answers are all cut, and each `cut`
  counts what its own answer left out and holds the words LONG-2 adds. The other has a few long answers and one
  with short lists, which is whole. An `error` over LONG-3's limit is cut and says so, and a question over it
  gets its error. A call over a project with more than 30,000 of notices still answers its questions, and 19
  bad questions at their longest leave the one good answer in place. In another call, import paths too long to
  fit together are replaced by errors, the longest first, while the lists of the answers beside them keep
  entries, and the whole stays under the bound. The sizes are tested with text that is not ASCII too.
- **CHECK-6** `tools/list` gives the eight tools in order, with ASK-3's schema. Every existing test passes,
  changed only where it lists the tools or their descriptions, or calls a function that has changed. The
  single tools' answers stay the same, byte for byte.

### Speed

- **MEAS-1** The timing is done on Linux and on the owner's Windows machine, through the server over stdio,
  with yakshaver at one recorded commit as the project and its hand-off file given. Each run starts a server,
  makes one `explain_file` call that is not counted, so that the files are in the operating system's cache, and
  then makes the calls it times. There are eight kinds of run: the five questions in one call; the same five as
  single calls; and one call of each of the three single tools, with each of the two builds MEAS-2 names. Each
  kind is run ten times, the kinds taking turns, and the median of the ten counts.
- **MEAS-2** The bar on each machine (confirmed):
    - Five questions, using all three kinds, in one call of `explain` are answered sooner than the same five as
      five single calls sent all at once to the same build. The time runs from sending the first call to
      receiving the last answer. Sent all at once, the five single calls lose no time between them, so this is
      the comparison hardest on `explain`; an agent that writes them one by one waits longer. The record gives
      the seconds saved, not only which was sooner.
    - A call of each single tool is no slower with this work's build than with a build of the `main` commit
      the branch last took in. It is no slower when it is within a tenth, which allows for noise.
- **MEAS-3** A comparison that misses is timed once more, and the second timing decides. One that still misses
  holds the work back, and the owner decides what follows.
- **MEAS-4** The timing is part of the live check. Its script and results stay in the item's report folder
  (`yak work report-folder`), never in the repository. On Windows it runs from a package sent to that machine,
  with both builds, the script and its instructions, and the owner runs it. That machine needs a checkout of
  yakshaver at the recorded commit, and the instructions say how to make one. The package's hand-off file is
  the one used on Linux with `root` set to that checkout and `siblings` to a folder on that machine, both
  absolute paths there, as `src/hand_off.rs` asks. Both Windows builds are release builds of their commits by
  the toolchain `rust-toolchain.toml` pins, made the same way, on that machine or on CI's Windows runner.

## Alternatives considered

- **Share a reading among calls that wait in the queue.** This spec's first draft, which is in the branch's
  history. It works with no change in how an agent asks, but only when calls arrive closer together than one
  reading takes. In the owner's past sessions the median gap between two file reads or searches in one message
  was 0.75 s, longer than a reading, so at least half of such pairs would share nothing. It also makes the
  queue, its time limit and its handling of faults harder to follow. Set aside by the owner until counts after
  the swap show a use for it.
- **Let each single tool take a list.** No new tool to choose between, but one call could not mix the kinds,
  as following a purchase needs, and each tool would have two ways to ask and two shapes of answer.
- **Replace the single tools with `explain`.** Fewer tools, and nobody uses the old ones yet. But their names
  are part of interface version 1 since the release that brought them, v0.19.0, so removing them raises the
  interface version, which yak checks. They can still be removed later, if counts show nobody calls them.
- **Keep the last reading, and check that no file changed.** It holds a project in memory and must check every
  file at every call. The owner dropped that item, `2026-12-29-mcp-hash-checked-cache`.
- **Do nothing.** No recorded session would have gained, but those sessions had no finished tool of this kind
  to use. Rejected by the owner.

## Risks

- **Agents keep asking one question at a time.** Then nothing is gained, and one more tool stands in the list.
  ASK-4's descriptions are the handling there is. Counting calls after the swap tells whether they work, and
  until then the tool is a draft that can be changed or taken out (DOC-1).
- **An agent picks the wrong tool of the eight.** Each still answers correctly: `explain` takes a single
  question too, and the single tools' descriptions name it.
- **Questions that depend on an earlier answer** cannot be asked together. The agent makes another call, as
  today.
- **Many answers crowd each other out.** Handled by LONG-1 to LONG-3: the longest lists give way first, what
  cannot be cut in the answers may fill only 25,000 of the 60,000, and each answer cut or replaced says so and
  how to get it whole.
- **A host checks a call against the schema and refuses all of it for one bad question.** Not checked for any
  host. Accepted: the agent sees the host's message, nothing was read, and it asks again. The other tools'
  schemas are as strict.
- **The gain is smaller than the readings saved.** `explain_export` and `explain_file` each work out the
  project's dead-code findings again (`findings::counted`) for every question. MEAS-2 measures whole answers,
  so it counts this. If it matters, working them out once for a call is left to the builder.
- **Splitting the reading from the answering changes a single tool's answer.** Handled by CHECK-6.

## Left to the builder

- How `explain::document` in `src/explain.rs` is split into a reading and an answer to one question, which the
  commands, the single tools and `explain` all use.
- How CHECK-1 counts readings.
- How `src/serve/cut.rs` is given the lists of several answers.
- The words of the descriptions, within ASK-4, and which five questions MEAS-2 asks.
