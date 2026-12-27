# yak-graph, first slice: what a change affects, across projects and languages

**Status:** draft.

**Work item:** `2026-11-30-yak-graph`. It answers no issue.

**Amends:**

- `docs/specs/2026-11-11-reading-a-project-design.md` (**the reading spec** below), its RUN-1 (a new
  command), RUN-6 and RUN-6a (the analyzer may start the reader programs a hand-off file names) and
  HO-1 to HO-3 (a second hand-off format).
- `README.md`, its "It only reads", "TypeScript and JavaScript only" and "Analyze other languages"
  lines (AMD-1).

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository (**the design spec** below). This work goes against three of its
statements, which the owner set aside for it, and owes the design spec an amendment for each (OWED-1):
the non-goal "C#, Python or any language beyond TypeScript and JavaScript"; AN-3 (the file kinds read)
and AN-6 (the one program it may start is `git`); and HAND-2 and HAND-3 (one hand-off file per
checkout). It keeps AN-5 (the same results whether dependencies are installed or not), AN-7 (it does
not guess through what it cannot read), HAND-4 (the engine passes declarations as data), HAND-6 (the
format version is the engine's), CACHE-1 (no cache between runs until a measurement calls for one;
FRESH-1) and the anti-goal against a plugin registry (RULE-1).

The requirement IDs are this spec's own. A reference to another spec's ID always names that spec.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-11-30-yak-graph`). Everything else not
taken from the design spec or an earlier spec of this repository is the **session's call**: the
session that wrote this spec decided it, and the owner has not ruled on it.

## Intent

A developer planning a bug fix or a feature needs to know what else a change affects, and in the
projects that matter most, the answer crosses repositories and languages (owner). A typical shape: a
React front end keeps its API's routes as string constants and calls them through an HTTP client; a C#
API in a second repository declares those routes, sends each request through a mediator to a handler,
and the handler's repository runs a stored procedure by name; the procedure is a `.sql` file in a SQL
Server project in a third repository. Changing that procedure affects the front end, and nothing today
says so.

The tools in reach don't answer it. The analyzer reads one TypeScript or JavaScript checkout. The code
graph tools yakshaver's pack installs, codegraph and graphify, build one graph per repository, and are
installed but read by nothing; when an earlier tool of the owner's merged one such tool's per-repository
graphs for a whole workspace, none of the links in the merged graph crossed a repository. The links
that matter are not references a compiler sees: a route string in one language matched to a route
template in another, a procedure name in a C# string matched to a `CREATE PROCEDURE`, a package one
project publishes matched to another's dependency.

The brainstorm traced one such chain end to end in the motivating repositories (on the work item's
record) and found every hop statically findable, each by a different rule, one of them a convention of
the company's own code rather than of a framework. That decides the design's shape:

- **Readers report facts; rules make links.** A reader per language reports what is in the code:
  files, declarations, references, and string constants with where they are used. Rules, which are
  pack data, turn facts into link ends, and the core matches the ends (owner: link rules are pack
  data, not code in the readers).
- **A reader is a separate program per language,** written with that language's best tooling and
  speaking a protocol with the analyzer, so adding a language needs no analyzer release (owner). The
  cost the owner accepted: a reader needs its language's runtime, which a developer who clones a
  project to work on it has anyway, and a project whose reader cannot run is skipped and named, never
  silently (owner).
- **One graph per store.** The graph spans every project yakshaver tracks in one memory store,
  across the GitHub organizations that store covers, and never across stores (owner).

This item is the first slice of that design (owner): the graph core, the reader protocol, the C# and
SQL readers, the TypeScript reading behind the same interface, the link rules, and the impact question,
proven on a chain of that shape. Later items, already opened: a viewer that draws the graph
(yakshaver); the Python and Rust readers (this repository); retiring codegraph and graphify from the
pack once yak-graph is proven against them (yakshaver's content pack).

Terms:

- **yak**, **the engine**, **the pack** and **the hand-off file** are as the complexity spec
  (`docs/specs/2026-11-21-complexity-findings-design.md`) defines them. **A pack** is any of
  yakshaver's content packs; **the generic pack** is the one every project installs, and **an
  organization's pack** is one a company's repositories install in their own `yak.json`.
- **A store** is one of yakshaver's memory stores: a separate place yakshaver keeps its notes, work
  items and settings in, synced on its own, such as one for personal repositories and one for a
  company's. Each store lists the GitHub owners (users and organizations) whose repositories belong to
  it, and a project belongs to the store that lists its repository's owner.
- **A project** is a repository yakshaver tracks (registered with `yak project add`), read from one
  checkout (SCOPE-3).
- **yak-graph** is the name of this whole piece of work, not of a command. The analyzer's existing
  `graph` command is unchanged and unrelated: it prints one checkout's module graph.
- **A reader** is the part that reads one language's files and reports facts (READ-1). **An external
  reader** is a separate program; **a built-in reader** is inside the analyzer.
- **A fact** is one thing a reader reports about the code (FACT-1). **A link end** is a fact a rule has
  given a link meaning, such as "declares the HTTP route `GET items/{}`" (RULE-2). **A link** joins two
  places: a reference a reader reports, or two link ends the core matched (LINK-1).
- **A place** is a project, a file in it, and optionally a symbol in that file, with a line.
- **Impact** of a place is every place that depends on it, directly or through other places (IMP-1).
- **The motivating repositories** are the three private repositories the brainstorm traced the chain
  in. They are named only on the work item's record, never in this repository (CONTRIBUTING.md, "No
  private names").

## Goals, non-goals and anti-goals

**Goals:**

- Given a file, or a symbol in one, the analyzer lists every place in the store's projects that the
  change affects, across repositories and languages, with the chain by which each was reached (owner).
- On a made-up chain of the motivating shape, the impact of the stored procedure reaches the front
  end's route constant and the files that use it (owner: the proof of the first slice).
- Every answer says what it could not see: projects skipped and why, with the fix; links that are
  ambiguous, with their candidates; and places where a link is made at run time, as unknown (owner,
  for skipped and unknown; session's call, for ambiguous).
- Adding a language is adding a reader program and pack rules, with no analyzer release (owner).
- C# and SQL readers, and the existing TypeScript and JavaScript reading behind the same reader
  interface.

**Non-goals:**

- The viewer. It is its own item, after this one (owner: drawing matters only once the question can
  be answered).
- The Python and Rust readers. Their own item (owner). The Rust reader will be built in (owner); this
  item only proves that a built-in reader fits the interface, with TypeScript.
- A Go reader. Not in the next group (owner).
- Retiring codegraph and graphify. Their own item, once yak-graph is proven against them (owner).
- Running the analyzer without yakshaver. Wanted later, not in this work (owner); this work keeps it
  possible by passing everything through the hand-off file (HO-1).
- A resident analyzer or resident readers, and refreshing the graph on yakshaver's events. The graph
  is brought up to date when it is asked a question (FRESH-1). Session's call.
- A C# reader that loads projects through MSBuild, restores packages, or resolves types from NuGet
  packages (owner: source-only first; a full load later only if the source-only graph misses links
  the owner cares about).
- Reading third-party code. A reference into a package is a leaf named external (owner).
- A project's own link rules in its `yak.json`. A convention one company uses lives in that company's
  pack, which its repositories install already (session's call, from the idea review). A one-off
  convention of a single project has no home in this work.
- A graph across stores (owner).
- Off-the-shelf indexers (SCIP and the like) as readers: none records string constants with where
  they are used, or framework meaning, which is what the links are made of (session's call, applying
  the owner's test: use one only if it gives everything needed).

**Anti-goals,** failures even if it technically works:

- "Nothing else is affected" read off a graph that left something out: a skipped project, a reader
  that failed, a cut answer, or a link made at run time. Every answer carries what it could not see.
- One link chosen silently where several match. A wrong link hides the right one.
- A rule compiled into the analyzer that a pack could state: a framework's method name, a company's
  property name, a folder layout.
- One store's code in another store's graph.
- A reader that runs a project's code, writes inside a checkout, or uses the network.
- Committed text naming the motivating repositories, their organizations, packages or paths, or
  copying their code.

## Requirements

### Scope: which projects, from which checkout

- **SCOPE-1** A graph spans every project of one store, and only that store's (owner). The engine
  decides which projects those are and lists them in the hand-off file (HO-2); the analyzer reads what
  it is given and no other folder.
- **SCOPE-2** A repository that is not registered with yakshaver is not in the graph. Session's call:
  registering is how yakshaver knows a repository exists.
- **SCOPE-3** Each project is read from its registered checkout. When the question is asked from a
  worktree, that worktree stands in for its own project's checkout (session's call). The engine makes
  the substitution, by writing the worktree's folder as that project's root in the hand-off file
  (OWED-1); the analyzer reads the root it is given. So the engine writes one format 2 file for each
  store and asking checkout, under `~/.yak/`, outside every checkout, written whole (written aside,
  then renamed into place) before each question, as design HAND-3 writes a checkout's file; two
  sessions asking from different worktrees never share a file. Every answer
  names, for each project it read, the folder, the commit, and whether the folder had changes not
  committed (IMP-5).

### The hand-off file, format 2

- **HO-1** Everything yakshaver gives yak-graph crosses one boundary, the hand-off file: the projects,
  their declarations, the readers and the rules (session's call, so a later run without yakshaver
  needs only a hand-off file from elsewhere). The analyzer gains hand-off format 2 and keeps reading
  format 1; `interface` lists both. Format 2 is written as a JSON Schema in this repository's
  `tests/hand-off/`, beside format 1's copy, and owed to yakshaver as its home (OWED-1). Session's
  call: the design spec's HAND-6a gives format 1's schema a home in yakshaver that is not on its main
  branch yet, and the analyzer's tests already hold a copy.
- **HO-2** A format 2 file is one JSON object with:
  - the format version, 2;
  - the store's name, which answers print and nothing else uses;
  - the projects: for each, an id, the checkout's root, the folders yak's detection looked in and
    whether its limit cut them short (as format 1 carries them; the built-in reader needs them for
    workspace packages), its stacks, each with its interface version and its declarations, the
    pack's apart from the project's, as format 1 carries them (the reading spec's HO-2), and the rules
    (RULE-1) that apply to it, each with the name of the pack that states it (RULE-7);
  - the readers (READ-4), each with its name, version, extensions, the runtime it needs (as ".NET 10
    runtime"), the kinds of declaration its files supply that link ends match (LINK-6), the command that
    starts it and the command that updates it, or why it cannot be
    started with the fix (SKIP-2). An
    entry may name a language for which no reader exists yet: its extensions and, in place of a
    command, that reason (SKIP-2). The built-in reader has no entry: it takes the extensions the
    existing reading takes (the script, Vue, MDX and HTML files), and an entry that names one of those
    is refused (HO-3); it also takes `package.json`, the tsconfig files and the workspace list by
    name, whatever entry names `.json` or `.yaml`, and those files are never given to another reader.

  A project's id is `<owner>/<repository>`, the repository's GitHub owner and name, or
  `<owner>/<repository>#<label>` when yakshaver registered the checkout with a label (`yak project add`
  takes one to tell two checkouts of one repository apart). Ids are unique in a file. Session's call.

  Format 1's base commit and its siblings folder have no place in format 2: an impact question compares
  with no base, and format 2 is one file for a store, not one per checkout. Session's call.

  A field the analyzer does not know is ignored (design HAND-2). `impact` and `links` use only the
  declaration that changes what is read, `data` (the reading spec's KEY-4), combined as the reading
  spec's KEY-3 combines it; a file declared data is not in the graph. Every other declaration key the
  analyzer knows (the entry-point, complexity, duplication and `unreported` keys, which the audit
  and the `complexity` and `duplication` commands use) is checked as the reading spec checks it and
  otherwise ignored. Session's call: one format for
  a project's declarations, whichever command reads them.
- **HO-3** The analyzer checks a format 2 file in the reading spec's order (it can be read, its format
  version, the shape of each field, each stack's interface version), and a fault stops the run with
  the reading spec's lines. A rule whose shape is wrong stops the run, naming the pack that states it
  and the rule's position, as a declaration that is wrong does (the reading spec's KEY-2). Session's
  call: a wrong rule would otherwise drop links silently. So do two readers that take the same
  extension, naming both, and two projects with the same id.
- **HO-4** The commands that read one checkout (`graph`, `audit`, `complexity`, `duplication`) refuse
  a format 2 file, and `impact` and `links` refuse a format 1 file, each with one line naming the
  format it was given and the one it takes, as a run that cannot go on: exit 1 (the reading spec's
  RUN-3), since the command line was right and the file is wrong. Session's call: format 2 describes a
  store, format 1 a checkout.

### Readers

- **READ-1** A reader reads one language's files in one project and reports facts (FACT-1). It
  reports what is in the code and nothing about what a link means: no knowledge of a framework's
  routes, a mediator or a stored procedure call (owner: link rules are pack data, not code in the
  readers).
- **READ-2** An external reader is a separate program that speaks the reader protocol (PROTO-1 to
  PROTO-6) on its standard input and output (owner).
- **READ-3** The existing TypeScript and JavaScript reading is a built-in reader: it produces the same
  facts, in the same shape, through the same interface inside the analyzer, without a process
  (owner, for the Rust reader to come; session's call, for TypeScript, which proves the interface takes
  a built-in reader before Rust needs it).
- **READ-4** Which reader reads which files is data in the hand-off file: each reader has a name, a
  version, and the file extensions it takes (session's call). The analyzer lists each project's files
  as it lists them today, through git (the reading spec's file list), and gives each reader the files
  whose extensions it takes, comparing extensions without regard to letter case. A file no reader
  takes is not in the graph. A reader reads only the files
  it is given, from the project's root.
- **READ-5** A reader never runs the project's code, never writes inside a checkout, never uses the
  network, and starts no program. That holds for the C# and SQL readers built here, which this
  repository tests (TEST-6); the analyzer cannot enforce it on a reader it starts, and says so
  (AMD-1). Session's call.
- **READ-6** The analyzer may start the external readers the hand-off file names, and no other
  program besides `git` (amending the reading spec's RUN-6). It starts each with the command the file
  gives, with no shell, in the folder that holds the hand-off file (outside every checkout, since one
  reader process reads many projects and each `read` request names its project's root), with the
  environment the analyzer was started with. The command is the runtime's host and the reader's own
  file (as `dotnet <path of the reader's .dll>`), which the engine works out from where it installed
  the reader (OWED-1), never a package manager's launcher script, which would start a shell and a
  second runtime. Session's call.

### The reader protocol

- **PROTO-1** The protocol is a session: one reader process may read many projects, one after
  another, so a reader that stays running is possible later without changing the protocol (session's
  call, from the idea review). In this slice the analyzer starts each reader at most once per run.
- **PROTO-2** Each message is one JSON object on one line, UTF-8, on the reader's standard input (from
  the analyzer) or standard output (from the reader). The reader's standard error is free text, kept
  by the analyzer and shown only when the reader fails (SKIP-3); the analyzer reads it as it comes, so
  a reader never blocks on it, and keeps only its last 20 lines. The facts of a `read` that fails or
  times out are discarded whole. Session's call.
- **PROTO-3** The session opens with the analyzer's `hello`, giving the protocol version; the reader
  answers with its own `hello`: the protocol versions it speaks, its name and version, and the
  extensions it reads. A reader that speaks none of the analyzer's versions, whose name or version
  differs from what the hand-off file says, or that does not read every extension the hand-off file
  gives it, is a failed reader (SKIP-3). The hand-off file's extensions decide which files it is given
  (READ-4); the reader's own list is only checked against them. Protocol version 1 is this
  spec's.
- **PROTO-4** A `read` request gives a project's root and the paths of its files the reader takes,
  relative to the root. The reader answers with its facts (FACT-1) and then `done`, or with `failed`
  and one line saying why, which the analyzer shows (SKIP-3). A file the reader cannot parse is
  reported as a fact of its own, with the reason, and the rest of the project is still read
  (FACT-5).
- **PROTO-5** A `shutdown` request ends the session, and the reader exits. The analyzer sends it when
  it has read every project the reader takes.
- **PROTO-6** The protocol, its messages and the facts' shape are written as a JSON Schema in this
  repository's `tests/reader/`, and the readers' tests check what each reader prints against it (TEST-6). Session's
  call.

### Facts

- **FACT-1** A reader reports, for each file it was given:
  - **declarations:** each symbol the file declares, at the reader's level of detail (FACT-2), with
    its kind, its name, the name of the symbol it is declared in, and its line;
  - **references:** each use of a symbol, from the symbol it is in (or the file, outside any symbol)
    to the symbol it names, resolved where the reader can resolve it (FACT-3), and, when the use is
    an argument of a call (as `new GetItem(id)` passed to `Send`), that call's name and the
    argument's position;
  - **string uses:** each string constant the code uses, with its value and where it is used: as an
    argument to a call (the called method's or function's name, the argument's position, and the
    call's receiver when the receiver is the result of another call in the same method, directly or
    through a local variable assigned once from it: that call's name, its string arguments, and its
    own receiver in the same way, so a chain such as `app.MapGroup("/v1").MapGroup("/items")` is
    reported whole); as an attribute's argument (the attribute's name, and the argument's position or
    name, as `[HttpGet("items")]` or `[Route("api/items")]`); as a named argument; as a value assigned
    to a member, in an assignment or an object initializer (the member's name, as `CommandText`); or
    as the value of a declared constant, local assigned once, property or object member (that
    symbol); and in every case the symbol it is in, whose references then say what else
    that symbol uses (FACT-4, RULE-5);
  - **type relations:** for a type, the types it implements or extends, with their type arguments;
    and for a member, the interface or base member it implements or overrides.
- **FACT-2** The level of detail differs by language (session's call): C# reports types and their
  members (methods, properties, fields, constants); SQL reports schema objects (procedures, functions,
  views, tables, types); TypeScript and JavaScript report files and their exports, as the existing
  reading does, with every string use FACT-1 lists; a member value of an exported object is a string
  use of that export. The string uses are new work: the existing reading keeps string literals only for
  import specifiers.
- **FACT-3** A reference a reader cannot resolve is reported with the name it was written as. A name
  that resolves to nothing in the project but belongs to a package the project's files list (a C#
  `PackageReference`, a `package.json` dependency) is a reference to an external symbol, named with
  the package where the project's files say which (owner: a reference into a NuGet package is still
  reported). Third-party code is never read (owner).
- **FACT-4** A string constant built from other constants (a `const` made of two constants, a C#
  `nameof`, a property returning a constant) is reported with its value when the reader can work it
  out from the project's own code, and as not constant otherwise. A string built from constant text
  and run-time values (an interpolated string such as `$"items/{id}"` or a template literal such as
  `` `items/${id}` ``, or a concatenation) is reported as a template: its constant parts, with a hole
  for each run-time part. A call argument that is not a constant and not such a template (a variable,
  a value from run time) is reported as a string use with no value. Session's call: a template is what
  lets most calls with a parameter match a route (LINK-2), and a use with no value is what lets a rule
  mark a place where a link is made at run time (LINK-5).
- **FACT-5** A file that does not parse gives a fact saying so, with the reader's reason, and every
  answer that reads its project names it (IMP-5). Unlike the audit (design AN-7), it never stops the
  run: an impact answer with one file missing and named is more use than none. Session's call. Under
  `impact` and `links`, the built-in reader's faults that stop an audit (the reading spec's RUN-4)
  change in the same spirit: a source file that does not parse or cannot be read (RUN-4's item 12) is
  this fact; a `package.json`, workspace list or tsconfig that cannot be read or holds a field of the
  wrong form (items 8 to 11) skip the project's TypeScript and JavaScript files, with RUN-4's line as
  the reason (SKIP-1); a project root that is not in a git work tree or where git fails (items 7 and 7a)
  skips the project whole, since every reader's files are listed through git (READ-4). The hand-off file's own faults and git that cannot be started (items 1 to 6) still stop
  the run.
- **FACT-6** Each project also gives package facts: the packages it publishes (name and version) and
  the packages it depends on (name and range), from the files each ecosystem uses (`package.json` for
  npm; for NuGet, each `.csproj`'s `PackageReference` items, and the package it publishes, named by its
  `PackageId` property, or by the project file's name when it sets none, as NuGet does, and versioned
  by its `Version` property when it sets one, and publishing nothing when `IsPackable` is `false`;
  `package.json`'s `private`, which marks a package not published), read as text, never evaluated
  (owner: package links are found, not declared). The built-in reader gives npm's from the existing
  reading's packages, which gain the `version` and `private` fields of `package.json`
  (`src/packages.rs` keeps a package's name and dependencies today, neither of those); the C# reader gives NuGet's.

### The C# reader

- **CS-1** The C# reader is a .NET program on Roslyn (`Microsoft.CodeAnalysis.CSharp`), source-only
  (owner): it builds one compilation per C# project from that project's `.cs` files, with references
  only to the assemblies of the .NET runtime it runs on (its trusted platform assemblies). Types from
  any other framework, ASP.NET Core's included, are unresolved and named as written (FACT-3), which is
  what the rules match on (RULE-1). It does not load MSBuild, restore
  packages, or evaluate any project file.
- **CS-2** Its extensions are `.cs`, `.csproj` and `.props` (the pack's reader entry names all three;
  OWED-2), so it is given the `Directory.Build.props` and `Directory.Packages.props` files below. It
  finds a C# project from each `.csproj` file among the files it is given, read as XML
  text: the project's `.cs` files are those under the `.csproj`'s folder and not under a deeper
  `.csproj`'s folder, leaving out `bin` and `obj`, as an SDK-style project globs them by default; a
  `ProjectReference` adds the referenced project's declarations to the compilation; a
  `PackageReference` names a package (FACT-3, FACT-6). What the SDK adds by default is added as the SDK
  adds it: with `ImplicitUsings` on, the global usings of the SDK the `.csproj` names (the plain SDK's
  and the web SDK's lists, which the reader holds); `<Using>` items as global usings. The
  `Directory.Build.props` files in the project's folder and above it, up to the root, and a
  `Directory.Packages.props` there, are read as text for the same properties and items, and for
  central package versions (`PackageVersion`). A `Compile` item that adds or removes files, a
  condition, or an import is not followed, and the project's facts say so once. Session's call:
  SDK-style defaults are what the C# projects the brainstorm looked at use, and anything more is
  MSBuild evaluation, which CS-1 rules out. A global using that is missing still leaves the project's
  own types unresolved; each name the reader could not resolve is a fact (FACT-3), and the answer
  counts them for each project (IMP-5).
- **CS-3** A symbol from a type the compilation cannot resolve (one from a package) is reported as
  FACT-3 says, by the name it was written as, with the namespaces its file's `using` directives name as
  candidates; none is picked as its namespace (design AN-7: it does not guess). Session's call.
- **CS-4** A generic type's type arguments are kept in type relations and in references (a type that
  implements `IHandler<GetItem, Item>` relates to `GetItem` and `Item`), since a mediator's dispatch is
  found through them (RULE-4).

### The SQL reader

- **SQL-1** The SQL reader is a .NET program on Microsoft's T-SQL parser
  (`Microsoft.SqlServer.TransactSql.ScriptDom`). It reads `.sql` files only. Session's call: a SQL
  Server database project is a folder of `.sql` scripts; the `.sqlproj` adds nothing the links need.
- **SQL-2** It declares each schema object a script creates or alters (procedure, function, view,
  table, type), named by schema and name, with `dbo` when the script names no schema; and it reports a
  reference from an object to each object its body names: a table read or written, a procedure run, a
  function or view used. Names compare without brackets and without regard to letter case, as SQL
  Server compares them by default. A three-part name's database is kept on the reference, and the
  reference matches by schema and name; a synonym is declared as an object and not followed to what
  it names. Session's call.
- **SQL-3** A procedure run with a name that is not a constant (`EXEC (@sql)`, `sp_executesql` with a
  built string) is a string use with no value (FACT-4).
- **SQL-4** The C# and SQL readers are separate programs, one per language, and may share a .NET
  library for the protocol. Session's call: one reader per language is the shape the owner chose, and
  the Python and Go readers will not share a runtime with them.

### Rules: pack data that turns facts into link ends

- **RULE-1** A rule is pack data in the hand-off file. Its kind is one of a fixed set the analyzer
  knows (RULE-2 to RULE-5), and everything else about it, method names, property and interface names,
  file globs, the HTTP method a call name means, is the rule's data (owner: link rules are pack data).
  The analyzer names no framework, library or company convention. A type or member name in a rule
  matches a symbol's simple name when the rule gives no namespace, and its full name when it gives
  one; a generic type is named without its type arguments and matches every arity unless the rule
  gives one (as ``IHandler`2``). An unresolved name (FACT-3) matches when its last part is the rule's
  simple name and, when the rule gives a namespace, that namespace is among its candidates (CS-3).
  Session's call for the fixed set of
  kinds: each kind is a general way facts become a link end, as a declaration key is a general way a
  file becomes an entry point; a new kind is an analyzer change, a new framework is not.
- **RULE-2** **HTTP route** rules make route ends. A route end has an HTTP method (or any) and a path
  template. A rule says which string uses are route templates: the argument at a given position of
  calls with given names, each name with its HTTP method (as `MapGet` with GET), or an attribute's
  argument (below). It may add prefixes, from the sources below:
  - **a group type:** a type that implements or extends a given type supplies a prefix, the value of
    its property or constant with a given name. The rule says which routes the prefix joins: those
    mapped in types of the same namespace as the group type, or those mapped in types nested inside
    it (declared within its body);
  - **an attribute:** an attribute with a given name on a method supplies the route template from a
    given argument, with its HTTP method (as `HttpGet`); the same attribute, or another named one, on
    the method's type supplies a prefix (as a controller's `Route`);
  - **a group call:** a call with a given name (as a framework's `MapGroup`) supplies its string
    argument at a given position as a prefix, joined to the routes mapped on the value the call
    returns, as the receiver chain FACT-1 reports shows.

  A group type's namespace prefix joins routes in that namespace only, not in namespaces nested under
  it. Session's call.

  A route under several prefixes takes them all, outermost first: a group type's, then each group
  call's along the receiver chain from the outermost call in, or an attribute's on the type before
  one on the method. Session's call: the type-and-namespace
  source covers the organization's convention the brainstorm met, and the call-receiver source the
  framework's own route groups; a route mapped on a value passed between methods takes no prefix, and
  matches nothing (Risks).
- **RULE-3** **HTTP call** rules make call ends. A call end has an HTTP method (or any) and a path. A
  rule says which string uses are request paths: the string values of an object a given export holds,
  of members of types with given names, or of constants in files matching given globs, or the
  argument at a given position of calls with given names, each with its method. A call end made from a
  constant or a member value, which says nothing about the method, has the method any unless the rule
  gives one; any agrees with every route method (LINK-2), and LINK-5 still judges it exact when every
  route it matches is in one project. In TEST-1 the front end's route constant has the method any and
  matches the API's one GET route of that path, so its link is exact.
- **RULE-4** **Dispatch** rules make a link the code makes through a mediator. A rule names a generic
  type and the position of its message type argument: a type that implements it handles that message
  type, and every place that references the message type reaches the handler type and its handling
  members (IMP-1). A place that references
  the message type through a call with a given name (as `Send`) may be required, so that a mere
  mention does not count; the rule says, and the reference's call (FACT-1) shows it. The rule also
  names the handling methods (as `Handle` and `HandleAsync`): a handler's members with those names are
  its handling members, which is how they are found when the generic type comes from a package and
  is unresolved, so that no interface member can be seen. Session's call.
- **RULE-5** **Procedure** rules make procedure-call ends. A rule says which string uses name a
  procedure: the argument at a given position of calls with given names; a value assigned to a member
  with a given name (as `CommandText`), when the same method's references include a given symbol; or a
  string constant used in
  a method whose references (FACT-1) include a given symbol (as a `CommandType.StoredProcedure` member,
  which is how the motivating code marks a procedure call). In the second form only a constant shaped
  like an object name counts: one or two names joined by a dot, each a SQL identifier, bracketed or
  not, with no spaces (`[bp].[get_item]`, `dbo.get_item`, `get_item`). Unknown procedure-call ends come
  only from the first form: a string use with no value (FACT-4) at the argument position a rule names.
  Session's call: without the shape, every message and parameter name in such a method would be a
  procedure call that matches nothing. The procedure's ends on the declaring side are the SQL
  reader's procedure declarations, with no rule.
- **RULE-6** Package links need no rule: a project that depends on a package another project of the
  graph publishes links to it (FACT-6, LINK-4). Owner: found, not declared.
- **RULE-7** A rule applies to the facts of the projects the hand-off file lists it under (HO-2). The
  engine lists a pack's rules under every project that installs that pack: the generic pack under
  every project, an organization's pack under the projects whose `yak.json` installs it (OWED-1).
  Session's call. So an organization's convention applies to that organization's projects, and the
  generic pack's framework rules to every project.

### Links

- **LINK-1** A link joins two places. It is either a reference a reader reported, inside one project
  (a C# `ProjectReference` within the project's root, a TypeScript import of a workspace package), or
  a match the core made between link ends (LINK-2 to LINK-4), inside one project or across projects
  (session's call, from the idea review: a route prefix and a mediator's dispatch are both inside one
  repository). A reader reads one project's root, so a reference never crosses projects by itself: a
  `ProjectReference` that leads outside the root is a fact of its own, its types are unresolved
  (FACT-3), and the link to another project, if any, is a package link (LINK-4).
- **LINK-2** A call end matches a route end when their methods agree (either may be any) and their
  paths agree after both are brought to one form: the scheme, host and query are dropped; the path is
  split on `/`, empty segments dropped; each segment that holds a placeholder, whatever its style
  (`{0}`, `{id}`, `{id:int}`, `:id`, or a template's hole, FACT-4), becomes one parameter; and segments
  compare without regard to letter case. A template whose hole spans a `/` or the start of the path
  (as `${base}/items`, where the hole is a base URL) drops the hole and its leading part when it comes
  before the first constant `/`, since a base URL is the scheme and host; any other hole that could
  span segments makes the end unknown (LINK-5). Session's call.
- **LINK-3** A procedure-call end matches a procedure declaration by schema and name, compared as
  SQL-2 compares them, with `dbo` for a call that names no schema.
- **LINK-4** A dependency on a package matches the project that publishes a package of that name in
  the same ecosystem. Two projects that publish the same name make the link ambiguous (LINK-5), both
  listed. A `.csproj` that sets `IsPackable` to `false`, and a `package.json` that sets `private` to
  `true`, publish nothing. The link records the version range the depending project asks for and the
  version the publishing project's source states, and the answer shows both. Session's call, from the
  idea review: a consumer pinned to an old version is still affected, later. An import of the package
  lands on the file and export it resolves to in the publishing project's source, by the existing
  reading's mapping of build output back to source; an import it cannot map lands on the publishing
  project's package as a whole. A C# reference to an external symbol whose package another project
  publishes lands on the symbol of that full name in the publishing project: the name as written,
  under each of its candidate namespaces (CS-3); one match is exact, several are ambiguous, and none
  lands on the publishing project's package as a whole.
- **LINK-5** A link has a state (session's call, from the idea review):
  - **exact:** every match is in one target: for an HTTP call, one project's routes of that path (a
    call with no method matching the GET and the DELETE of one path in one API is exact, linked to
    both); for a procedure call, one project's declarations of that object (a script that creates it
    and others that alter it are one object);
  - **ambiguous:** the matches lie in more than one target: the same route path in two projects, the
    same method and path declared twice in one project, the same procedure in two projects, or the
    same package published by two projects. Every
    candidate is a link, marked ambiguous, with the others named. None is chosen;
  - **unknown:** a call or procedure call whose path or name is not a constant (FACT-4), which a rule
    says is a call. It matches nothing, and the answer names it as a place that may reach anything of
    its kind (IMP-4).

  A call end with a constant path or name that matches nothing is left as an end that matches nothing:
  the API or database it calls may not be a project of the graph. Impact answers list it (IMP-4), and
  the `links` command lists every one (CMD-2).
- **LINK-6** A reference into files that were not read (a skipped project's, whole or in part,
  SKIP-1) cannot be judged: it is shown as unknown, naming the project (owner: unknown, not absent).
  A link end that matched nothing is shown as unknown, naming the skipped projects that could hold its
  match, when there are any, and as matching nothing otherwise. A skipped project could hold the match
  of an end when files of a reader entry that supplies the kind of end it matches were not read in
  that project. Each reader entry says which kinds its files supply (HO-2, OWED-2): `route` and
  `package` for the C# reader, `procedure` for the SQL reader; the built-in reader supplies `route`,
  `call` and `package`. An entry for a language with no reader yet says what that language's reader
  would supply, or nothing. Session's
  call: an unread Python folder must not turn every unmatched call in the store into unknown.

### Impact

- **IMP-1** The impact of a place is every place that depends on it, directly or through other
  places, to any depth. A change to a file is a change to every symbol it declares, and a change to a
  type a change to every member it declares; a member being affected does not make its type affected.
  Which side of a link depends on which:
  - a reference: the referencing place depends on what it references;
  - an implementation: a place that references an interface or base member depends on every member
    that implements or overrides it (so a handler calling a repository through its interface reaches
    the repository's method); and a member that implements or overrides an interface or base member
    depends on it, so a change to the interface reaches its implementations;
  - an HTTP link: the place holding the call end depends on the place holding the route end;
  - a dispatch link: a place that sends the message type depends on the handler type and on each of
    its handling members, those with the names the rule gives (RULE-4), so a change
    the handling method reaches, such as one in the repository it calls, reaches the senders;
  - a procedure link: the place holding the procedure call depends on the procedure;
  - a package link: the depending project's places that import or reference the package depend on the
    publishing project's places they land on (LINK-4).

  Session's call: the question is "what does changing this affect", so the answer follows uses
  backwards.
- **IMP-2** The question is asked with a project id (HO-2), a file path in it, and optionally a symbol
  name in that file. The path is relative to the project's root, with `/` between folders, as git
  lists it. The symbol is written as the language names it: a C# member as `Type.Member` and a type
  as `Type`, with its enclosing types before it for a nested type (`Outer.Inner.Member`), and with the
  namespace before that only when the shorter name matches more than one symbol in the file; every
  overload of a method is one symbol. A SQL object is `schema.name`. A TypeScript or JavaScript export
  is its export name. A path or a symbol the graph does not hold, or a symbol name that still matches
  more than one, is refused with one line saying so, naming the symbols the file declares when the
  path was found. Session's call.
- **IMP-3** The answer lists each affected place once, at the shortest chain that reaches it, with that
  chain: each step's place and how it was reached (a reference, or a link of a named kind and state).
  Among chains of the same length, the one whose places sort first, step by step, by the order below,
  is shown. The answer is grouped by project, projects by id, then by file, files by path; within a
  file, places sort by line, then symbol name. Paths and names sort by their UTF-8 bytes. Session's
  call: CMD-4 needs one order.
- **IMP-4** A place reached only through an ambiguous link is marked ambiguous. Unknown call sites of a
  kind the changed places could be reached by (unknown procedure calls, when a procedure is among the
  affected places; unknown HTTP calls, when a route is) are listed apart, as places that may be
  affected, which a person checks by hand. So are the call ends of the same kinds that have a constant
  path or name but matched nothing (LINK-5), since a route or procedure the rules read wrongly leaves
  its callers unmatched. Session's call, from the spec's zoom-out review.
- **IMP-5** Every answer also states what it could not see (owner, for skipped projects; session's
  call, for the rest): each skipped project with its reason and fix (SKIP-1); each file that did not
  parse; for each project, how many names its reader could not resolve, so a C# project whose own
  types failed to bind is seen (CS-2); each project's folder, commit and whether it had changes not committed; the number of call
  ends in the graph that matched nothing, of every kind; and when the answer was cut (IMP-6). An answer with any of these never says or implies that nothing else is affected.
- **IMP-6** An answer is cut at 500 places, counting the affected places and IMP-4's places that may be
  affected together, and says so and how many of each it left out. The affected places are kept first,
  in IMP-3's order, and the places that may be affected take what room is left, so a definite place is
  never dropped while a possible one is shown. Session's call: an
  agent reading it has a context to keep; the number is the builder's to change once measured.

### Skipped projects

- **SKIP-1** A project whose files need a reader that cannot run on this machine is read without those
  files, and is named in every answer, with which language was not read, why, and the fix (owner:
  skipped, never silently; the fix, from the idea review). Such a project is **skipped in part**; a
  project none of whose files could be read is **skipped whole**. Both are skipped projects, and
  LINK-6 says when an end that matched nothing is unknown because of one. Session's call.
- **SKIP-2** When the engine knows a reader cannot start, the hand-off file says why instead of giving
  a command, with the fix: the reader is not installed (the fix: the `yak` command that installs it),
  or no reader exists yet for a language the pack knows (the fix: none yet; the reason names the
  language). The analyzer passes the reason and fix through as text. A file whose extension no entry
  names is not a source file to the graph and is not counted. Session's call.
- **SKIP-3** When the analyzer starts a reader and it fails, the reason is the analyzer's own: the
  command was not found (naming the program, and the runtime it belongs to, which the hand-off file's
  reader entry states, as ".NET 10 runtime"); the reader exited, timed out, or broke the protocol (the
  last lines of its standard error, up to 20); or it answered `failed` (its line). The fix for a
  command not found, and for a reader that exits before its `hello` (as a runtime host does when the
  runtime version the reader needs is missing), is first to install the runtime the entry names, then
  the command that updates the reader; for every other failure, it is the command that updates the
  reader, which the hand-off file's reader entry carries (OWED-1), and, if it fails again,
  to report the failure with the lines shown. The reader is not
  started again in that run after it exits, times out or breaks the protocol: the project it was
  reading and every project it had still to read are skipped in part. A `failed` answer skips only the
  project it was reading in part, and the reader goes on to the next. Projects are read in the order
  of their ids, by UTF-8 bytes, so which projects a failure skips is the same on every run (CMD-4). A reader times
  out when its `hello` takes more than 30 seconds, or its answer to one `read` request more than 300
  seconds; after `shutdown`, a reader still running after 10 seconds is ended, which is not a failure.
  Session's call for the numbers, the builder's to change once measured (SPEED-1).

### Freshness

- **FRESH-1** Every question reads every project of the graph afresh, and matches its links again.
  Nothing is kept between runs, no process stays running, and nothing refreshes on yakshaver's events
  (design CACHE-1: no cache until a measurement calls for one). Session's call: the answer is never
  stale, and SPEED-1's numbers decide whether a cache or resident readers come next.

### The commands

- **CMD-1** `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>]
  [--json]` prints the impact answer (IMP-1 to IMP-6) as text, or with `--json` as one JSON document.
  Text is what a person reads at a terminal; the JSON document is what yak reads and is part of the
  interface (VERS-1). Session's call for the names.
- **CMD-2** `yak-analyzer links --hand-off <file>` prints every link end, every link with its state,
  and every end that matched nothing, as one JSON document. It is the builder's, the tests' and a
  person's view of what the rules made, as `graph` is of a reading, and is outside the interface
  version. Session's call: a rule that makes no link is otherwise invisible.
- **CMD-3** A command line that either command refuses exits 2, as `audit` does; a run that cannot go on exits 1 with
  one line on standard error (the reading spec's RUN-3).
- **CMD-4** The answer is the same bytes for the same projects, hand-off file, readers and runtimes
  (a runtime's patch version can change what binds), as the reading spec's RUN-8 makes it for a
  reading.

### Speed

- **SPEED-1** On the motivating repositories, on the owner's Windows machine, the impact question is
  timed on the first run after a restart and on a second run straight after it; the times, split into
  each reader's start, each reader's reading and the matching, are recorded on the work item's record.
  No bar is set. Session's call: the numbers decide whether a cache (design CACHE-1) or resident
  readers come next, and that is the owner's call with them in hand.

### The interface version

- **VERS-1** The analyzer's interface version stays 1: `impact`, hand-off format 2, the protocol and
  the rule kinds only add (the complexity spec's VER-1). `interface` lists the hand-off formats it
  reads, 1 and 2, the reader protocol versions it speaks, and the rule kinds it knows. The JSON form of
  `impact`'s answer is part of the interface from the release that yak first reads it in; until then it
  is a draft. CONTRIBUTING.md's "The commands" gains `impact` and `links`, and a paragraph for what
  this adds to interface version 1.
- **VERS-2** Each external reader is released and versioned on its own, apart from the analyzer, as
  its own npm package holding a framework-dependent .NET build that runs on the .NET runtime already
  on the machine. Session's call: yakshaver's tool installs know npm already, and a framework-dependent
  build is one file set for every platform; it needs the runtime, which the owner accepted. The
  readers live in this repository, in a folder of their own, with their own release component, and
  their first release is in this item: yakshaver's and the pack's items (OWED-1, OWED-2) install a
  published reader, and only this repository can publish it. A release component is release-please's
  name for a folder released on its own: it has its own version, notes, tags and release pull request,
  so a reader's release does not move the analyzer's version. Each reader's npm package is new, so its
  first publish uses an access token, as CONTRIBUTING.md's "Releasing" says a new package must, and
  trusted publishing is set up for it after; that first release happens before npm stops publishing
  with tokens in January 2027, or the release step names another way.

### Proof

- **TEST-1** Made-up projects (CONTRIBUTING.md's rules), each a git repository of its own in the test's
  folder, written to the motivating shape without copying it: a TypeScript front end whose route
  constants are members of an exported object, used by two files; a C# API whose endpoint group type
  supplies a route prefix through a property, joined to its endpoints by namespace, whose endpoints send
  a query through a mediator to a handler, whose repository runs a stored procedure by name; and a SQL
  project declaring that procedure, which reads a table. The impact of the procedure's file reaches the
  front end's two files through the chain, each step named, every link exact (owner: the first slice's
  proof).
- **TEST-2** The same projects show, each with its expected answer written in the test:
  - a second C# API declaring the same route: the front end's call is ambiguous, both APIs listed
    (LINK-5);
  - a procedure run by a name from a variable, listed as a place that may be affected (IMP-4);
  - a TypeScript project that depends on a package another project publishes, reached through the
    package link, with both versions (LINK-4);
  - a reader whose command is not found, a reader that exits, a reader that answers `failed`, and a
    reader the hand-off file says is not installed: each project skipped, named with its reason and fix,
    and a link into it unknown (SKIP-1 to SKIP-3, LINK-6);
  - a C# file and a SQL file that do not parse, named, with the rest read (FACT-5);
  - a project read from a worktree in place of its checkout (SCOPE-3);
  - an answer cut at its limit (IMP-6);
  - a front-end call to a route mapped under a framework route group, matched with the group's prefix,
    and a call whose route the rules cannot read, listed as an unmatched end in the procedure's impact
    (RULE-2, IMP-4);
  - TypeScript call ends made from a call argument as well as from an exported object's members
    (FACT-2, RULE-3);
  - rules applied only to the projects whose packs state them (RULE-7);
  - a wrong rule and a format 2 file given to `audit` refused (HO-3, HO-4).
- **TEST-3** Each rule kind (RULE-2 to RULE-5) and each step of LINK-2's path form has a test of its own
  in the analyzer, with facts written in the test rather than read, so the rules are tested without a
  .NET runtime.
- **TEST-4** The tests that start the C# and SQL readers need the .NET runtime; CI installs it on all
  five targets. Session's call: the readers are framework-dependent, so every target runs them.
- **TEST-5** The check on the motivating repositories: a hand-off file written by hand for the three
  repositories, kept outside every repository, and the impact of the traced procedure's file asked for.
  It reaches the front end's route constant (owner: the first slice's proof). The answer, the hand-off
  file's shape and SPEED-1's times are recorded on the work item's record, never committed.
- **TEST-6** The readers' own tests, in .NET, read made-up C# and SQL projects and check the facts
  against expected facts written in the test and against the protocol's schema (PROTO-6); one test per
  reader checks that reading a project changes no file in it.

### Amendments and what is owed

- **AMD-1** `README.md` changes with this item: the analyzer reads TypeScript and JavaScript itself and
  other languages through reader programs; it may start `git` and the reader programs yak names; and a
  reader it starts is trusted not to run the project's code or use the network, which the readers this
  repository ships are tested for (READ-5); and the programs it starts are those the hand-off file
  names, so the file is trusted as yak's tool installs are (Risks). "Analyze other languages" leaves "What it will not do".
  CONTRIBUTING.md's "It only reads" rule gains the same exception, stated as a rule on readers.
- **AMD-2** CONTRIBUTING.md's "Toolchain" gains the .NET 10 SDK, for the readers; "The gates" gain,
  before `cargo test`, one command that builds and tests the readers (`dotnet test` over the readers'
  folder), which leaves the built readers where the Rust tests look for them. A Rust test that needs a
  reader and finds none built fails with one line naming that command, never skips. The gates stay
  four commands to remember plus this one, and CI runs it on all five targets (TEST-4). Session's call:
  a reader test that skips quietly would let the chain's proof pass without running.
- **OWED-1** These go to yakshaver, through a work item this item opens there, and not in this
  repository:
  - design spec amendments for the three statements this work goes against (Builds from), and the
    hand-off format 2 schema's home;
  - the engine writing a format 2 hand-off file for a store: its projects (SCOPE-1 to SCOPE-3, with a
    worktree's folder as its project's root when the question is asked from one), their
    declarations, the readers it installed (each with the commands that start and update it) or why it
    could not (SKIP-2), and each project's rules from the packs it installs (RULE-7);
  - the impact question as a capability: a `yak` command first, printing the answer, and the MCP tool
    from the same declaration (owner: the command first, the MCP tool following from it). It runs
    `yak-analyzer impact` and passes its answer through;
  - the tool-servers spec's non-goal against one tool merging codegraph and graphify, and its rejected
    alternative of rebuilding them as too big, amended for this work.
- **OWED-2** These go to yakshaver's content pack, through a work item this item opens there: the readers as
  pinned tools with the runtime each needs, their extensions and the kinds of declaration each supplies (LINK-6); the generic pack's rules for the frameworks the first
  slice meets (minimal-API route calls, a stored procedure call by command type); and the
  organization's pack's rule for its endpoint group convention and its mediator's handler type.

  The item closes once each is filed there. The first slice is proven by TEST-1 and TEST-5 with
  `yak-analyzer impact`; the `yak` command and its MCP tool are proven in yakshaver's items (owner:
  this item finishes with `yak-analyzer impact`, and new items are created for the `yak` command and
  the MCP tool).

## Alternatives considered

- **Merge per-repository graphs from an existing tool.** Rejected: the evidence on the record shows such
  a merge produces no link across repositories, which are the links this work is for.
- **Off-the-shelf indexers (SCIP: scip-dotnet, scip-typescript and others) as readers.** Rejected,
  session's call applying the owner's test: they record symbols, references and type relations, but
  not string constants with where they are used, which every cross-language link here is made of, and
  none is known for T-SQL. Each language would still need its own pass for the rest.
- **Readers as WebAssembly files loaded by the analyzer.** Rejected by the owner: one file for every
  platform, but the C# reader could then read only syntax, without Roslyn's binding.
- **Readers as native libraries, or compiled into the analyzer.** Rejected by the owner: a native
  library is an unsafe boundary and a file per platform; compiled in, every language needs an analyzer
  release. Rust is the exception the owner chose, being the analyzer's own language (its own item).
- **yakshaver runs the readers and hands their facts to the analyzer as files,** so the analyzer still
  starts only `git` (from the idea review). Rejected, session's call: the analyzer would still trust
  what the readers wrote, so the trust boundary does not move; the reader protocol's session (PROTO-1)
  would sit in the engine, which knows no tool's meaning (design HAND-4); and a later run without
  yakshaver would need the engine's part rebuilt.
- **A C# reader that loads projects through MSBuild.** Deferred by the owner: it would resolve
  package types and generated code, but it evaluates project files, which can run code, and restoring
  uses the network. Source-only first; a full load only if links the owner cares about are missed.
- **Link rules in each reader.** Rejected by the owner: a framework's or company's convention would be
  code in a reader, against "a tool's convention is a declaration".
- **A general query language for rules** (a Datalog or graph pattern over facts). Rejected, session's
  call: the four kinds cover every hop the brainstorm traced, a pack author can read them, and a query
  language is a second program to design and test. A new kind is an analyzer change (RULE-1).
- **A project's own link rules in `yak.json`.** Left out, session's call: the convention met is a
  company's, which its pack carries; a one-off project convention can be added later as a key.
- **One graph over every tracked project on the machine.** Rejected by the owner: one store's code must
  not reach another's.
- **A resident analyzer refreshed by yakshaver's events.** Deferred, session's call (FRESH-1): it
  needs a process to keep running, a store kept consistent across writers, and answers marked stale.
  The protocol is a session so a resident reader stays possible.
- **A facts cache between runs.** Deferred, session's call, by design CACHE-1: no cache until a
  measurement calls for one (SPEED-1).
- **Pick one link when several match.** Rejected, session's call: impact planning is better served by
  every candidate marked than by one guess (LINK-5).
- **Self-contained .NET reader builds.** Rejected, session's call: one build per platform, much larger,
  for a runtime the owner expects a C# developer to have.

## Risks

- **A reader runs code or uses the network.** The analyzer cannot stop a program it starts. Handled by
  READ-5: the readers shipped here only parse, are tested to change nothing, and are pinned by version
  through yakshaver's installs; AMD-1 says plainly what is trusted. A reader from elsewhere is a pack's
  choice to declare.
- **False links from route matching.** Two APIs with the same path, or an API outside the graph,
  would link a call wrongly. Handled by LINK-5: every candidate is listed, marked ambiguous, and an end
  that matches nothing is listed in the answer (IMP-4). A base URL that picks one API at run time is
  not read; using it to narrow an ambiguous link is left for later (Left to the builder).
- **Route prefixes the rules cannot read.** A route mapped on a group value passed into another
  method, or a prefix set by an attribute or a convention no rule kind covers, gives a route without
  its prefix, which matches nothing. Handled by IMP-4 and IMP-5: its callers are listed as unmatched
  ends, not dropped.
- **Missing links that look like none.** A hop no rule covers, a file that does not parse, or a
  project skipped makes an answer short. Handled by IMP-5 for what the analyzer knows it missed;
  what no rule covers is invisible to it, and TEST-5 on the motivating repositories is the check that
  the rules cover the traced chain.
- **Source-only C# misses links.** Types from packages, source generators and conditional compilation
  are not seen. A reference into a package is still reported as external (FACT-3); generated code is
  missed, and a link made only through it is missing. Handled by owner's decision to add a full load
  only if this matters; TEST-5 shows whether it does on the motivating code.
- **Every question is slow.** Reading every project on every question, a large C# solution included,
  may take tens of seconds. Accepted for this slice and measured (SPEED-1) before a cache or resident
  readers are chosen.
- **A reader hangs.** Handled by SKIP-3's timeout: the project is skipped and named.
- **The hand-off file names programs the analyzer runs.** Whoever can write the file can make the
  analyzer start a program, with the user's environment. The file is written by yak under `~/.yak/`,
  in the user's own home, which is the trust yak's tool installs already rest on: a person who can
  write there can change the installed tools themselves. Handled by AMD-1 saying so; the analyzer starts
  only the commands the file gives, with no shell (READ-6).
- **String uses the readers do not report.** A route or procedure name reached through a field set in
  a constructor, a method's return value, a configuration file, or a string built across methods gives
  no end, and its link is missing without a note. Accepted for this slice, session's call: FACT-1's
  forms cover the shapes the brainstorm traced and the common framework ones; TEST-5 on the motivating
  repositories shows what is still missed there.
- **Over-broad C# impact at a mapping method.** A route end's place is the method that maps it, so a
  type that maps many routes in one method makes each route's handler reach every route mapped there
  and all their callers. Accepted, session's call: the motivating shape maps one route per endpoint
  type, and over-reporting is safer than missing a link.
- **The readers' first publish misses npm's token cutoff.** A new package's first publish needs a
  token (VERS-2), and npm stops publishing with tokens in January 2027. Handled by publishing a first
  version of each reader early in the build, before the cutoff; if it is missed, the release step must
  find another way first, as CONTRIBUTING.md's "Releasing" says.
- **Over-broad TypeScript impact.** The built-in reader works at the level of exports, so a change to
  one route constant reaches every file that imports the object holding it. Accepted, session's call:
  impact planning would rather over-report; a member-level reading is a later refinement.
- **A missing runtime surprises a developer** who registered a project only to see impact, not to work
  on it. Handled by SKIP-1's fix line naming the runtime; the owner accepted the cost.
- **Private names leak into this repository.** The fixtures and this spec describe the motivating shape
  without naming it; the real check (TEST-5) keeps its hand-off file and results off every repository.

## Left to the builder

- The names of fact kinds, protocol messages and JSON fields, within FACT-1 and PROTO-1 to PROTO-6, and
  the rule data's field names within RULE-2 to RULE-5.
- The text form of `impact`'s answer, within IMP-3 to IMP-5, and the JSON document's shape.
- Where the graph core sits among the analyzer's modules, and how the built-in reader's facts are taken
  from the existing reading (`src/reading.rs`, `src/packages.rs`).
- The readers' folder layout, their .NET target (the current long-term-support release, session's
  call: .NET 10), and the release component setup for VERS-2.
- Whether a front end's base-URL setting can narrow an ambiguous link later, as a further rule input.
- The fixtures' file names and how TEST-1 and TEST-2's cases are spread across test files.

## Amendments

### 2026-12-02: A route attribute given no template

Plan 2's code review found a route this spec's facts cannot express. In ASP.NET, `[HttpGet]` with no
argument on an action of a controller marked `[Route("api/items")]` maps `GET api/items`: the
controller's list or create endpoint, a common shape and not an edge case. FACT-1 reports string
constants only, so such an attribute gives no string use, RULE-2 makes no route end, and a call to
`api/items` matches nothing; impact would then miss the controller, a missing link that looks like
none (Risks). The owner approved this amendment on 2026-12-02. An approved spec's text is never
rewritten, so FACT-1 and RULE-2 above carry no mark of it: read them with this section.

- **FACT-7** An attribute given no positional argument, as `[HttpGet]` or `[HttpGet(Name = "x")]`,
  is reported as a string use of the empty constant `""` as the attribute's argument at the first
  position, with the attribute's name and the symbol it is on. Amends FACT-1's string uses. A reader
  does not know the rules, so it reports this for every such attribute; RULE-2 still decides which
  of them are route templates, and the rest are never read. Session's call: one empty string use per
  attribute costs little beside the facts a file already gives.
- **RULE-8** An empty template joins its prefixes as nothing: a route attribute whose template is the
  empty constant maps the route its prefixes give alone, so `[HttpGet]` under `[Route("api/items")]`
  is the route `GET api/items`, and with no prefix it is the root path. Amends RULE-2. A linking test
  pins it (TEST-3).

### 2026-12-04: What the check on the motivating repositories found

TEST-5's first run, on 2026-12-04, did not reach the front end's route constant; its answer, the
hand-off file's shape and the times are on the work item's record. Seven faults stopped it, each
settled below:

| Fault the check found | Settled by |
|---|---|
| A shared tsconfig behind a workspace package's `exports` was not found, so the front end's TypeScript was skipped | EXT-1 |
| The C# reader gave no implementation relation when the interface and its implementation are in two projects and the signature uses a type it cannot resolve | CS-6 |
| A project compiled only against the projects it references directly | CS-5 |
| A send of a parameter, as `mediator.Send(command with { … })`, did not count for a dispatch rule's send | FACT-8 |
| A group type's prefix was applied only to routes of the rule that named the group type | RULE-9 |
| A rule's name written as a type and member (`CommandType.StoredProcedure`) matched nothing | RULE-10 |
| A change in one project of a repository made every package the repository publishes affected | IMP-7 |

Two more come from the owner's choice of how fine an answer is: an exported object's members become
symbols of their own (FACT-9, IMP-8), and a call argument that reads a constant takes its value
(FACT-10). CS-6 and IMP-7 correct code that falls short of FACT-1 and IMP-1, but state what the code
must do because those requirements were too general to say it. The owner made four choices here on
2026-12-04, each marked: FACT-8, FACT-9, FACT-10 and RULE-9. Nothing of this item's stacked branches
merges until TEST-5 passes. An approved spec's text is never rewritten, so the requirements named
carry no mark of this section: read them with it. A "project" below is a hand-off file's project (a
repository, HO-2) unless it says a C# project (CS-2) or an npm package (the reading spec's PACK-1).

- **EXT-1** An `extends` target inside a workspace package is found as an import of the same
  specifier is (the reading spec's resolution of a package's `exports`, its subpath patterns and
  conditions included, with `types` and `default` among the conditions it takes); with no `exports`,
  the subpath (what follows the package's name) is a file of the package's folder, as written or with
  `.json` added. A file an `extends` names inside the root is read as a tsconfig whatever its name,
  when it is listed and not declared data; one above the root is read as CFG-3 already says. Its kind
  in the file list (LIST-6) does not change. A target not found is CFG-4's missing target, as before.
  Amends the reading spec's CFG-3, for every command that reads a project: `audit`, `graph`,
  `complexity` and `duplication` as well as `impact` and `links`. Session's call: a shared config
  such as `@acme/config/base` is kept as `src/base.json` behind `exports`, and TypeScript reads it.
- **CS-5** A C# project's compilation adds the declarations of every C# project it references, and
  of each one those reference in turn, each once, as MSBuild does by default. The reader does not
  read MSBuild's switches that turn this off (`DisableTransitiveProjectReferences`, a reference's
  `PrivateAssets`); a type two such projects declare with one full name is ambiguous as CS-3 already
  says. Amends CS-2. Session's call: an API project that references only its infrastructure project
  still compiles against its application project's types.
- **CS-6** A member implements an interface member (FACT-1's type relation) when the compiler says so;
  when it does not and the interface member's signature holds a type the reader cannot resolve, it
  implements it when it is a member of a type that implements the interface, of the same name and
  kind (method, property, event or indexer), with the same number of type parameters and parameters
  and the same parameter modifiers, and whose parameter and return types are the interface member's
  with the interface's type arguments put in for its type parameters, compared as written: a
  resolved type by its full name, an unresolved one by its written name without a namespace. An
  explicit implementation that names the interface member counts. A member inherited from a base
  type is not matched this way. Session's call: a result type from a sibling repository is common,
  and without this the handler-to-repository step (IMP-1) is lost.
- **FACT-8** The C# reader reports a call's argument that is a value and not a type's name (a
  parameter, a local, a member, a `with` expression or any other expression) as a reference from the
  symbol it is in to the argument's static type, with the call's name and the argument's position,
  as FACT-1 reports a reference that is an argument, when that type is declared in the reader's
  projects or not resolved: never a type of the framework or a package that resolves. When the type
  is not resolved, it is the type written where the value is declared: a parameter's or a local's
  declared type, a `var` local's `new` expression's type, a `with` expression's operand's type,
  followed until a type is written; a type parameter, or a value with no written type, gives no
  reference. It is a reference like any other: IMP-1 makes the method depend on the type. Amends
  FACT-1's references. Owner's choice: a send of a parameter then counts under RULE-4, and a method
  that only takes the message as a parameter does not.
- **FACT-9** In TypeScript and JavaScript, each member of an exported object literal, at any depth,
  is a symbol of its own, named by its path from the export (`Uri.billing.run`), declared at its line
  in the export's file; a member whose key is not a plain name or string is not split out. A string
  value is a string use of its member's symbol. A read of such a member by its path (`Uri.billing.run`,
  through an import, an alias or a re-export, as an export is followed today) is a reference to that
  member; a read of the object or of an inner object (`Uri`, `Uri.billing`), passed on, destructured,
  spread or read with a computed key, is a reference to that object. Amends FACT-2's member values.
  Owner's choice: an answer reaches the one route constant that changed and only its users.
- **FACT-10** A call's argument, or a template's part, that reads a constant or a member with a
  string value the reader can work out (FACT-4), from the same file or through an import from a file
  of the same project, is a string use with that value, not one with no value; the reference stays
  beside it. Amends FACT-4. Owner's choice, with FACT-9: a call passing `Uri.billing.run` is a call
  end of that path under RULE-3's call form, not one of no value that may reach any route.
- **RULE-3a** An HTTP call rule's export source takes the string uses of the export and of every
  member under it (FACT-9). Amends RULE-3, which compared a use's symbol with the export alone.
- **RULE-9** A route takes the prefixes of every HTTP route rule that applies to its project
  (RULE-7): their group types, the attributes on a type that give a prefix, and their group calls,
  not only those of the rule whose calls or attributes made the route. A source two rules both name
  (the same kind, name, member or argument, and join) is one source, and a call or attribute two rules
  both name makes one route, so nothing is joined twice; prefixes join in RULE-2's order. Amends
  RULE-2. Owner's choice: a generic pack states a framework's calls and an organization's pack its
  group type.
- **RULE-10** A type or member name a rule gives with a qualifier matches a resolved symbol whose full
  name is that name or ends with a dot and that name: `CommandType.StoredProcedure` matches
  `System.Data.CommandType.StoredProcedure`, and `Acme.Data.Run` matches `Acme.Data.Run` but not
  `Acme.DataRun`. It holds for a declaration the rule names (as a dispatch handler type) as for a use.
  An unresolved name matches as RULE-1 says. Replaces RULE-1's "its full name when it gives one";
  the hand-off schema and RULE-5's own example already write a type before a member.
- **IMP-7** A place's step onto its package as a whole (LINK-4's landing) goes to the one package the
  place is part of: for npm the package whose folder holds its file (the reading spec's PACK-1), for C#
  the C# project whose folder holds it (CS-2), when that package or project publishes one (FACT-6),
  and to none otherwise; never to another package the repository publishes. Amends IMP-1.
- **IMP-8** A symbol FACT-9 adds can be asked about by its path, as `--symbol Uri.billing.run`, and a
  change to it is a change to every object that holds it: a reference to `Uri.billing` or `Uri`
  depends on each member under it. Amends IMP-1 and IMP-2.
- **TEST-7** Each requirement of this section has a test on made-up projects of the motivating
  shape, with a negative case beside each heuristic: CS-6 with a generic interface, and a member of
  another name that must not match; FACT-8 with a framework-typed argument that gives no reference;
  RULE-9 with two packs naming one group call, joined once; RULE-10 with a name that shares only a
  prefix; IMP-7 with a second package in the same repository that is not affected; FACT-9 and IMP-8
  with a destructured inner object that is affected. The readers' own tests cover CS-5, CS-6 and
  FACT-8, the analyzer's the rest, and TEST-1's three made-up projects gain the shapes the check
  found, so the whole chain is proven on them. TEST-5 is then asked again, after a restart and
  straight after it, with SPEED-1's times.

Risks this section accepts:

- CS-6 and RULE-10 can match where the compiler would not: two members written alike in different
  types, or two full names with the same last parts. Each costs a false dependency, which an answer
  shows with its step; a missed one would cost a missing link that looks like none (Risks).
- FACT-8 and FACT-9 add facts: a reference per argument of a project's own type, a symbol per member
  of every exported object (translations and icon maps too). SPEED-1's second run measures it.
- EXT-1 makes a shared config reachable that was not: one that is then unreadable stops `audit`
  (CFG-4) and skips a project's TypeScript under `impact`, where today the `extends` itself fails.

Alternatives considered here: a dispatch send that counts when the same method makes a send call and
mentions the message type (rejected by the owner: a method mentioning two message types would link
both); keeping an exported object one symbol (rejected by the owner: every route change would reach
every user of the object); a rule form that names exported members a call may pass, in place of
FACT-10 (rejected, session's call: FACT-10 serves every rule kind and templates, with no new rule
data).

### 2026-12-05: How an attribute route is composed

The review of the 2026-12-02 amendment, on 2026-12-05, found four ways an attribute route is still
made wrong; its reports are on the work item's record. The owner chose on 2026-12-05 to fix all four
in this item:

| What is made wrong | Settled by |
|---|---|
| `[HttpGet]` beside the action's own `[Route("{id}")]` makes a false `GET api/items` as well as the action's real route, so a call to the list endpoint is ambiguous (LINK-5) | RULE-11 |
| `[HttpGet]` on an action of a controller with no prefix makes `GET /`, which a call of only a base URL matches; ASP.NET does not route such an action by its attributes | RULE-12 |
| A token in a template, as `[Route("api/[controller]")]`, is kept as the literal segment `[controller]`, so the route matches nothing | RULE-13 |
| An action's template starting with `/` or `~/`, which ASP.NET reads from the root, is still joined to its controller's prefix | RULE-14 |

Its review found three more, settled here too: a method's overloads share one symbol, so their
attributes mix (FACT-11); several prefix attributes on one type are joined one after another, where
each is a prefix of its own (RULE-16); and a base controller's prefix does not reach the controllers
that extend it (RULE-16).

A route made wrong is a missing link that looks like none, or a false one (Risks). The analyzer names
no framework (RULE-1), so each behavior below that is ASP.NET's, not every framework's, is a field of
an HTTP route rule a pack sets: a rule that sets none reads its attribute routes as RULE-2, RULE-8 and
RULE-9 say, as before. ASP.NET's own account of these routes, which the fields follow, is "Routing to
controller actions in ASP.NET Core" (https://learn.microsoft.com/aspnet/core/mvc/controllers/routing):
attribute routes, combining a controller's route with an action's, an action template starting with
`/` or `~/`, token replacement, several route attributes, and HTTP verb attributes with no template.
An approved spec's text is never rewritten, so RULE-2, RULE-8 and FACT-1 carry no mark of this
section: read them with it.

The words this section uses: a **route attribute** is one a rule maps on a method as a route
template, and a **prefix attribute** one a rule names on a type as a prefix (RULE-2's attribute
source); one name can be both, as `Route`, and which it is depends on what it is on. A **handler** is
one declaration of a method a route attribute is on (in C#, an action), told apart from the method's
overloads by FACT-11. **Method** alone is always an HTTP method. A route attribute's template is
**empty** when the attribute is given no positional argument (FACT-7) or the empty string, judged as
written: a template that is only a token or only a root marker is not empty.

- **FACT-11** A reader reports, with an attribute's string use (FACT-1, FACT-7), the line of the
  declaration the attribute is on, so two attributes are on one handler when their symbol and that
  line agree, though a method's overloads share one symbol. A reader that does not report it leaves
  every attribute of a symbol on one handler. Amends FACT-1; the protocol and the built-in reader add
  it, and adding is all they do (VERS-1). Session's call: `[HttpGet] Get()` beside
  `[HttpGet] [Route("{id}")] Get(int id)` is a common shape, and without it the first action's
  `[HttpGet]` would lend its method to the second's `Route` (RULE-11) and lose `GET api/items`.
- **RULE-11** An HTTP route rule may set **lends**. Then a route attribute of the rule whose template
  is empty and whose method is not any lends its method to each other route attribute on the same
  handler whose template is not empty and whose method is any, and then makes no route of its own:
  `[HttpGet]` with `[Route("{id}")]` under `[Route("api/items")]` is the one route
  `GET api/items/{id}`, and `[HttpGet]` with `[HttpHead]` and `[Route("{id}")]` is the two routes
  `GET` and `HEAD api/items/{id}`. An attribute whose own method is not any lends nothing and takes
  nothing: `[HttpGet]` with `[HttpPost("x")]` is the two routes `GET api/items` and
  `POST api/items/x`. With nothing to lend to, an empty template is RULE-8's route of its prefixes
  alone, unless RULE-12 says otherwise. Amends RULE-8.
- **RULE-12** An HTTP route rule may set **needs a prefix**. Then a route attribute of the rule whose
  template is empty makes no route of its own when its handler's type has no prefix: no group type
  groups it (RULE-2, RULE-9) and it has no prefix attribute (RULE-16). A prefix attribute given no
  argument is a prefix (FACT-7 makes it the empty one), so a type marked with one keeps RULE-8's root
  path. What the empty template lends under RULE-11 still stands. Amends RULE-8, whose "with no
  prefix it is the root path" holds for a rule that does not set it, as NestJS's `@Get()` under
  `@Controller()`. Session's call: ASP.NET routes such an action by convention, which this item does
  not model.
- **RULE-13** An HTTP route rule may name **tokens**. Each is a text (as `[controller]`), where its
  value comes from (`type`, the simple name of the handler's type, or `handler`, the handler's), and
  endings to trim from that name, in order (as `Controller`, or `Async`). A token in a route
  attribute's template, or in a prefix attribute of its handler's type, is replaced by that name with
  the first ending it ends with taken off, before LINK-2 reads the path; a group type's prefix is not
  read for tokens. A token is found ignoring letter case, an ending is matched as written, a simple
  name has no namespace and no type arguments, and where two tokens could start at one place the
  longer is read. A named token with no name to take, as `[controller]` on a function outside every
  type, makes the route an end with no path: `links` lists it among the ends as every end (CMD-2), and
  it matches no call. A bracketed text no rule names stays as written. Tokens pool as prefixes do
  (RULE-9): those of every HTTP route rule that applies to a project (RULE-7) are read in every
  attribute route of it, so a prefix one pack names is read with another pack's tokens; a token two
  rules name with different data takes the first rule's, in the hand-off file's order. Amends RULE-2.
  Session's call: ASP.NET's `[area]` has no name in the code to take, so a pack leaves it unnamed.
- **RULE-14** An HTTP route rule may name **root markers**, as `/` and `~/`. A route attribute of the
  rule whose template starts with one takes no prefix at all, from group types or from its type's
  prefix attributes, and the marker is taken off, so `[HttpGet("/health")]` is `GET health` under any
  prefix. A prefix attribute of its handler's type that starts with one has the marker taken off and
  joins as before, so `[Route("~/api/items")]` on a type is the prefix `api/items`. Markers do not
  pool: a route reads those of the rule whose route attribute made it, in its template and its
  prefixes, and a route attribute two rules both name (one route, RULE-9) reads the first of those
  rules'. So a pack's markers for C# attributes never reach a TypeScript decorator another rule maps.
  Amends RULE-2. Session's call: NestJS joins `@Get('/x')` to its controller's prefix.
- **RULE-15** The hand-off format 2 schema gains RULE-11's lends, RULE-12's needs a prefix, RULE-13's
  tokens and RULE-14's root markers as optional fields of an HTTP route rule; a rule without them sets
  and names none. A token's text, each ending and each root marker is a string that is not empty, and
  a token's value comes from `type` or `handler`; any other shape stops the run as HO-3 says. HO-2's
  "a field the analyzer does not know is ignored" is for the file's own fields: a rule's fields are its
  shape (HO-3), so an analyzer before this one refuses a rule with any of them. From this one on, a
  field a rule's kind does not have is refused with the hint an unknown kind has (update the analyzer
  pinned in the pack), and a pack writes the fields only once it pins an analyzer that reads them. The
  schema only adds, as VERS-1 says. OWED-2's generic pack gains the rules for ASP.NET's
  attribute-routed controllers: `HttpGet`, `HttpPost`, `HttpPut`, `HttpPatch`, `HttpDelete`,
  `HttpHead` and `HttpOptions` on a handler as route templates with their methods, `Route` on a
  handler as a route template with the method any, `Route` on a type as a prefix, lends, needs a
  prefix, the tokens `[controller]` (trimming `Controller`) and `[action]` (trimming `Async`), and the
  root markers `/` and `~/`. Amends OWED-2. Session's call: without the pack's rules no real project
  reads this section.
- **RULE-16** A type's prefix attributes are its own and those of each type it extends, followed
  through FACT-1's type relations within the reader's projects, each type once: a base type that does
  not resolve, or one already followed, adds none. Several prefix attributes are each a prefix of
  their own: a route under a type with two is two routes, one under each, never one under both
  joined. Group types still join outermost first (RULE-2). A token in an inherited prefix takes the
  name of the handler's type, not the base type's. Amends RULE-2, RULE-9 and RULE-12. Session's call:
  .NET hands an attribute such as `Route`, which may be repeated and is inherited, to every class that
  extends the one it is on.
- **TEST-8** Each requirement of this section has a test on made-up projects, linking tests (TEST-3)
  for the rules and a hand-off reading test for RULE-15, with a negative case beside each: FACT-11
  with `[HttpGet] Get()` beside `[HttpGet] [Route("{id}")] Get(int id)`, which keeps both routes, in
  the C# reader's tests and the linking tests; RULE-11 with `[HttpGet]` and `[HttpPost("x")]` on one
  handler, which make two routes, and a rule that does not set lends, which keeps RULE-8's route;
  RULE-12 with a type whose prefix attribute has no argument, which keeps the root path, a type with
  no prefix whose `[HttpGet]` with `[Route("{id}")]` is `GET {id}`, and a decorator of a rule that
  does not set needs a prefix, which keeps the root path; RULE-13 with `[controller]` and `[action]`,
  a name that does not end with the ending, a token on a function outside every type, a bracketed
  text no rule names, and a token named by a second pack; RULE-14 with a marker on a prefix, which is
  taken off while the prefix joins, `[HttpGet("/")]`, which is the root path with no prefix, and a
  decorator under another rule, whose `/` is joined; RULE-15 with a rule that names no field, and
  refused rules with an empty marker, an empty ending and a token from neither source; RULE-16 with
  two `Route`s on one controller, which make two routes, and a derived controller under a base
  controller's `[Route("api/[controller]")]`, which takes the derived controller's name. TEST-1's
  made-up API gains a controller written as ASP.NET's own template writes it,
  `[Route("api/[controller]")]` with a bare `[HttpGet]` and an `[HttpGet("{id}")]`, linked to the
  front end.

Risks this section accepts:

- RULE-12 drops a route a framework would make by convention; it was a false `GET /` before, and is
  now no route: a missing link that looks like none, as the Risks section says of every route not
  modeled.
- An empty template is judged from FACT-7's empty constant, so `[HttpGet("")]` written out reads as
  `[HttpGet]`, and the C# reader also reports FACT-7's empty use beside `[HttpGet(template: "x")]`,
  whose template is named, not positional. ASP.NET treats a written empty template as a template, so
  beside an action's own `[Route("{id}")]` it makes a second route; this section makes neither. Each
  is a form written rarely. `[HttpGet(Name = "x")]` and `[HttpGet(Order = 1)]` have no template, in
  ASP.NET as here.
- RULE-13's route with no path matches no call, so a token a pack names that the code cannot fill
  loses its route's links: a missing link that looks like none in `impact`'s answer, though `links`
  shows the end. A token is replaced wherever its text appears; ASP.NET's escaped `[[` and `]]` are
  not read.
- A handler declared on a base type and inherited by a derived controller is not mapped again for it,
  and the tokens take the type's and the method's names, never a `[ControllerName]` or an
  `[ActionName]` given them. Each is a missing link that looks like none.
- RULE-13 trims the first ending that matches; a type named `Controller` alone trims to nothing, and
  its route's segment is empty, which LINK-2 drops.

Alternatives considered here: the analyzer knowing ASP.NET's tokens, root markers and how an empty
template reads (rejected, session's call: RULE-1 keeps every framework in the packs, and NestJS reads
each differently); a reader reporting a missing template in place of FACT-7's empty one (left as it
is, owner's choice on 2026-12-05: FACT-7 is approved and built, and this section reads it).

### 2026-12-05: How a call's path is read through a choice or a helper

A run on the motivating repositories on 2026-12-05 (private repositories, so the run is not recorded
in this one; its counts are the owner's to check) asked what one changed procedure reaches: 54
places were affected, and 412 more were listed as places that may be affected (IMP-4), to check by
hand. They are not places the change reaches: they are every call end the analyzer could not match,
since any of them could reach it. The owner chose on 2026-12-05 to cut that list where the analyzer
is the cause:

| What was listed | How many | What this section adds so that a pack's rule can cut it |
|---|---|---|
| A real call whose path is built by a helper from a constant, as `client.get(formatPath(Uri.items.byId, id))` | 68 | FACT-13, RULE-17 |
| A real call that chooses between two constant paths, as `client.get(external ? Uri.items.external : Uri.items.all)` | 6 | FACT-12 |
| A mock server's handler in a test, as `http.post(…)`, caught by a rule that must name bare `post` because the real upload is written `client.extend({ … }).post(…)` | about 22 | RULE-19 |

The 6 are cut by the analyzer's change alone, since the rule already names the call. The 68 are cut only by a rule naming the helper as a
format (RULE-17), and the 22 only by a rule naming the chained call with its namespace in place of
bare `post` (RULE-19); no rule the first slice owes (OWED-2) names either, since the helper and the
client's names are a project's own. The 22 are the mock handlers that matched no
route and so were listed; the same kind of handler matching a real route made a link instead, which
is where the 150 links below come from.

The rest are the rule's to fix, not the analyzer's. About 300 came from the front end's HTTP call
rule the run was given, naming bare `get`, `post`, `put`, `patch` and `delete` (RULE-3): it made a call end of every
function or method of those names, as `formData.get('returnTo')`, a utility's `get(object, key)`, a
`Map`'s `delete(key)`, and a mock server's handlers in test files. A rule naming the client's calls
as the code writes them (`client.get`, `client.post`, …) took the list from 412 to 104 on the same
question, kept every one of the 54 affected places and every link to a real route, and dropped 150
links from mock handlers and 4 false ones, as `searchParams.get('tags')` linked to the route `tags`.
OWED-2 owes no front-end HTTP call rule, so a project's comes from its organization's pack, which
knows how its code names its client; the narrow rule is the example of writing it, and it is
outside this repository. Rules pool (RULE-7): one pack's rule cannot narrow another's, so the narrow
rule is written in place of the bare one, in the pack that holds it. Owner's choice. A project
whose pack names bare call names keeps those places on the list: this section does not cut them.

A project's `unreported` globs (`docs/specs/2026-11-27-ignoring-files-design.md`) stay out of
`impact` and `links`, as HO-2 says. The owner wants a renamed method to show the tests that use it,
and an integration test calling a real endpoint to link to it, but not a unit test's mock server
faking one. A glob takes a whole file in or out, so it cannot keep the first two and drop the third:
a test file holds all three. A rule that names the real client's calls does: a mock server's
handlers are not those calls. Owner's choice.

An approved spec's text is never rewritten, so FACT-1, FACT-4 and RULE-3 carry no mark of this
section: read them with it.

The words this section uses: a call's **name** is the name FACT-1 reports for it, the callee as the
code writes it, as `client.get` for `client.get(…)`; for a call made on another call's result, only
what follows that call, as `post` for `client.extend({ … }).post(…)`, whose receiver is
`client.extend`. A call made on a name bound once to another call's result, as `api.post(…)` after
`const api = client.extend({ … })` in the same function, has that call as its receiver (FACT-1), as
if written on it; a name bound outside the function it is used in, as a client made once at a
module's top, gives no receiver, and the call's name is written `api.post`. A member read off `this`
is written without it, so `this.client.get(…)` is named `client.get`. An
**argument site** is what FACT-1 reports of a use that is a call's argument: the
call's name, the argument's position, and the call's receiver. A **conditional** is an expression `a ? b : c`, one of two values by a
condition; `??`, `||` and `&&` are not conditionals, and a value written with one stays a use of no
value, as before (session's call: the run found only `? :`); its **branches** are those two values, and a branch that is itself a
conditional gives its own branches in its place. A **helper call** is a call whose result is passed
as an argument of another call, the **outer call**.

- **FACT-12** A string use whose value is a conditional, directly or through a name bound once to it
  (a `const`, or a `let` never assigned again, as FACT-4 works out a `const` made of other constants), is one string use for each
  branch, each at the place the string use is (the call argument, its line and the symbol that holds
  it, as for a value worked out through a `const`), with that branch's value worked out as FACT-4 and FACT-10 work out any value; a branch that is
  never a string (a number, `null`, `undefined`) gives none, and two branches of the same value give
  one use. A branch that is a helper call is not passed to the outer call itself, so its argument
  names no outer call (FACT-13), and the branch is a use of no value that names no helper call
  either, so it stays a call end of no value, listed as may be affected. A branch is followed as far as the
  built-in reader already follows a name, a member or a part of a value, which it stops at a fixed
  depth (32 steps, `DEPTH` in `src/strings.rs`) so that names bound to each other in a circle end; a branch past it is one use of no value,
  as before. A conditional inside a template or a concatenation is a part known only at run time, as
  before, whether it is written there or reached through a name or an import. A read of an import whose exported `const` is a conditional gives one use for each of its
  branches' values, as a name bound once does, where FACT-10 today keeps one value for each symbol
  and would give the first branch's value alone, a link that looks exact and is half the answer.
  Where the read lands on several files that declare the name (a shared export name), today's rule
  stands: files that give it different values give a use of no value (session's call: a conditional
  and a disagreement are two different doubts, and only the first is in the code being read). A
  conditional that is a string argument of a receiver's call, as `app.route(flag ? '/a' : '/b')`, is
  not split: that argument is given with no value, as before, and makes no prefix (session's call:
  the run found none, and a prefix for each branch would multiply every route under it).
  The built-in reader reports it; the protocol already carries several uses at one place, so
  it adds nothing (VERS-1). Amends FACT-4 and FACT-10. Owner's choice: each branch links as it would alone, and a
  call end matching two routes through two branches is two links, not one ambiguous link. Session's
  call: the C# reader is unchanged, since no C# call end in the motivating repositories chose its
  path or procedure by a conditional; and no limit of its own is added, since the run found only
  conditionals of two branches and none nested, and a nested one is bounded by the depth above.
- **FACT-13** A string use that is an argument of a helper call also names the outer call: its name,
  the helper call's position among its arguments, and its receiver as FACT-1 gives one, so
  `client.get(formatPath(Uri.items.byId, id))` reports `Uri.items.byId`'s value as the argument 0 of
  `formatPath`, passed as the argument 0 of `client.get`. The outer call is given as an argument site
  of its own. Only one level is reported: in a helper call nested in another helper call, the inner
  helper's argument names the outer helper as its outer call, and that site names no outer call of
  its own. The built-in reader reports it, and the protocol adds it as an optional field of an
  argument site (VERS-1), under a name of its own, since `outer` already names a receiver's
  receiver. The outer argument's own use of no value, the helper call's result, also names the helper
  call: its name and its receiver, as FACT-1 gives a call's, so a format named through a chain
  (RULE-19) is matched as any call name is, and the positions of its arguments the reader reported as
  string uses, so that RULE-17 can tell it apart without pairing the two
  uses by place: a string use carries only its line, which differs between them in a call written
  over several lines. A helper call bound to a name and then passed is not read through: its result
  is a use of no value naming no helper, as before. The C# reader does not report it, so a format matches only in files the
  built-in reader reads. Amends FACT-1. Session's call: the helper's argument is
  already a string use with its value worked out across files (FACT-10), so naming the outer call
  beside it reuses that work, where a value of its own for the outer argument would not.
- **RULE-17** An HTTP call rule may name **formats**: helper calls, each a name and an argument
  position, whose result is a path built from that argument. A string use at that position of a
  helper call the rule names, when the helper call is passed at the argument position the same rule
  names for a call (FACT-13), is a call end of that call, with its method and the use's value, as if
  it were the outer call's argument: an exact path when the value is a constant or a template, a call
  end of no value when it is a run-time value. The outer argument's own use of no value makes no call end only when the helper it names is one the
  rule names as a format and the format's position is among the positions it names (FACT-13), so each
  such call makes one end, from the helper's argument. Otherwise it stays a call end of no value, as
  before: a format given by name, a helper call with no argument at that position, one with a spread
  before it, or an argument that is never a string. A helper's argument that is a conditional makes
  one end for each branch (FACT-12). Formats are the rule's own and do not pool (RULE-7): a rule
  without formats that names the same call still makes its end of no value from the outer argument. The
  helper's other arguments are not read and nothing is put in the string: its placeholders, as `{0}`
  in `items/{0}`, stay in the path, and LINK-2 reads each as a parameter. A helper call the rule
  does not name leaves the outer argument a call end of no value, as before. Amends RULE-3. Owner's
  choice: the analyzer names no helper (RULE-1); an organization's pack names its own.
- **RULE-19** A rule's call name with a namespace (RULE-1), a dotted name, also matches a call with a
  receiver chain (FACT-1) whose **chained name** is that name, compared whole: not its ending, and
  with none of the namespaces a file brings in (CS-3) put before it. The chained name is the names of the chain's calls, from the call the
  chain starts with to the call itself, joined by dots: each call by its name as the reader writes it (FACT-1), never a full name it
  resolved to; the first call by its whole name, and each call after it by the last part of its
  name, the part after its receiver. `client.extend({ … }).post(…)`, whose name is `post` and whose
  receiver is `client.extend`, has the chained name `client.extend.post`, and so has `api.post(…)`
  after `const api = client.extend({ … })`. The C# reader writes a member call by its member name
  alone, so `client.Extend(…).Post(…)` has the chained name `Extend.Post`. This is a second reading beside
  RULE-10's, not in its place: the name matches when either does, so a call written
  `client.extend.post(…)` matches as before. It holds for every name a rule gives a call whose fact
  carries a receiver, a string use's or a reference's argument site: an HTTP route call's and a group
  call's (RULE-2), an HTTP call's (RULE-3), a dispatch rule's sending call (RULE-4), a procedure call's
  (RULE-5) and a helper's (RULE-17), from every reader that reports receivers. A name with no namespace matches the last name, as before, so a rule naming `post` still
  matches the chained call. Amends RULE-1. Owner's choice: a rule can then name the client's chained
  call without bare `post`, which also names a mock server's `http.post`. Session's call: matching,
  not a reader, is where a rule's name meets a call, so the facts and what `links` shows stay as they
  are, and a C# chain matches by its member names with no change to the C# reader.
- **RULE-18** The hand-off format 2 schema gains RULE-17's formats as an optional field of an HTTP
  call rule, a list of objects each with a name and an argument written as a call's name and argument
  are written (RULE-3): a position from 0, or a name, as a rule's `argument` already is. A name
  matches only an argument the call writes with that name (a C# named argument, FACT-1); TypeScript
  has no named arguments, and the C# reader does not report FACT-13, so in this slice a format given by
  name matches nothing, and one that matches is given by position; a rule without it names none, and any other
  shape stops the run as HO-3 says. The reader protocol's schema gains FACT-13's outer call as an optional field of an argument site,
  and the helper call a use of no value is the result of as an optional field of a string use.
  Both only add (VERS-1); an analyzer before this one refuses a rule with formats, as RULE-15 says of
  any field a rule's kind does not have.
- **TEST-9** Each requirement of this section has a test on made-up projects, with a negative case
  beside each: FACT-12 with a conditional of two constants, a branch read through an import (FACT-10),
  a nested conditional, a conditional bound to a `const`, the same conditional read through an import
  of that `const`, two branches of the same value, a branch that is `undefined`, and a conditional inside a template, which is a
  part known only at run time; RULE-19 with `client.extend({ … }).post(…)` matched by a rule naming
  `client.extend.post`, a bare `post` rule still matching it, and `http.post(…)` not matched by the
  qualified rule, `this.client.extend({ … }).post(…)` matched by it, since a member read off `this` is
  written without it, `other.client.extend({ … }).post(…)` not matched, since a chained name is
  compared whole, `api.post(…)` after `const api = client.extend({ … })` in the same function matched
  and at a module's top not matched, a group call named with a namespace through a chain, and a C# chain
  `client.Extend(…).Post(…)` matched by a rule naming `Extend.Post`; FACT-13 and RULE-17 with a helper the rule names, linked exactly to a route with a
  parameter, the same call written over several lines, a helper whose argument is a run-time value,
  which makes one call end of no value, a helper the rule does not name, which stays a call end of no value, and a helper call
  passed to a call the rule does not name, which makes no end, a helper nested in a helper, a
  conditional branch that is a helper call, a helper whose argument is a conditional, which makes an
  end for each branch, a helper with no string at the format's position, which leaves the outer
  argument a call end of no value, and a rule with formats in one pack beside a rule naming the same
  call without them in another; RULE-18 with a rule with formats read,
  an argument given by position and by name (read, and matching nothing in this slice), and refused rules with a format with no name and one
  whose argument is neither a position nor a name. TEST-1's
  made-up front end gains a call through a helper and a call choosing between two paths, each linked
  exactly to the API.

Risks this section accepts:

- FACT-12 makes a call end of each branch, so a branch the code never takes still links: a link that
  looks real and is only possible. A condition is never read.
- RULE-19 widens what a qualified name matches: a rule that named a chained call with a qualifier
  matched nothing before and may match now; a rule with no qualifier matches as before.
- RULE-17 trusts the pack: a helper named as a format that does not build a path from that argument
  makes a call end of a string that is not a path, which matches nothing or a wrong route.
- A path built by a helper the pack does not name, by a helper of a helper, or by a helper call bound
  to a name before it is passed, stays a call end of no value, listed as may be affected.
- A chained name is compared whole, so a chain that starts from an object other than `this` must be
  named from its start; a written qualified name is compared the same way today.
- A client made at a module's top and used in a function gives no chain, so a call on it is matched
  by its written name (`api.post`), not through the call that made it.

Alternatives considered here: the analyzer reading through any helper call whose first argument is a
constant (rejected, owner's choice: it would also read through `path.join`, `encodeURIComponent` and
`new URL`, and make exact links that are wrong, where a named helper is the pack's to vouch for); the
analyzer reading `unreported` in `impact` and `links` (rejected, owner's choice, as above); a reader
reporting a helper call's value as the outer argument's own (rejected, session's call: the value is
worked out across files only for a string use of its own, FACT-10, and the outer argument's own use
would need that work again); naming the helper itself as a call in RULE-3's call form, which already
makes a call end of its argument (rejected, session's call: that end has the method any, not the outer
call's, and the outer argument's end of no value stays on the list of places that may be affected);
the built-in reader writing a chained call's name with the calls before it (rejected, session's call,
from the review: the receiver chain already says it, a C# chained call would not match, and what
`links` shows would change); listing only the call ends of no value as places that may be affected,
and not the constant ones that matched nothing (rejected, session's call: IMP-4 lists those because a
route or procedure the rules read wrongly leaves its callers unmatched, and dropping them would hide
that; the bare-name rule is what makes most of them, and narrowing it is the pack's).
