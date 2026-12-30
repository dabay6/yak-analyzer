# Waiting explain calls share one fresh reading

**Status:** draft.

**Work item:** `2026-12-30-mcp-waiting-calls-share-a-reading`. It answers no issue.

**Amends:** `docs/specs/2026-12-12-mcp-server-design.md` (**the MCP server spec**), its SRV-6, SRV-6a, SRV-7,
SRV-8, SRV-10, CHK-2 and CHK-3, for the explain tools alone. And
`docs/specs/2026-12-13-entry-points-at-fallow-time-design.md`, its WHERE-1, in the same way. AMEND-1 says what
changes in each. Neither spec's text is edited.

**Builds on:** `main` at `7ce371f`. Every source file and symbol named here is cited as it stands there.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the
yakshaver repository. It covers no new design requirement, and leaves that spec's cache requirements, CACHE-1
to CACHE-4, unbuilt: nothing is kept once the calls that share a reading are answered.

**Names used below.** **The server** is `yak-analyzer serve`, which offers the analyzer's tools to an agent
over MCP, the Model Context Protocol. **A host** is the program that runs the agent and starts the server, such
as Claude Code. **The explain tools** are the server's `explain_export`, `explain_file` and `import_path`; **an
explain call** is a call of one of them. **A reading** is one pass over a project's files that finds their
imports, where each leads and every use of an export (`reading::read` in `src/reading.rs`); every explain call
makes one today and answers from it. **A checkout** is a working tree of the repository. **The hand-off file**
is what yakshaver's command, yak, gives the analyzer: which folder to read, and what the project declares about
it. **A stop** is a run that cannot go on, with one line saying why (`Stop` in `src/stop.rs`). **A fault** is a
panic in the analyzer itself. **The worker** is the thread that takes calls from the server's queue one at a
time (`work` in `src/serve/worker.rs`). **A group** is the explain calls that share one reading; a group may
hold a single call. **A piece of work** is what the worker does at one time: a group, or one call of another
tool. **The root**, and an answer's `checkout`, `place`, `cut` and notices, are as the MCP server spec defines
them; so is **the interface version**, the number that says what yak can rely on in the analyzer's output.
**The live check** is the run a person does on the built change, before the owner validates it, to see it work.
**The swap** is yakshaver starting to use the analyzer in place of fallow, the analyzer it uses today.

A choice the owner made says so. Every other choice is the **session's call**, made by the Claude session that
wrote this spec, and the owner rules on it by approving the spec. The record of the brainstorm is printed by
`yak work brainstorm-show --item 2026-12-30-mcp-waiting-calls-share-a-reading`.

## Intent

An agent exploring the code to see how a change fits, or walking someone through how a purchase is handled,
asks several explain questions about the same code (owner). The server answers calls one at a time, and each
explain call reads the whole project again. So the last of five calls waits for five readings, though the
three tools are only different views of one reading.

This work lets explain calls that are already waiting share one reading, started after they all arrived.

**What it cannot do.** When the server is idle, the first call of a burst starts its reading at once, so the
burst takes at least two readings. Only a burst that waits behind other work can take one. Calls further apart
than one reading takes share nothing. What was measured on 2026-12-30:

- On yakshaver, on Linux, an explain call took 0.24 s to 0.44 s through the command, on a busy machine. A trial
  of resolving imports on several threads, which is now on `main` (pull request #137), took 0.15 s to 0.17 s
  through the server, on 2026-12-29. No time on Windows has been measured for this spec.
- Claude Code 2.1.358 sends a message's calls of read-only tools without waiting for earlier answers, and
  every tool of the server declares itself read-only. Each goes out as the model finishes writing it: 0.09 s
  to 0.15 s apart in one small test with a fast model.
- In the owner's past sessions on one machine, since 2026-08-16, the median gap between two file reads or
  searches in one message was 0.75 s. Agents made 77 calls to fallow and codegraph, a code index, and no two
  of them would have waited together.

The owner chose to build it all the same: support for fallow and codegraph was never fully built out, because
the analyzer looked promising, so the missing history may come from that and not from how agents work. Whether
everyday use gains is not promised here; it can be counted after the swap.

## Goals, non-goals and anti-goals

**Goals:**

- Explain calls that wait together about one checkout are answered from one reading (owner).
- Five calls sent at once, or 0.1 s apart, are all answered sooner than today, on Linux and on Windows (owner).

**Non-goals:**

- Holding a call back in case more arrive (owner).
- Sharing a reading with, or among, `audit`, `complexity`, `duplicates` and `entry_points` (owner).
- Keeping a reading, or anything taken from one, after its group is answered (owner).
- Running two pieces of work at once.
- Making one answer faster to work out from a reading.

**Anti-goals,** failures even if it technically works (owner):

- A stale answer: one from a reading that started before its question arrived.
- A single call that is slower than today.
- One call's fault or refusal that loses the others' answers.

## Requirements

### Which calls share

- **SHARE-1** When the worker takes an explain call, it also takes every other explain call then waiting whose
  `checkout` argument is the same. The three tools share with each other. No call joins a group later, and the
  worker never waits for one to come.
- **SHARE-2** Two `checkout` arguments are the same when both are left out, or when both are given with equal
  JSON values. They are compared as written. One checkout named in two ways, as by its path and by leaving the
  argument out, costs one more reading and never gives a wrong answer. Comparing what they lead to would mean
  running part of a call's work, which can fail, only to form the group.
- **SHARE-3** A group is closed before its checkout is worked out and before its reading starts, so the
  hand-off file and every project file are read after each of its calls arrived. A call that arrives later
  waits for another piece of work.
- **SHARE-4** The next piece of work is always the one that holds the oldest call still waiting. So explain
  calls may pass a call of another tool (owner), but only those that were already waiting when their group was
  formed, and no call can be passed without end.
- **SHARE-5** A call the host canceled is dropped, as today, when its group is formed and again before each step
  of GROUP-1: it gets no answer, and with no call left the reading is not made. One canceled while its own
  answer is worked out is treated as SRV-6 treats a running call: that answer is not sent.

### How a group is answered

- **GROUP-1** A group is worked through in **steps**, one after another: one that prepares, one that reads, and
  one for each answer. Each runs as a whole call does today, on a thread of its own with SRV-6a's limit of 120
  seconds and SRV-8's handling of a fault.
    - **Preparing** checks each call's arguments, then works out the group's checkout and hand-off file once
      (`checkout::asked`), then checks each call's paths against the root. A call refused by its arguments or
      its paths is sent its refusal, the line it gets today, as soon as the refusal is found and before the
      step goes on, so nothing that happens later in the step takes its place. When no call is left, nothing is
      read.
    - **Reading** reads the project once for the calls that are left.
- **GROUP-2** **Answering** works out each answer from that reading, in the order the calls arrived, and sends
  it before the next one is started.
- **GROUP-3** Each answer is, byte for byte, the one its call would get alone on the same files: its document
  with its own `checkout`, `place`, `cut` and every notice, or its own refusal. A refusal found only after the
  reading, as for a file the checkout does not hold, is that call's alone.
- **GROUP-4** A stop, a fault or a run over the limit in the preparing or the reading step is the answer of
  every call in the group not yet answered, each with the text it would get today, unless GROUP-6 ends the
  server; the line for a call over its time is its own tool's. Each call would have met the same trouble with
  the checkout or the reading alone. The checks of arguments and paths look only at the text given, so a fault
  in one is not expected; if one happens, it too answers them all.
- **GROUP-5** A fault or a run over the limit while working out one answer is that call's answer alone, and the
  group goes on with the next, unless GROUP-6 ends the server.
- **GROUP-6** SRV-6a ends the server when a second call runs over its time while the thread of the first is
  still running. A step counts here as a call does, and once, however many calls it answers. So two answers of
  one group that hang end the server, as two calls that hang do today. Even a lone call may take three times
  120 seconds in all, where today it may take one. That is accepted: only a step that hangs should reach the
  limit, as the MCP server spec says of a call, and the steps are apart so that a refusal goes out before the
  reading and a hung answer costs no other call.
- **GROUP-7** The reading and everything taken from it are let go once the group is answered, or, where an
  answer ran over the limit, once the thread left behind ends.
- **GROUP-8** The worker knows only that some calls may share, not what an explain question is. The explain
  commands read and answer through the same functions as the tools, as the MCP server spec's CLI-1 asks.

### The earlier spec and the documents

- **AMEND-1** For explain calls, this spec changes the MCP server spec so:
    - **SRV-6,** that calls run one at a time in the order they arrive: pieces of work run one at a time, in
      SHARE-4's order.
    - **SRV-6a,** the limit on a call: it holds for each step of a group, as GROUP-1 and GROUP-6 say.
    - **SRV-7,** that each call reads afresh: each group does, after its calls arrived. Nothing is kept from
      an earlier group.
    - **SRV-8,** that each call runs on a thread of its own: each step of a group does, and GROUP-4 and
      GROUP-5 say who gets a fault.
    - **SRV-10,** that the server ends after the call running, and drops those waiting: the step running ends
      or reaches its limit, and what it answers is handed on as the running call's answer is today. No further
      step starts, and the group's other calls are dropped with those waiting.
    - **CHK-2 and CHK-3,** that git's list of checkouts and the hand-off file are read at each call: they are
      read once for each group, in its preparing step. WHERE-1 of the entry points spec, that the checkout
      check is still worked out at each call, changes the same way.
- **AMEND-2** Comments in the code that state the old rules are changed to match, and so is the paragraph on
  `serve` in `CONTRIBUTING.md`, which says the hand-off file is read "afresh at each call". The interface
  version stays 1, and no tool's name, arguments, description or answer changes.

### Proof

- **PROOF-1** A test holds one explain call inside its reading while four more explain calls for the same
  checkout queue, using all three tools among the five. It counts exactly two readings (owner), and gets five
  right answers. It drives the tools' own code over a made-up project, not stand-in calls, so it fails if one
  of the three tools reads by itself. No timing decides whether it passes.
- **PROOF-2** With a first call held in its reading, a file is changed and then a second call is sent. The
  second call's answer shows the change.
- **PROOF-3** With the worker held as in PROOF-1, a group queues that holds each explain tool, a refused
  argument, a path that leaves the root, a file that does not exist and a name its file does not export. The
  test counts one reading for the group, and each answer has the same bytes as when its call is sent alone. A
  second such test names another checkout of the repository. A third holds only calls that are refused before
  the reading, and counts none.
- **PROOF-3a** Through the built server, five explain calls written at once, using all three tools, each get
  the same bytes as when sent alone. This test covers the way in and out, and does not say how many readings
  were made.
- **PROOF-4** Tests of the worker hold it busy, queue calls, and check that:
    - of an explain call, an `audit` call and two more explain calls, the three explain calls run as one
      group and the `audit` call runs next;
    - calls with different `checkout` arguments do not share;
    - a call canceled while waiting is dropped and the rest of its group is answered;
    - when working out the second of three answers panics, that call alone gets the fault;
    - when the shared reading panics, every call in the group gets the fault, and the next piece of work runs;
    - when the second of three answers runs over the limit, that call alone gets its over-time line, and the
      first and third are answered;
    - when the shared reading runs over the limit, every call in the group gets its own over-time line, and it
      counts as one overrun;
    - when two answers of one group run over the limit while the first's thread still runs, the server is ended;
    - a call canceled after its group is formed and before its answer is started gets none, and the others are
      answered; when every call is canceled before the reading, nothing is read;
    - when the server is closing while a group is worked through, the step running ends, and no further step
      starts;
    - a call refused in the preparing step has its refusal although a later part of that step panics.
- **PROOF-5** Every existing test passes, changed only where a type or a function it calls has changed.

### Speed

- **SPEED-1** This work's build is timed beside a build of the `main` commit the branch last took in
  (**today's**), on Linux and on the owner's Windows machine, through the server over stdio, with yakshaver at
  one recorded commit as the project and its hand-off file given. Each run starts a server, makes one call
  that is not counted, and then sends the same five explain calls, which use all three tools. The two builds
  take turns, ten runs each for each spacing.
- **SPEED-2** The bar (owner), on each machine. "All answered" is the time from sending the first call to
  receiving the last answer, and the median of the ten runs counts:

  | Calls are sent | Must be |
  |---|---|
  | all at once | all answered sooner than today's |
  | 0.1 s apart | all answered sooner than today's |
  | 0.75 s apart | no slower than today's |

  At 0.75 s apart the sending takes most of the time, so there the median time of a single call, from sending
  it to receiving its answer, is compared instead. It is no slower when it is within a tenth of today's, which
  allows for noise. A row that misses is timed once more, and the second timing decides.
- **SPEED-3** A row that still misses holds the work back, and the owner decides what follows. Five
  calls 0.1 s apart share nothing when a call takes less than about 0.135 s: the last chance to share is when
  the third call ends, and the fifth arrives 0.4 s after the first, so three calls must take at least 0.4 s. If
  that is why the row misses, the record says so.
- **SPEED-4** The timing is part of the live check. Its script and results stay in the item's report folder
  (`yak work report-folder`), never in the repository. On Windows it runs from a package sent to that machine,
  holding both builds, the script and its instructions, and the owner runs it. That machine needs a checkout of
  yakshaver at the recorded commit, and the instructions say how to make one. The package's hand-off file is the
  one used on Linux with its `root` set to that checkout, so both machines read with the same declarations.

## Alternatives considered

- **Drop the item.** The session recommended it, since no recorded calls would have shared a reading. Rejected
  by the owner, for the reason under Intent.
- **Hold each call for a moment to gather more.** At a gap of 0.75 s it would take a wait longer than a whole
  reading to gather anything, and every single call would pay it. Rejected (owner).
- **Take several questions in one call,** as a list of files or exports. It would share a reading whatever the
  gap between calls, but only when the agent thinks to ask that way, and it changes the tools' arguments and
  answers, which this work does not. It does not replace this work or stand in its way, so it is left for an
  item of its own.
- **Keep the last reading, and check that no file changed.** It would also help calls made one after another,
  but it holds a project in memory and must check every file at every call. The owner dropped that item,
  `2026-12-29-mcp-hash-checked-cache`, for this one.
- **Run explain calls at the same time.** Each would still read the whole project, at about 1.4 s of processor
  time a call (measured on yakshaver, on Linux with 16 threads, on 2026-12-30, on the brainstorm record),
  beside yak's own audit after an edit. The MCP server spec rejected it for that reason.
- **Let a call join a reading that has started.** It would help calls spread further apart, but a file could
  have changed after it was read and before the question came, so the answer could be stale. Rejected.
- **Share only among explain calls next to each other in the queue.** It would keep SRV-6's order whole. But
  one `audit` between them would cost a second reading, and the `audit` call is delayed only by the time to
  work out the answers that join. Rejected (owner).
- **Let every tool share.** `audit` reads a base commit as well, and `duplicates` and `entry_points` have
  readings of their own that leave parts out. Rejected (owner).

## Risks

- **A stale answer.** Handled by SHARE-3: a group closes before anything is read. PROOF-2 tests it.
- **Calls fail together that failed apart.** A stop or fault in the shared reading now answers the whole
  group. Each call would have met the same one, unless a file changed in between; the agent can ask again.
- **One slow answer holds back the others.** Handled by GROUP-2, which sends each answer when it is ready, and
  by the limit on each step: an answer that hangs costs the calls behind it that time, and not their answers
  (GROUP-5).
- **The gain is smaller than the readings saved.** `explain_export` and `explain_file` each work out the
  project's dead-code findings again (`findings::counted`) for every answer. SPEED-2 measures whole answers,
  so it counts this. If it turns out to matter, working them out once for a group is a change of its own.
- **Everyday use never makes a group.** Accepted by the owner. The cost is then the code this adds.
- **A reading cannot be shared between threads.** It can: a scratch copy of `main` at `7ce371f` that asks the
  compiler for `Reading` to be `Send` and `Sync` compiles.
- **More memory is held.** No: one reading exists at a time, as today, apart from one left behind over the
  limit, which SRV-6a already allows.

## Left to the builder

- How a call says it may share and with which, and the shape of the worker's queue.
- How the three kinds of step are split in `src/explain.rs` and
  `src/serve/tools.rs`.
- How PROOF-1 and PROOF-2 count and hold a reading. One way is to pass in the function that reads, as `work`
  is already given `overran`.
- Which five questions SPEED-1 asks, and the timing script.
