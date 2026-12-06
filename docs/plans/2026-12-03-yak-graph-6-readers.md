# yak-graph 6: the C# and SQL readers: implementation plan

**Goal:** two reader programs speak the reader protocol of plan 5: a C# reader on Roslyn that reads C#
projects from their source alone, and a SQL reader on Microsoft's T-SQL parser that reads `.sql` scripts.
Each is tested in .NET against made-up projects and the protocol's schema, and the gates and CI build and
test them on all five targets.

**Architecture:** a .NET solution in `readers/` with four projects. `Protocol` is the library both readers
share (SQL-4): the facts as records, the messages written one JSON line each, and `Session`, which answers
the analyzer's `hello`, `read` and `shutdown` on standard input and output. `Sql` is the program
`yak-reader-sql`, and `CSharp` the program `yak-reader-csharp`; each `Main` is one call to `Session.Run`
with its reader. `Tests` runs both readers in process on made-up projects in a temporary folder, and checks
every line they print against `tests/reader/protocol.schema.json`. The build leaves the readers under
`target/readers/`, beside the Rust build, where the last plan's Rust tests look for them. The protocol gains
one message, `note`, for what the C# reader does not follow in a project file (CS-2): plan 5's analyzer
reads it into `Facts::notes`. This is plan 6 of 7, its own pull request stacked on plan 5's.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** CS-1 to CS-4, SQL-1 to SQL-4, READ-1, READ-5, FACT-7, TEST-4, TEST-6, AMD-2

## Global constraints

- A reader reads one language's files in one project and reports facts. It reports what is in the code
  and nothing about what a link means: no knowledge of a framework's routes, a mediator or a stored
  procedure call (READ-1).
- A reader never runs the project's code, never writes inside a checkout, never uses the network, and
  starts no program; this repository tests that of the two readers built here (READ-5, TEST-6).
- The C# reader is a .NET program on Roslyn (`Microsoft.CodeAnalysis.CSharp`), source-only: one compilation
  per C# project from that project's `.cs` files, with references only to the assemblies of the .NET
  runtime it runs on (its trusted platform assemblies). Types from any other framework are unresolved and
  named as written. It does not load MSBuild, restore packages, or evaluate any project file (CS-1).
- Its extensions are `.cs`, `.csproj` and `.props`. A C# project is each `.csproj`, read as XML text; its
  `.cs` files are those under its folder and not under a deeper `.csproj`'s, leaving out `bin` and `obj`; a
  `ProjectReference` adds the referenced project's declarations; a `PackageReference` names a package. With
  `ImplicitUsings` on, the plain SDK's and the web SDK's global usings, as the `.csproj`'s SDK adds them;
  `<Using>` items as global usings. The `Directory.Build.props` files in the project's folder and above it,
  and a `Directory.Packages.props` there, are read for the same properties and items, and for central
  package versions. A `Compile` item, a condition or an import is not followed, and the project's facts say
  so once (CS-2).
- A symbol the compilation cannot resolve is reported by the name it was written as, with the namespaces
  its file's `using` directives name as candidates; none is picked (CS-3).
- A generic type's type arguments are kept in type relations and in references (CS-4).
- The SQL reader is a .NET program on `Microsoft.SqlServer.TransactSql.ScriptDom`, and reads `.sql` files
  only (SQL-1). It declares each schema object a script creates or alters (procedure, function, view,
  table, type), by schema and name, `dbo` when none is named; it reports a reference from an object to each
  object its body names. Names compare without brackets and without regard to letter case; a three-part
  name's database is kept on the reference, which matches by schema and name; a synonym is declared and not
  followed (SQL-2). A procedure run with a name that is not a constant is a string use with no value
  (SQL-3). The two readers are separate programs, one per language, sharing a .NET library for the protocol
  (SQL-4).
- An attribute given no positional argument is a string use of `""` at the first position, with the
  attribute's name and the symbol it is on (FACT-7).
- The tests that start the readers need the .NET runtime; CI installs it on all five targets (TEST-4). The
  readers' own tests, in .NET, read made-up C# and SQL projects and check the facts against expected facts
  written in the test and against the protocol's schema; one test per reader checks that reading a project
  changes no file in it (TEST-6).
- CONTRIBUTING.md's "Toolchain" gains the .NET 10 SDK; "The gates" gain, before `cargo test`, one command
  that builds and tests the readers, which leaves the built readers where the Rust tests look for them. CI
  runs it on all five targets (AMD-2).

## The decisions this plan makes

1. **The protocol gains `note`** (`path`, `text`), the one way a reader says what it did not follow in a
   file. CS-2 says the project's facts say so once, and plan 5's messages had no place for it. The analyzer
   reads it into `Facts::notes`, and a note on a file the reader was not given breaks the protocol, as any
   fact does. The C# reader sends one per project file, after the facts of the files: "not followed, as
   the reader reads project files as text: " and each thing, joined by `; `, in order: "a Compile item",
   "a condition", "an import", and each project reference that is not among the project's files. Nothing
   shows notes yet: the last plan's answer does.
2. **The solution.** `readers/Readers.slnx`, built for `net10.0` with nullable references, documentation
   comments and warnings as errors, invariant globalization, and the four packages pinned to exact versions
   in `readers/Directory.Packages.props`: `Microsoft.CodeAnalysis.CSharp` 5.12.0,
   `Microsoft.SqlServer.TransactSql.ScriptDom` 180.154.0, `xunit.v3` 4.0.3 and `JsonSchema.Net` 9.7.1. Each
   reader is version 0.1.0, which its `hello` gives. Its build goes to `target/readers/`, so the built
   readers are `target/readers/bin/CSharp/debug/yak-reader-csharp.dll` and
   `target/readers/bin/Sql/debug/yak-reader-sql.dll`, and `target/` is already ignored. The readers roll
   forward to a later major .NET runtime when 10 is not installed, so a machine with only a later runtime
   can run them.
3. **The tests run on Microsoft.Testing.Platform,** through `xunit.v3`: the .NET 10 SDK's `dotnet test`
   refuses the older VSTest runner, so `global.json` at the repository's root names the platform. The gate
   is `dotnet test --solution readers/Readers.slnx`.
4. **The tests run each reader in process:** `Session.Run` takes the input, output and error writers, and
   `Project` writes a made-up project into a temporary folder, runs one `read` of all its files, and returns
   the lines printed. Every line is checked against the schema, found by walking up from the test's folder,
   and the facts are compared as JSON text, written in the test.
5. **The SQL reader's facts.** A procedure is `procedure`, and every other object `object`. A reference's
   `within` is the full name of the object whose script names it, `name` the name as written without
   brackets (a three-part name keeps its database), and `full` the declared object's `SCHEMA.NAME` when the
   project declares one by that schema and name, letter case aside. A temporary table, a common table
   expression, and `inserted` and `deleted` are not references. `EXEC (@sql)`, `EXEC @name` and
   `sp_executesql` are string uses, each the argument at position 0 of a call to `EXEC` or `sp_executesql`,
   unresolved: a constant when every part of the string is one, else no value. A script that does not parse is `unparsed`, with its first
   error's line.
6. **The C# reader's facts.** A type's declaration has its namespace, or the type it is in; a member's, the
   type it is in. A method's overloads are one member. A record's positional parameters are members. A
   relation runs from a type to each type in its base list, with its type arguments, and from a member to
   the member it overrides or implements, explicitly or not. A reference is each name used that is a type
   or a member, its `within` the nearest member or type around it; a name the compilation resolves has its
   `full`, metadata ones included, since a rule may name a runtime type; one it does not, its namespaces:
   the file's own `using` directives', then the project's global ones. A string use is a constant, a
   template from interpolation or `+`, or no value when the expression is text the reader cannot work out;
   a receiver chain is followed through locals assigned once, 16 steps at most. Files under no `.csproj` are
   one project, compiled together.
7. **What the C# reader reads of project files:** `ImplicitUsings` (`enable` or `true`), `Version`,
   `IsPackable` (true when not set) and `PackageId`, each the last value the props and then the `.csproj`
   give; `Using` items with `Include`, `Alias`, `Static` and `Remove`; a `PackageReference`'s version from
   its `Version` attribute, its `Version` element, its `VersionOverride`, or else the central version. A
   packable project publishes a package named by its `PackageId`, else its `.csproj`'s name, on the
   `PackageId`'s line in the `.csproj`, else line 1.
8. **AMD-2's Rust half is the last plan's:** a Rust test that needs a reader and finds none built, failing
   with one line naming the gate's command, comes with the first Rust test that starts a reader, which is
   the last plan's proof (TEST-1, TEST-2).
9. **CI installs the .NET 10 SDK** with `actions/setup-dotnet`, pinned by commit, on every target before
   the Rust tests, and runs the readers' gate with `DOTNET_SYSTEM_GLOBALIZATION_INVARIANT`, since the
   manylinux images have no ICU.
10. **The tasks are applied whole,** as in plans 2 to 5: the plan format's test globs match neither
    `src/**/tests.rs` nor the readers' tests.

## Review focus

- **The SDK's lists of implicit usings** are held by the reader, as of the .NET 10 SDK; a later SDK may add
  to them. A name a missing global using would have resolved is reported unresolved, and the answer counts
  those (IMP-5). Read in review.
- **A large project's compilation** is built in memory, once per project, with the projects it references
  built first; nothing bounds its size but the analyzer's 300 seconds for a `read`. No test reads a large
  project.
- **A cycle of project references** is broken at the project being built, which then lacks the other's
  declarations. No test builds a cycle.
- **A SQL script with several batches and `GO`:** ScriptDom parses them as one script; the reader reads
  every batch's statements. No test has two procedures with the same name in one file.
- **Text that is not UTF-8:** both readers read files as .NET reads them by default, UTF-8 with a byte-order
  mark honoured; a file in another code page is read as UTF-8. No test writes one.

### Task 1: The reader protocol's note

**Implements:** CS-2

**Test:** `cargo test --release --locked --bins -- readers::`

**Files:**
- Modify: `tests/reader/protocol.schema.json`, `src/facts.rs`, `src/readers/protocol.rs`,
  `src/readers/protocol/tests.rs`, `src/readers/external.rs`, `src/readers/external/tests.rs`,
  `src/readers/run.rs`, `src/readers/built_in.rs`

**Interfaces:**
- Consumes: plan 5's `protocol::message`, `External`'s reading of a `read`'s answer, and `run::Read::take`.
- Produces: the `note` message in the schema; `facts::Note { path, text }` and `Facts::notes`;
  `protocol::Message::Note`.

- [ ] **Step 1: Write the failing tests**

The protocol's test reads a `note` line, and the external reader's test has a reader say one.

```rust edit path=src/readers/protocol/tests.rs
<<<<<<< find

use super::{Hello, Message, hello, message, read, shutdown};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Piece, Published, Receiver, Reference, Relation, Site,
    StringUse, SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::rules::Position;

=======

use super::{Hello, Message, hello, message, read, shutdown};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Note, Piece, Published, Receiver, Reference, Relation,
    Site, StringUse, SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::rules::Position;

>>>>>>> replace
<<<<<<< find
        r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 3: ; expected"}"#,
        r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","version":"2.1.0","file":"Api.csproj","line":4}"#,
        r#"{"type":"dependency","ecosystem":"npm","name":"left-pad","range":null,"file":"package.json","line":9}"#,
        r#"{"type":"done"}"#,
        r#"{"type":"failed","reason":"the project file cannot be read"}"#,
    ];
=======
        r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 3: ; expected"}"#,
        r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","version":"2.1.0","file":"Api.csproj","line":4}"#,
        r#"{"type":"dependency","ecosystem":"npm","name":"left-pad","range":null,"file":"package.json","line":9}"#,
        r#"{"type":"note","path":"Api.csproj","text":"not followed: a condition"}"#,
        r#"{"type":"done"}"#,
        r#"{"type":"failed","reason":"the project file cannot be read"}"#,
    ];
>>>>>>> replace
<<<<<<< find
                file: "package.json".to_owned(),
                line: 9,
            })),
            Ok(Message::Done),
            Ok(Message::Failed("the project file cannot be read".to_owned())),
        ]
=======
                file: "package.json".to_owned(),
                line: 9,
            })),
            Ok(Message::Note(Note {
                path: "Api.csproj".to_owned(),
                text: "not followed: a condition".to_owned(),
            })),
            Ok(Message::Done),
            Ok(Message::Failed("the project file cannot be read".to_owned())),
        ]
>>>>>>> replace
```

```rust edit path=src/readers/external/tests.rs
<<<<<<< find

use super::{External, LONGEST_LINE, Limits, Session, State};
use crate::facts::Ecosystem;
use crate::facts::{Declaration, Facts, File, Published, SymbolKind, Unparsed};
use crate::files::{File as Listed, Kind, Listing};
use crate::hand_off::store::{self, Project, Start, Supply};
use crate::readers::protocol::{hello, read, shutdown};
=======

use super::{External, LONGEST_LINE, Limits, Session, State};
use crate::facts::Ecosystem;
use crate::facts::{Declaration, Facts, File, Note, Published, SymbolKind, Unparsed};
use crate::files::{File as Listed, Kind, Listing};
use crate::hand_off::store::{self, Project, Start, Supply};
use crate::readers::protocol::{hello, read, shutdown};
>>>>>>> replace
<<<<<<< find
            r#"{"type":"file","path":"src/Items.cs","declarations":[{"kind":"type","name":"Items","namespace":"Api","line":3}]}"#,
        );
        reader.say(r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 2: } expected"}"#);
        reader.say(r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","file":"Api.csproj","line":4}"#);
        reader.say(r#"{"type":"done"}"#);
        reader.hear();
=======
            r#"{"type":"file","path":"src/Items.cs","declarations":[{"kind":"type","name":"Items","namespace":"Api","line":3}]}"#,
        );
        reader.say(r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 2: } expected"}"#);
        reader.say(r#"{"type":"note","path":"src/Items.cs","text":"a condition is not followed"}"#);
        reader.say(r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","file":"Api.csproj","line":4}"#);
        reader.say(r#"{"type":"done"}"#);
        reader.hear();
>>>>>>> replace
<<<<<<< find
                path: "src/Broken.cs".to_owned(),
                reason: "line 2: } expected".to_owned(),
            }],
        })
    );
    assert_eq!(second, Outcome::Read(Facts::default()));
=======
                path: "src/Broken.cs".to_owned(),
                reason: "line 2: } expected".to_owned(),
            }],
            notes: vec![Note {
                path: "src/Items.cs".to_owned(),
                text: "a condition is not followed".to_owned(),
            }],
        })
    );
    assert_eq!(second, Outcome::Read(Facts::default()));
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- readers::
```

Expected: the build fails: `Note` is not in `crate::facts`, and `Message` has no `Note`.

- [ ] **Step 3: Write the code**

```json edit path=tests/reader/protocol.schema.json
<<<<<<< find
    { "$ref": "#/$defs/unparsed" },
    { "$ref": "#/$defs/published" },
    { "$ref": "#/$defs/dependency" },
    { "$ref": "#/$defs/done" },
    { "$ref": "#/$defs/failed" }
  ],
=======
    { "$ref": "#/$defs/unparsed" },
    { "$ref": "#/$defs/published" },
    { "$ref": "#/$defs/dependency" },
    { "$ref": "#/$defs/note" },
    { "$ref": "#/$defs/done" },
    { "$ref": "#/$defs/failed" }
  ],
>>>>>>> replace
<<<<<<< find
      "required": ["type", "ecosystem", "name", "file", "line"],
      "additionalProperties": false
    },
    "done": {
      "type": "object",
      "description": "The end of a `read`'s facts.",
=======
      "required": ["type", "ecosystem", "name", "file", "line"],
      "additionalProperties": false
    },
    "note": {
      "type": "object",
      "description": "What the reader did not follow in a file it was given, said once for the file (yak-graph spec CS-2).",
      "properties": {
        "type": { "const": "note" },
        "path": { "$ref": "#/$defs/text" },
        "text": { "$ref": "#/$defs/text" }
      },
      "required": ["type", "path", "text"],
      "additionalProperties": false
    },
    "done": {
      "type": "object",
      "description": "The end of a `read`'s facts.",
>>>>>>> replace
```

```rust edit path=src/facts.rs
<<<<<<< find
    /// The files given that did not parse or could not be read, which are not among the files read
    /// (yak-graph spec FACT-5).
    pub unparsed: Vec<Unparsed>,
}

/// A file a reader was given and could not read: it does not parse, or cannot be read (yak-graph spec
=======
    /// The files given that did not parse or could not be read, which are not among the files read
    /// (yak-graph spec FACT-5).
    pub unparsed: Vec<Unparsed>,
    /// What a reader did not follow in the files it was given, each file's said once (yak-graph spec CS-2).
    pub notes: Vec<Note>,
}

/// What a reader did not follow in a file it was given, as a project file's condition or import, said once
/// for the file (yak-graph spec CS-2).
#[derive(Debug, PartialEq)]
pub struct Note {
    /// The file's path from the project's root, with `/` between folders.
    pub path: String,
    /// What was not followed, as the reader says it.
    pub text: String,
}

/// A file a reader was given and could not read: it does not parse, or cannot be read (yak-graph spec
>>>>>>> replace
```

```rust edit path=src/readers/protocol.rs
<<<<<<< find
use serde_json::{Map, Value as Json, json};

use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Piece, Published, Receiver, Reference, Relation, Site,
    StringUse, SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::rules::Position;

=======
use serde_json::{Map, Value as Json, json};

use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Note, Piece, Published, Receiver, Reference, Relation,
    Site, StringUse, SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::rules::Position;

>>>>>>> replace
<<<<<<< find
    Published(Published),
    /// A package the project depends on (yak-graph spec FACT-6).
    Dependency(Dependency),
    /// The end of the facts of a `read`.
    Done,
    /// The reader could not read the project, with its one line saying why.
=======
    Published(Published),
    /// A package the project depends on (yak-graph spec FACT-6).
    Dependency(Dependency),
    /// What the reader did not follow in a file it was given (yak-graph spec CS-2).
    Note(Note),
    /// The end of the facts of a `read`.
    Done,
    /// The reader could not read the project, with its one line saying why.
>>>>>>> replace
<<<<<<< find
        "unparsed" => unparsed(fields).map(Message::Unparsed).map_err(within),
        "published" => published(fields).map(Message::Published).map_err(within),
        "dependency" => dependency(fields).map(Message::Dependency).map_err(within),
        "done" => Ok(Message::Done),
        "failed" => text(fields, "reason").map(Message::Failed).map_err(within),
        other => Err(format!("`{other}` is not a message of protocol version {VERSION}")),
=======
        "unparsed" => unparsed(fields).map(Message::Unparsed).map_err(within),
        "published" => published(fields).map(Message::Published).map_err(within),
        "dependency" => dependency(fields).map(Message::Dependency).map_err(within),
        "note" => note(fields).map(Message::Note).map_err(within),
        "done" => Ok(Message::Done),
        "failed" => text(fields, "reason").map(Message::Failed).map_err(within),
        other => Err(format!("`{other}` is not a message of protocol version {VERSION}")),
>>>>>>> replace
<<<<<<< find
    })
}

/// A package the project publishes.
fn published(fields: &Map<String, Json>) -> Result<Published, String> {
    Ok(Published {
=======
    })
}

/// What the reader did not follow in a file.
fn note(fields: &Map<String, Json>) -> Result<Note, String> {
    Ok(Note {
        path: text(fields, "path")?,
        text: text(fields, "text")?,
    })
}

/// A package the project publishes.
fn published(fields: &Map<String, Json>) -> Result<Published, String> {
    Ok(Published {
>>>>>>> replace
```

```rust edit path=src/readers/external.rs
<<<<<<< find
                    facts.unparsed.push(unparsed);
                    path
                }
                Ok(Message::Published(published)) => {
                    facts.published.push(published);

=======
                    facts.unparsed.push(unparsed);
                    path
                }
                Ok(Message::Note(note)) => {
                    let path = note.path.clone();

                    facts.notes.push(note);
                    path
                }
                Ok(Message::Published(published)) => {
                    facts.published.push(published);

>>>>>>> replace
```

```rust edit path=src/readers/run.rs
<<<<<<< find
                self.facts.published.extend(facts.published);
                self.facts.dependencies.extend(facts.dependencies);
                self.facts.unparsed.extend(facts.unparsed);
            }
            Outcome::Skipped(line) => {
                self.skips.push(Skip::Part {
=======
                self.facts.published.extend(facts.published);
                self.facts.dependencies.extend(facts.dependencies);
                self.facts.unparsed.extend(facts.unparsed);
                self.facts.notes.extend(facts.notes);
            }
            Outcome::Skipped(line) => {
                self.skips.push(Skip::Part {
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find
                reason: reason.clone(),
            })
            .collect(),
    }
}

=======
                reason: reason.clone(),
            })
            .collect(),
        notes: Vec::new(),
    }
}

>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- readers::
```

Expected: every test under `readers::` passes, `reads_the_readers_other_messages` and
`reads_each_project_in_one_session_and_shuts_it_down_after_the_last` among them.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add tests/reader src/facts.rs src/readers
git commit -m "feat(graph): let a reader say what it did not follow in a file"
```

Expected: every gate passes with no warning; the commit is made on `feat/yak-graph-readers`.

### Task 2: The protocol library and the SQL reader

**Implements:** SQL-1, SQL-2, SQL-3, SQL-4, READ-1, READ-5, TEST-6

**Test:** `dotnet test --solution readers/Readers.slnx`

**Files:**
- Create: `global.json`, `readers/Directory.Build.props`, `readers/Directory.Packages.props`,
  `readers/Readers.slnx`, `readers/Protocol/Protocol.csproj`, `readers/Protocol/Facts.cs`,
  `readers/Protocol/Messages.cs`, `readers/Protocol/Session.cs`, `readers/Sql/Sql.csproj`,
  `readers/Sql/Program.cs`, `readers/Sql/SqlReader.cs`, `readers/Tests/Tests.csproj`,
  `readers/Tests/Projects.cs`, `readers/Tests/SessionTests.cs`, `readers/Tests/SqlReaderTests.cs`

**Interfaces:**
- Consumes: the protocol's schema, `tests/reader/protocol.schema.json`, with task 1's `note`.
- Produces: `Yak.Readers.Protocol`: `IReader` (`Name`, `Version`, `Extensions`, `Read(root, files,
  messages)`), `Messages` (`File`, `Unparsed`, `Published`, `Dependency`, `Note`), `Session.Run`, and the
  fact records; `Yak.Readers.Sql.SqlReader`; the tests' `Project` (`Read`, `Lines`, `Expect`, `Snapshot`).

- [ ] **Step 1: Write the build files and the failing tests**

```json path=global.json
{
  "test": {
    "runner": "Microsoft.Testing.Platform"
  }
}
```

```xml path=readers/Directory.Build.props
<Project>
  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <LangVersion>latest</LangVersion>
    <Nullable>enable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <GenerateDocumentationFile>true</GenerateDocumentationFile>
    <InvariantGlobalization>true</InvariantGlobalization>
    <RollForward>Major</RollForward>
    <IncludeSourceRevisionInInformationalVersion>false</IncludeSourceRevisionInInformationalVersion>
    <ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally>
    <ArtifactsPath>$(MSBuildThisFileDirectory)../target/readers</ArtifactsPath>
  </PropertyGroup>
</Project>
```

```xml path=readers/Directory.Packages.props
<Project>
  <ItemGroup>
    <PackageVersion Include="JsonSchema.Net" Version="[9.7.1]" />
    <PackageVersion Include="Microsoft.SqlServer.TransactSql.ScriptDom" Version="[180.154.0]" />
    <PackageVersion Include="xunit.v3" Version="[4.0.3]" />
  </ItemGroup>
</Project>
```

```xml path=readers/Readers.slnx
<Solution>
  <Project Path="Protocol/Protocol.csproj" />
  <Project Path="Sql/Sql.csproj" />
  <Project Path="Tests/Tests.csproj" />
</Solution>
```

```xml path=readers/Tests/Tests.csproj
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>Yak.Readers.Tests</AssemblyName>
    <RootNamespace>Yak.Readers.Tests</RootNamespace>
    <IsPackable>false</IsPackable>
    <GenerateDocumentationFile>false</GenerateDocumentationFile>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../Sql/Sql.csproj" />
    <PackageReference Include="JsonSchema.Net" />
    <PackageReference Include="xunit.v3" />
  </ItemGroup>
</Project>
```

```csharp path=readers/Tests/Projects.cs
// Made-up projects written for a test, read by a reader, and what it printed, each line checked against the
// protocol's schema (yak-graph spec TEST-6, PROTO-6).

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using Json.Schema;
using Xunit;
using Yak.Readers.Protocol;

namespace Yak.Readers.Tests;

/// <summary>A made-up project in a folder of its own, removed when the test ends.</summary>
internal sealed class Project : IDisposable
{
    /// <summary>The protocol's schema, from the repository's <c>tests/reader/</c>.</summary>
    private static readonly Lazy<JsonSchema> Schema = new(() => JsonSchema.FromText(File.ReadAllText(SchemaPath())));

    /// <summary>A project of the files given, each path from the root with its text.</summary>
    public Project(params (string Path, string Text)[] files)
    {
        ArgumentNullException.ThrowIfNull(files);
        Root = Path.Combine(Path.GetTempPath(), "yak-readers-" + Guid.NewGuid().ToString("N"));

        foreach (var (path, text) in files)
        {
            var full = Path.Combine(Root, path);

            Directory.CreateDirectory(Path.GetDirectoryName(full)!);
            File.WriteAllText(full, text);
        }

        Files = [.. files.Select(file => file.Path).Order(StringComparer.Ordinal)];
    }

    /// <summary>The project's root.</summary>
    public string Root { get; }

    /// <summary>The paths of its files, from the root, sorted.</summary>
    public IReadOnlyList<string> Files { get; }

    /// <summary>What the reader prints for a <c>read</c> of every file of the project, one message to a line, each checked against the schema.</summary>
    public IReadOnlyList<JsonNode> Read(IReader reader) => Read(reader, Files);

    /// <summary>What the reader prints for a <c>read</c> of the files given, one message to a line, each checked against the schema.</summary>
    public IReadOnlyList<JsonNode> Read(IReader reader, IReadOnlyList<string> files)
    {
        ArgumentNullException.ThrowIfNull(reader);

        using var output = new StringWriter();

        reader.Read(Root, files, new Messages(output));

        return Lines(output.ToString());
    }

    /// <summary>Each file under the root, with its bytes and when it was last written.</summary>
    public IReadOnlyList<(string Path, string Bytes, DateTime Written)> Snapshot() =>
        [.. Directory.EnumerateFiles(Root, "*", SearchOption.AllDirectories)
            .Order(StringComparer.Ordinal)
            .Select(path => (path, Convert.ToBase64String(File.ReadAllBytes(path)), File.GetLastWriteTimeUtc(path)))];

    /// <inheritdoc />
    public void Dispose() => Directory.Delete(Root, recursive: true);

    /// <summary>Each line printed, read as JSON and checked against the protocol's schema.</summary>
    public static IReadOnlyList<JsonNode> Lines(string printed)
    {
        ArgumentNullException.ThrowIfNull(printed);
        Assert.EndsWith("\n", printed, StringComparison.Ordinal);

        var lines = printed[..^1].Split('\n');
        var messages = new List<JsonNode>();

        foreach (var line in lines)
        {
            using var document = JsonDocument.Parse(line);
            var result = Schema.Value.Evaluate(document.RootElement);

            Assert.True(result.IsValid, $"the line does not follow the protocol's schema: {line}");
            messages.Add(JsonNode.Parse(line)!);
        }

        return messages;
    }

    /// <summary>Asserts that the messages are those expected, each written as JSON.</summary>
    public static void Expect(IReadOnlyList<JsonNode> messages, params string[] expected)
    {
        ArgumentNullException.ThrowIfNull(messages);
        ArgumentNullException.ThrowIfNull(expected);
        Assert.Equal(
            expected.Select(line => JsonNode.Parse(line)!.ToJsonString()),
            messages.Select(message => message.ToJsonString()));
    }

    /// <summary>The schema's path: the repository's <c>tests/reader/protocol.schema.json</c>, found above the tests' folder.</summary>
    private static string SchemaPath()
    {
        for (var folder = new DirectoryInfo(AppContext.BaseDirectory); folder is not null; folder = folder.Parent)
        {
            var path = Path.Combine(folder.FullName, "tests", "reader", "protocol.schema.json");

            if (File.Exists(path))
            {
                return path;
            }
        }

        throw new FileNotFoundException("the protocol's schema is not in tests/reader/ above the tests' folder");
    }
}
```

```csharp path=readers/Tests/SessionTests.cs
// A reader's session with the analyzer, on the SQL reader (yak-graph spec PROTO-1 to PROTO-5).

using System.IO;
using System.Text.Json;
using Xunit;
using Yak.Readers.Protocol;
using Yak.Readers.Sql;

namespace Yak.Readers.Tests;

/// <summary>How a reader speaks the protocol.</summary>
public sealed class SessionTests
{
    [Fact]
    public void AnswersTheHelloReadsEachProjectAndEndsOnShutdown()
    {
        using var project = new Project(("Items.sql", "CREATE TABLE dbo.Items (Id INT);\n"));
        using var output = new StringWriter();
        var input = new StringReader(
            "{\"type\":\"hello\",\"protocol\":1}\n" +
            $"{{\"type\":\"read\",\"root\":{JsonSerializer.Serialize(project.Root)},\"files\":[\"Items.sql\"]}}\n" +
            "{\"type\":\"read\",\"root\":\"/work\"}\n" +
            "{\"type\":\"shutdown\"}\n" +
            "{\"type\":\"read\",\"root\":\"/work\",\"files\":[]}\n");

        Assert.Equal(0, Session.Run(new SqlReader(), input, output, TextWriter.Null));
        Project.Expect(
            Project.Lines(output.ToString()),
            """{"type":"hello","protocols":[1],"name":"sql","version":"0.1.0","extensions":[".sql"]}""",
            """{"type":"file","path":"Items.sql","declarations":[{"kind":"object","name":"Items","namespace":"dbo","line":1}]}""",
            """{"type":"done"}""",
            """{"type":"failed","reason":"the read request has no root or no files"}""");
    }

    [Fact]
    public void EndsOnALineThatIsNotAMessageWithALineOnStandardError()
    {
        using var output = new StringWriter();
        using var errors = new StringWriter();

        Assert.Equal(1, Session.Run(new SqlReader(), new StringReader("{\"type\":\"read\"\n"), output, errors));
        Assert.Equal(string.Empty, output.ToString());
        Assert.StartsWith("a line from the analyzer is not a message: ", errors.ToString(), System.StringComparison.Ordinal);
    }
}
```

```csharp path=readers/Tests/SqlReaderTests.cs
// The SQL reader on made-up database projects (yak-graph spec SQL-1 to SQL-3, FACT-5, TEST-6).

using Xunit;
using Yak.Readers.Sql;

namespace Yak.Readers.Tests;

/// <summary>What the SQL reader reports of made-up scripts.</summary>
public sealed class SqlReaderTests
{
    [Fact]
    public void DeclaresEachObjectAndReferencesWhatItsBodyNamesByTheNameItWasDeclaredWith()
    {
        using var project = new Project(
            ("Tables/Items.sql", "CREATE TABLE [dbo].[Items]\n(\n    Id INT NOT NULL,\n    Name NVARCHAR(50) NOT NULL\n);\n"),
            ("Procedures/GetItem.sql",
                "CREATE PROCEDURE GetItem\n    @id INT\nAS\nBEGIN\n    SELECT Id, Name FROM [DBO].[items] WHERE Id = @id;\n" +
                "    EXEC Audit.WriteEntry @id;\nEND\n"),
            ("Procedures/WriteEntry.sql",
                "CREATE OR ALTER PROCEDURE [Audit].[WriteEntry]\n    @id INT\nAS\n    INSERT INTO Audit.Entries (ItemId) VALUES (@id);\n"),
            ("Views/Report.sql",
                "CREATE VIEW dbo.Report\nAS\nWITH Recent AS (SELECT Id FROM dbo.Items)\n" +
                "SELECT r.Id, dbo.Label(r.Id) AS Label FROM Recent r JOIN Archive.dbo.Items a ON a.Id = r.Id;\n"));

        Project.Expect(
            project.Read(new SqlReader()),
            """{"type":"file","path":"Procedures/GetItem.sql","declarations":[{"kind":"procedure","name":"GetItem","namespace":"dbo","line":1}],"references":[{"within":"dbo.GetItem","to":{"name":"DBO.items","full":"dbo.Items"},"line":5},{"within":"dbo.GetItem","to":{"name":"Audit.WriteEntry","full":"Audit.WriteEntry"},"line":6}]}""",
            """{"type":"file","path":"Procedures/WriteEntry.sql","declarations":[{"kind":"procedure","name":"WriteEntry","namespace":"Audit","line":1}],"references":[{"within":"Audit.WriteEntry","to":{"name":"Audit.Entries"},"line":4}]}""",
            """{"type":"file","path":"Tables/Items.sql","declarations":[{"kind":"object","name":"Items","namespace":"dbo","line":1}]}""",
            """{"type":"file","path":"Views/Report.sql","declarations":[{"kind":"object","name":"Report","namespace":"dbo","line":1}],"references":[{"within":"dbo.Report","to":{"name":"dbo.Items","full":"dbo.Items"},"line":3},{"within":"dbo.Report","to":{"name":"Archive.dbo.Items","full":"dbo.Items"},"line":4},{"within":"dbo.Report","to":{"name":"dbo.Label"},"line":4}]}""");
    }

    [Fact]
    public void ReportsAStatementRunByANameThatIsNotConstantAsAStringWithNoValue()
    {
        using var project = new Project(
            ("Run.sql",
                "CREATE PROCEDURE dbo.Run @sql NVARCHAR(MAX), @name SYSNAME\nAS\nBEGIN\n    EXEC (@sql);\n" +
                "    EXEC sp_executesql @sql;\n    EXEC @name;\n    EXEC ('SELECT 1');\nEND\n"));

        Project.Expect(
            project.Read(new SqlReader()),
            """{"type":"file","path":"Run.sql","declarations":[{"kind":"procedure","name":"Run","namespace":"dbo","line":1}],"strings":[{"within":"dbo.Run","value":null,"site":{"argument":{"call":{"name":"EXEC"},"position":0}},"line":4},{"within":"dbo.Run","value":null,"site":{"argument":{"call":{"name":"sp_executesql"},"position":0}},"line":5},{"within":"dbo.Run","value":null,"site":{"argument":{"call":{"name":"EXEC"},"position":0}},"line":6},{"within":"dbo.Run","value":"SELECT 1","site":{"argument":{"call":{"name":"EXEC"},"position":0}},"line":7}]}""");
    }

    [Fact]
    public void NamesAScriptThatDoesNotParseAndReadsTheRest()
    {
        using var project = new Project(
            ("Broken.sql", "CREATE PROCEDURE dbo.Broken\nAS\n    SELEC Id FROM dbo.Items;\n"),
            ("Items.sql", "CREATE TABLE dbo.Items (Id INT);\n"));

        Project.Expect(
            project.Read(new SqlReader()),
            """{"type":"unparsed","path":"Broken.sql","reason":"line 3: Incorrect syntax near 'SELEC'."}""",
            """{"type":"file","path":"Items.sql","declarations":[{"kind":"object","name":"Items","namespace":"dbo","line":1}]}""");
    }

    [Fact]
    public void ChangesNoFileOfTheProjectItReads()
    {
        using var project = new Project(
            ("Items.sql", "CREATE TABLE dbo.Items (Id INT);\n"),
            ("GetItems.sql", "CREATE PROCEDURE dbo.GetItems AS SELECT Id FROM dbo.Items;\n"));
        var before = project.Snapshot();

        project.Read(new SqlReader());

        Assert.Equal(before, project.Snapshot());
    }
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
dotnet test --solution readers/Readers.slnx
```

Expected: the build fails: the solution's `Protocol` and `Sql` projects do not exist.

- [ ] **Step 3: Write the code**

```xml path=readers/Protocol/Protocol.csproj
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <AssemblyName>Yak.Readers.Protocol</AssemblyName>
    <RootNamespace>Yak.Readers.Protocol</RootNamespace>
  </PropertyGroup>
</Project>
```

```csharp path=readers/Protocol/Facts.cs
// The facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

using System.Collections.Generic;

namespace Yak.Readers.Protocol;

/// <summary>A kind of symbol, at each language's level of detail (yak-graph spec FACT-2).</summary>
public enum SymbolKind
{
    /// <summary>A type: a class, struct, interface, record, enum or delegate.</summary>
    Type,

    /// <summary>A type's method, property, field, event or constant.</summary>
    Member,

    /// <summary>A SQL procedure.</summary>
    Procedure,

    /// <summary>Another SQL schema object: a function, view, table, type or synonym.</summary>
    Object,
}

/// <summary>A symbol a file declares.</summary>
/// <param name="Kind">What kind of symbol it is.</param>
/// <param name="Name">Its simple name.</param>
/// <param name="Namespace">For a symbol declared in no other, its namespace or, in SQL, its schema.</param>
/// <param name="Within">The full name of the symbol it is declared in.</param>
/// <param name="Arity">How many type parameters it takes.</param>
/// <param name="Line">The line it is declared on, from 1.</param>
public sealed record Declaration(SymbolKind Kind, string Name, string? Namespace, string? Within, int Arity, int Line);

/// <summary>A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).</summary>
/// <param name="Name">The name as the code writes it, with the names before it that the code writes.</param>
/// <param name="Full">Its full name, when the reader resolved it.</param>
/// <param name="Namespaces">When it is not resolved, the namespaces its file brings in.</param>
/// <param name="Arity">How many type arguments the use gives it.</param>
public sealed record Target(string Name, string? Full, IReadOnlyList<string> Namespaces, int Arity)
{
    /// <summary>A use of a symbol the reader resolved to its full name.</summary>
    public static Target Resolved(string name, string full, int arity = 0) => new(name, full, [], arity);

    /// <summary>A use of a symbol the reader could not resolve, with the namespaces its file brings in.</summary>
    public static Target Unresolved(string name, IReadOnlyList<string> namespaces, int arity = 0) =>
        new(name, null, namespaces, arity);
}

/// <summary>Which argument of a call or an attribute: its position, from 0, or its name.</summary>
/// <param name="Index">The position, when the argument is given by position.</param>
/// <param name="Name">The name, when the argument is given by name.</param>
public sealed record Position(int? Index, string? Name)
{
    /// <summary>The argument at a position.</summary>
    public static Position At(int index) => new(index, null);

    /// <summary>The argument of a name.</summary>
    public static Position Named(string name) => new(null, name);
}

/// <summary>A string's value (yak-graph spec FACT-4).</summary>
public abstract record Value
{
    /// <summary>A value known only at run time.</summary>
    public static readonly Value Unknown = new UnknownValue();
}

/// <summary>A constant, with its value worked out where it is built from other constants.</summary>
/// <param name="Text">Its text.</param>
public sealed record Constant(string Text) : Value;

/// <summary>Constant text and run-time parts: each piece is text, or <c>null</c> for a run-time part.</summary>
/// <param name="Pieces">The pieces, in order.</param>
public sealed record Template(IReadOnlyList<string?> Pieces) : Value;

/// <summary>Not a constant and not a template: a value from run time.</summary>
public sealed record UnknownValue : Value;

/// <summary>The call a string or a reference is an argument of.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Position">Which of its arguments.</param>
/// <param name="Receiver">The call whose result it is made on, in the same method.</param>
public sealed record Argument(Target Call, Position Position, Receiver? Receiver);

/// <summary>A call whose result another call is made on: a step of a chain.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Strings">Its string arguments.</param>
/// <param name="Outer">The call whose result this one is made on, in turn.</param>
public sealed record Receiver(Target Call, IReadOnlyList<Given> Strings, Receiver? Outer);

/// <summary>A string argument of a receiver's call.</summary>
/// <param name="Position">Which argument.</param>
/// <param name="Value">Its value.</param>
public sealed record Given(Position Position, Value Value);

/// <summary>A use of a symbol.</summary>
/// <param name="Within">The full name of the symbol the use is in, or <c>null</c> outside every symbol.</param>
/// <param name="To">The symbol it names.</param>
/// <param name="Call">When the use is an argument of a call, that call.</param>
/// <param name="Line">The line it is on.</param>
public sealed record Reference(string? Within, Target To, Argument? Call, int Line);

/// <summary>How a string is used (yak-graph spec FACT-1).</summary>
public abstract record Site;

/// <summary>As an argument of a call.</summary>
/// <param name="Argument">The call, and which of its arguments.</param>
public sealed record ArgumentSite(Argument Argument) : Site;

/// <summary>As an attribute's argument.</summary>
/// <param name="Name">The attribute.</param>
/// <param name="Position">Which of its arguments.</param>
public sealed record AttributeSite(Target Name, Position Position) : Site;

/// <summary>As the value assigned to a member of this name.</summary>
/// <param name="Member">The member's name.</param>
public sealed record AssignedSite(string Member) : Site;

/// <summary>As the value of a declared constant, a local assigned once, a property or a field, of this name.</summary>
/// <param name="Symbol">The symbol's name.</param>
public sealed record DeclaredSite(string Symbol) : Site;

/// <summary>A string constant the code uses, and where.</summary>
/// <param name="Within">The full name of the symbol it is in, or <c>null</c> outside every symbol.</param>
/// <param name="Value">Its value.</param>
/// <param name="Site">How it is used.</param>
/// <param name="Line">The line it is on.</param>
public sealed record StringUse(string? Within, Value Value, Site Site, int Line);

/// <summary>A type's relation to a type it implements or extends, or a member's to the member it implements or overrides.</summary>
/// <param name="From">The full name of the type or member, declared in this file.</param>
/// <param name="To">The type or member it implements, extends or overrides.</param>
/// <param name="Arguments">The type arguments it gives that type, in order (yak-graph spec CS-4).</param>
public sealed record Relation(string From, Target To, IReadOnlyList<Target> Arguments);

/// <summary>What one file holds.</summary>
/// <param name="Path">The file's path from the project's root, with <c>/</c> between folders.</param>
public sealed class FileFacts(string Path)
{
    /// <summary>The file's path from the project's root, with <c>/</c> between folders.</summary>
    public string Path { get; } = Path;

    /// <summary>Each symbol the file declares.</summary>
    public List<Declaration> Declarations { get; } = [];

    /// <summary>Each use of a symbol.</summary>
    public List<Reference> References { get; } = [];

    /// <summary>Each string constant the code uses, with where it is used.</summary>
    public List<StringUse> Strings { get; } = [];

    /// <summary>What the file's types implement or extend, and what its members implement or override.</summary>
    public List<Relation> Relations { get; } = [];
}

/// <summary>A package the project publishes or depends on (yak-graph spec FACT-6).</summary>
/// <param name="Ecosystem">Its ecosystem, <c>nuget</c> or <c>npm</c>.</param>
/// <param name="Name">Its name.</param>
/// <param name="Version">For a package published, the version the source states; for a dependency, the range it asks for.</param>
/// <param name="File">The file that names it, by its path from the root.</param>
/// <param name="Line">The line that names it.</param>
public sealed record Package(string Ecosystem, string Name, string? Version, string File, int Line);
```

```csharp path=readers/Protocol/Messages.cs
// The reader's messages, each one JSON object on one line (yak-graph spec PROTO-2 to PROTO-4).

using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;

namespace Yak.Readers.Protocol;

/// <summary>Writes a reader's messages to the analyzer, one JSON object to a line.</summary>
/// <param name="output">Where the lines go: the reader's standard output, or a test's writer.</param>
public sealed class Messages(TextWriter output)
{
    /// <summary>How text is written: as it is, with only what JSON must escape escaped.</summary>
    private static readonly JsonWriterOptions Options = new() { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping };

    /// <summary>The reader's <c>hello</c>: the protocol versions it speaks, its name and version, and its extensions.</summary>
    public void Hello(IReader reader)
    {
        ArgumentNullException.ThrowIfNull(reader);
        Line(json =>
        {
            json.WriteString("type", "hello");
            json.WriteStartArray("protocols");
            json.WriteNumberValue(Session.Protocol);
            json.WriteEndArray();
            json.WriteString("name", reader.Name);
            json.WriteString("version", reader.Version);
            json.WriteStartArray("extensions");

            foreach (var extension in reader.Extensions)
            {
                json.WriteStringValue(extension);
            }

            json.WriteEndArray();
        });
    }

    /// <summary>The facts of one file read.</summary>
    public void File(FileFacts file)
    {
        ArgumentNullException.ThrowIfNull(file);
        Line(json =>
        {
            json.WriteString("type", "file");
            json.WriteString("path", file.Path);
            List(json, "declarations", file.Declarations, Declaration);
            List(json, "references", file.References, Reference);
            List(json, "strings", file.Strings, StringUse);
            List(json, "relations", file.Relations, Relation);
        });
    }

    /// <summary>A file given that could not be read, with why (yak-graph spec FACT-5).</summary>
    public void Unparsed(string path, string reason) =>
        Line(json =>
        {
            json.WriteString("type", "unparsed");
            json.WriteString("path", path);
            json.WriteString("reason", reason);
        });

    /// <summary>A package the project publishes.</summary>
    public void Published(Package package) => PackageLine("published", "version", package);

    /// <summary>A package the project depends on.</summary>
    public void Dependency(Package package) => PackageLine("dependency", "range", package);

    /// <summary>What the reader did not follow in a file, said once (yak-graph spec CS-2).</summary>
    public void Note(string path, string text) =>
        Line(json =>
        {
            json.WriteString("type", "note");
            json.WriteString("path", path);
            json.WriteString("text", text);
        });

    /// <summary>The end of a <c>read</c>'s facts.</summary>
    public void Done() => Line(json => json.WriteString("type", "done"));

    /// <summary>The reader could not read the project, with one line saying why.</summary>
    public void Failed(string reason) =>
        Line(json =>
        {
            json.WriteString("type", "failed");
            json.WriteString("reason", reason);
        });

    /// <summary>Writes one message, and sends it on.</summary>
    private void Line(Action<Utf8JsonWriter> write)
    {
        using var buffer = new MemoryStream();

        using (var json = new Utf8JsonWriter(buffer, Options))
        {
            json.WriteStartObject();
            write(json);
            json.WriteEndObject();
        }

        output.Write(Encoding.UTF8.GetString(buffer.ToArray()));
        output.Write('\n');
        output.Flush();
    }

    /// <summary>A package fact, with its version or range under the name given.</summary>
    private void PackageLine(string type, string versionField, Package package)
    {
        ArgumentNullException.ThrowIfNull(package);
        Line(json =>
        {
            json.WriteString("type", type);
            json.WriteString("ecosystem", package.Ecosystem);
            json.WriteString("name", package.Name);
            json.WriteString(versionField, package.Version);
            json.WriteString("file", package.File);
            json.WriteNumber("line", package.Line);
        });
    }

    /// <summary>A list under a name, left out when it is empty.</summary>
    private static void List<T>(Utf8JsonWriter json, string name, List<T> items, Action<Utf8JsonWriter, T> write)
    {
        if (items.Count == 0)
        {
            return;
        }

        json.WriteStartArray(name);

        foreach (var item in items)
        {
            write(json, item);
        }

        json.WriteEndArray();
    }

    private static void Declaration(Utf8JsonWriter json, Declaration declaration)
    {
        json.WriteStartObject();
        json.WriteString("kind", declaration.Kind switch
        {
            SymbolKind.Type => "type",
            SymbolKind.Member => "member",
            SymbolKind.Procedure => "procedure",
            _ => "object",
        });
        json.WriteString("name", declaration.Name);
        Optional(json, "namespace", declaration.Namespace);
        Optional(json, "within", declaration.Within);
        Count(json, "arity", declaration.Arity);
        json.WriteNumber("line", declaration.Line);
        json.WriteEndObject();
    }

    private static void Reference(Utf8JsonWriter json, Reference reference)
    {
        json.WriteStartObject();
        Optional(json, "within", reference.Within);
        json.WritePropertyName("to");
        Target(json, reference.To);

        if (reference.Call is not null)
        {
            json.WritePropertyName("call");
            Argument(json, reference.Call);
        }

        json.WriteNumber("line", reference.Line);
        json.WriteEndObject();
    }

    private static void StringUse(Utf8JsonWriter json, StringUse use)
    {
        json.WriteStartObject();
        Optional(json, "within", use.Within);
        json.WritePropertyName("value");
        Value(json, use.Value);
        json.WritePropertyName("site");
        json.WriteStartObject();

        switch (use.Site)
        {
            case ArgumentSite site:
                json.WritePropertyName("argument");
                Argument(json, site.Argument);
                break;
            case AttributeSite site:
                json.WriteStartObject("attribute");
                json.WritePropertyName("name");
                Target(json, site.Name);
                json.WritePropertyName("position");
                Position(json, site.Position);
                json.WriteEndObject();
                break;
            case AssignedSite site:
                json.WriteString("assigned", site.Member);
                break;
            case DeclaredSite site:
                json.WriteString("declared", site.Symbol);
                break;
            default:
                throw new ArgumentException($"no site of the kind {use.Site.GetType().Name}", nameof(use));
        }

        json.WriteEndObject();
        json.WriteNumber("line", use.Line);
        json.WriteEndObject();
    }

    private static void Relation(Utf8JsonWriter json, Relation relation)
    {
        json.WriteStartObject();
        json.WriteString("from", relation.From);
        json.WritePropertyName("to");
        Target(json, relation.To);

        if (relation.Arguments.Count > 0)
        {
            json.WriteStartArray("arguments");

            foreach (var argument in relation.Arguments)
            {
                Target(json, argument);
            }

            json.WriteEndArray();
        }

        json.WriteEndObject();
    }

    private static void Target(Utf8JsonWriter json, Target target)
    {
        json.WriteStartObject();
        json.WriteString("name", target.Name);
        Optional(json, "full", target.Full);

        if (target.Namespaces.Count > 0)
        {
            json.WriteStartArray("namespaces");

            foreach (var name in target.Namespaces)
            {
                json.WriteStringValue(name);
            }

            json.WriteEndArray();
        }

        Count(json, "arity", target.Arity);
        json.WriteEndObject();
    }

    private static void Argument(Utf8JsonWriter json, Argument argument)
    {
        json.WriteStartObject();
        json.WritePropertyName("call");
        Target(json, argument.Call);
        json.WritePropertyName("position");
        Position(json, argument.Position);

        if (argument.Receiver is not null)
        {
            json.WritePropertyName("receiver");
            Receiver(json, argument.Receiver);
        }

        json.WriteEndObject();
    }

    private static void Receiver(Utf8JsonWriter json, Receiver receiver)
    {
        json.WriteStartObject();
        json.WritePropertyName("call");
        Target(json, receiver.Call);

        if (receiver.Strings.Count > 0)
        {
            json.WriteStartArray("strings");

            foreach (var given in receiver.Strings)
            {
                json.WriteStartObject();
                json.WritePropertyName("position");
                Position(json, given.Position);
                json.WritePropertyName("value");
                Value(json, given.Value);
                json.WriteEndObject();
            }

            json.WriteEndArray();
        }

        if (receiver.Outer is not null)
        {
            json.WritePropertyName("outer");
            Receiver(json, receiver.Outer);
        }

        json.WriteEndObject();
    }

    private static void Position(Utf8JsonWriter json, Position position)
    {
        if (position.Index is int index)
        {
            json.WriteNumberValue(index);
        }
        else
        {
            json.WriteStringValue(position.Name);
        }
    }

    private static void Value(Utf8JsonWriter json, Value value)
    {
        switch (value)
        {
            case Constant constant:
                json.WriteStringValue(constant.Text);
                break;
            case Template template:
                json.WriteStartArray();

                foreach (var piece in template.Pieces)
                {
                    json.WriteStringValue(piece);
                }

                json.WriteEndArray();
                break;
            default:
                json.WriteNullValue();
                break;
        }
    }

    /// <summary>A text field, left out when it has no value.</summary>
    private static void Optional(Utf8JsonWriter json, string name, string? text)
    {
        if (text is not null)
        {
            json.WriteString(name, text);
        }
    }

    /// <summary>A count, left out when it is 0.</summary>
    private static void Count(Utf8JsonWriter json, string name, int count)
    {
        if (count != 0)
        {
            json.WriteNumber(name, count);
        }
    }
}
```

```csharp path=readers/Protocol/Session.cs
// A reader's session with the analyzer: its hello, each read, and the shutdown (yak-graph spec PROTO-1 to
// PROTO-5).

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Yak.Readers.Protocol;

/// <summary>A reader of one language's files (yak-graph spec READ-1).</summary>
public interface IReader
{
    /// <summary>Its name, as the hand-off file's reader entry gives it.</summary>
    string Name { get; }

    /// <summary>Its version, as the hand-off file's reader entry gives it.</summary>
    string Version { get; }

    /// <summary>The extensions of the files it reads, each with its dot.</summary>
    IReadOnlyList<string> Extensions { get; }

    /// <summary>Reads the files given of the project at the root given, and sends their facts.</summary>
    /// <param name="root">The project's root, an absolute path.</param>
    /// <param name="files">The paths of the files to read, from the root, with <c>/</c> between folders.</param>
    /// <param name="messages">Where the facts go.</param>
    void Read(string root, IReadOnlyList<string> files, Messages messages);
}

/// <summary>Speaks the reader protocol with the analyzer on standard input and output.</summary>
public static class Session
{
    /// <summary>The protocol version this library speaks (yak-graph spec PROTO-3).</summary>
    public const int Protocol = 1;

    /// <summary>The version of the assembly a reader's type is in, as its project file sets it.</summary>
    public static string VersionOf(Type type)
    {
        ArgumentNullException.ThrowIfNull(type);

        return type.Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion ?? "0.0.0";
    }

    /// <summary>Runs a session on the process's standard input and output, and gives its exit code.</summary>
    public static int Run(IReader reader)
    {
        var encoding = new UTF8Encoding(false);
        using var input = new StreamReader(Console.OpenStandardInput(), encoding);
        using var output = new StreamWriter(Console.OpenStandardOutput(), encoding);

        return Run(reader, input, output, Console.Error);
    }

    /// <summary>
    /// Runs a session: answers the analyzer's <c>hello</c>, reads each project a <c>read</c> names, and ends on
    /// <c>shutdown</c> or when the input closes. A line that is not a message the protocol knows ends the
    /// session with a line on standard error and exit code 1.
    /// </summary>
    public static int Run(IReader reader, TextReader input, TextWriter output, TextWriter errors)
    {
        ArgumentNullException.ThrowIfNull(reader);
        ArgumentNullException.ThrowIfNull(input);
        ArgumentNullException.ThrowIfNull(errors);

        var messages = new Messages(output);

        while (input.ReadLine() is { } line)
        {
            if (line.Length == 0)
            {
                continue;
            }

            JsonObject message;

            try
            {
                message = JsonNode.Parse(line) as JsonObject ?? throw new JsonException("it is not an object");
            }
            catch (JsonException error)
            {
                errors.WriteLine($"a line from the analyzer is not a message: {error.Message}");

                return 1;
            }

            switch (Text(message, "type"))
            {
                case "hello":
                    messages.Hello(reader);
                    break;
                case "read":
                    Read(reader, message, messages, errors);
                    break;
                case "shutdown":
                    return 0;
                default:
                    errors.WriteLine($"a line from the analyzer is not a message the protocol knows: {line}");

                    return 1;
            }
        }

        return 0;
    }

    /// <summary>Answers one <c>read</c>: the project's facts and <c>done</c>, or <c>failed</c> with why.</summary>
    private static void Read(IReader reader, JsonObject message, Messages messages, TextWriter errors)
    {
        var root = Text(message, "root");
        var files = (message["files"] as JsonArray)?.Select(file => file?.GetValue<string>()).OfType<string>().ToList();

        if (root is null || files is null)
        {
            messages.Failed("the read request has no root or no files");

            return;
        }

        try
        {
            reader.Read(root, files, messages);
            messages.Done();
        }
#pragma warning disable CA1031 // Any failure to read a project is the project's, said in one line; the session goes on.
        catch (Exception error)
#pragma warning restore CA1031
        {
            errors.WriteLine(error.ToString());
            messages.Failed(FirstLine(error.Message));
        }
    }

    /// <summary>A message's text field, or nothing when it has none.</summary>
    private static string? Text(JsonObject message, string field) =>
        message[field] is JsonValue value && value.TryGetValue(out string? text) ? text : null;

    /// <summary>The first line of a text.</summary>
    private static string FirstLine(string text) => text.Split('\n')[0].TrimEnd('\r');
}
```

```xml path=readers/Sql/Sql.csproj
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>yak-reader-sql</AssemblyName>
    <RootNamespace>Yak.Readers.Sql</RootNamespace>
    <Version>0.1.0</Version>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../Protocol/Protocol.csproj" />
    <PackageReference Include="Microsoft.SqlServer.TransactSql.ScriptDom" />
    <InternalsVisibleTo Include="Yak.Readers.Tests" />
  </ItemGroup>
</Project>
```

```csharp path=readers/Sql/Program.cs
// The SQL reader's program: one session with the analyzer on standard input and output.

using Yak.Readers.Protocol;

namespace Yak.Readers.Sql;

/// <summary>Starts the SQL reader.</summary>
internal static class Program
{
    /// <summary>Runs one session, and exits with its code.</summary>
    private static int Main() => Session.Run(new SqlReader());
}
```

```csharp path=readers/Sql/SqlReader.cs
// The SQL reader: each schema object a script creates or alters, and what each object's body names
// (yak-graph spec SQL-1 to SQL-3).

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using Microsoft.SqlServer.TransactSql.ScriptDom;
using Yak.Readers.Protocol;

namespace Yak.Readers.Sql;

/// <summary>Reads T-SQL scripts with Microsoft's parser (yak-graph spec SQL-1).</summary>
internal sealed class SqlReader : IReader
{
    /// <summary>The schema SQL Server puts an object in when a script names none.</summary>
    internal const string DefaultSchema = "dbo";

    /// <inheritdoc />
    public string Name => "sql";

    /// <inheritdoc />
    public string Version { get; } = Session.VersionOf(typeof(SqlReader));

    /// <inheritdoc />
    public IReadOnlyList<string> Extensions { get; } = [".sql"];

    /// <inheritdoc />
    public void Read(string root, IReadOnlyList<string> files, Messages messages)
    {
        ArgumentNullException.ThrowIfNull(files);
        ArgumentNullException.ThrowIfNull(messages);

        var parsed = new List<(string Path, TSqlScript Script)>();

        foreach (var path in files)
        {
            if (Parse(root, path, messages) is { } script)
            {
                parsed.Add((path, script));
            }
        }

        // The objects every script declares, so that a use in one script resolves to an object another
        // declares, by the name it was declared with.
        var declared = new Dictionary<string, string>(StringComparer.Ordinal);
        var facts = parsed.Select(file => (file.Script, Facts: new FileFacts(file.Path))).ToList();

        foreach (var (script, file) in facts)
        {
            foreach (var statement in Statements(script))
            {
                if (Declared(statement) is { } declaration)
                {
                    file.Declarations.Add(declaration);
                    declared.TryAdd(Key(declaration.Namespace!, declaration.Name), FullName(declaration));
                }
            }
        }

        foreach (var (script, file) in facts)
        {
            foreach (var statement in Statements(script))
            {
                var within = Declared(statement) is { } declaration ? FullName(declaration) : null;

                var expressions = new Expressions();

                statement.Accept(expressions);
                statement.Accept(new Uses(within, declared, expressions.Names, file));
            }

            // In the order of the script's lines, whatever order the parser's tree holds them in.
            file.References.Sort((one, other) => one.Line.CompareTo(other.Line));
            file.Strings.Sort((one, other) => one.Line.CompareTo(other.Line));

            messages.File(file);
        }
    }

    /// <summary>A script's statements, batch by batch.</summary>
    private static IEnumerable<TSqlStatement> Statements(TSqlScript script) =>
        script.Batches.SelectMany(batch => batch.Statements);

    /// <summary>Parses one script, or says why it could not (yak-graph spec FACT-5).</summary>
    private static TSqlScript? Parse(string root, string path, Messages messages)
    {
        string text;

        try
        {
            text = File.ReadAllText(Path.Combine(root, path));
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException)
        {
            messages.Unparsed(path, error.Message);

            return null;
        }

        var parser = new TSql170Parser(initialQuotedIdentifiers: true);

        using var reader = new StringReader(text);

        var fragment = parser.Parse(reader, out var errors);

        if (errors.Count > 0)
        {
            var first = errors[0];

            messages.Unparsed(path, $"line {first.Line}: {first.Message}");

            return null;
        }

        return fragment as TSqlScript;
    }

    /// <summary>The schema object a statement creates or alters, if it creates or alters one (yak-graph spec SQL-2).</summary>
    private static Declaration? Declared(TSqlStatement statement) =>
        statement switch
        {
            ProcedureStatementBody procedure => Declaration(SymbolKind.Procedure, procedure.ProcedureReference?.Name),
            FunctionStatementBody function => Declaration(SymbolKind.Object, function.Name),
            ViewStatementBody view => Declaration(SymbolKind.Object, view.SchemaObjectName),
            CreateTableStatement table => Declaration(SymbolKind.Object, table.SchemaObjectName),
            AlterTableStatement table => Declaration(SymbolKind.Object, table.SchemaObjectName),
            CreateTypeStatement type => Declaration(SymbolKind.Object, type.Name),
            CreateSynonymStatement synonym => Declaration(SymbolKind.Object, synonym.Name),
            _ => null,
        };

    /// <summary>A schema object's declaration, in <c>dbo</c> when the script names no schema.</summary>
    private static Declaration? Declaration(SymbolKind kind, SchemaObjectName? name) =>
        name?.BaseIdentifier is { } simple
            ? new Declaration(kind, simple.Value, name.SchemaIdentifier?.Value ?? DefaultSchema, null, 0, simple.StartLine)
            : null;

    /// <summary>A schema object's full name: its schema, then its name.</summary>
    private static string FullName(Declaration declaration) => $"{declaration.Namespace}.{declaration.Name}";

    /// <summary>
    /// A schema object's name as SQL Server compares it by default: its schema and its name, without
    /// brackets and without regard to letter case.
    /// </summary>
    internal static string Key(string schema, string name) =>
        $"{schema.ToUpperInvariant()}.{name.ToUpperInvariant()}";
}

/// <summary>The uses in one statement: each object it names, and each procedure it runs by a name that is not constant.</summary>
/// <param name="within">The full name of the object the statement declares, or <c>null</c>.</param>
/// <param name="declared">Each object the project's scripts declare, by its key, with its full name.</param>
/// <param name="expressions">The names the statement gives its common table expressions, which are no schema objects.</param>
/// <param name="file">The file's facts, which the uses are added to.</param>
internal sealed class Uses(string? within, Dictionary<string, string> declared, HashSet<string> expressions, FileFacts file)
    : TSqlFragmentVisitor
{
    /// <summary>The tables a trigger's body reads its changed rows from, which are no schema objects.</summary>
    private static readonly HashSet<string> TriggerTables = new(StringComparer.OrdinalIgnoreCase) { "inserted", "deleted" };

    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string Name, int Line)> seen = [];

    /// <inheritdoc />
    public override void Visit(NamedTableReference node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var name = node.SchemaObject;
        var simple = name.BaseIdentifier.Value;
        var single = name.SchemaIdentifier is null && name.DatabaseIdentifier is null;

        if (simple.StartsWith('#') || (single && (expressions.Contains(simple) || TriggerTables.Contains(simple))))
        {
            return;
        }

        Use(name, node.StartLine);
    }

    /// <inheritdoc />
    public override void Visit(SchemaObjectFunctionTableReference node)
    {
        ArgumentNullException.ThrowIfNull(node);
        Use(node.SchemaObject, node.StartLine);
    }

    /// <inheritdoc />
    public override void Visit(FunctionCall node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // A function a script declares is always called with its schema; one called without is built in.
        if (node.CallTarget is MultiPartIdentifierCallTarget target)
        {
            var parts = target.MultiPartIdentifier.Identifiers.Select(identifier => identifier.Value).ToList();

            parts.Add(node.FunctionName.Value);
            Use(parts, node.StartLine);
        }
    }

    /// <inheritdoc />
    public override void Visit(ExecutableProcedureReference node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var called = node.ProcedureReference;

        if (called?.ProcedureReference?.Name is not { } name)
        {
            // A procedure run by a name held in a variable (yak-graph spec SQL-3).
            Run("EXEC", Value.Unknown, node.StartLine);

            return;
        }

        if (string.Equals(name.BaseIdentifier.Value, "sp_executesql", StringComparison.OrdinalIgnoreCase))
        {
            var statement = node.Parameters.FirstOrDefault()?.ParameterValue;

            Run("sp_executesql", statement is StringLiteral literal ? new Constant(literal.Value) : Value.Unknown, node.StartLine);

            return;
        }

        Use(name, node.StartLine);
    }

    /// <inheritdoc />
    public override void Visit(ExecutableStringList node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // `EXEC (...)`: a constant only when every part is written as text (yak-graph spec SQL-3).
        var value = node.Strings.All(part => part is StringLiteral)
            ? new Constant(string.Concat(node.Strings.Cast<StringLiteral>().Select(literal => literal.Value)))
            : Value.Unknown;

        Run("EXEC", value, node.StartLine);
    }

    /// <summary>A use of a schema object by its name.</summary>
    private void Use(SchemaObjectName name, int line) =>
        Use(name.Identifiers.Select(identifier => identifier.Value).ToList(), line);

    /// <summary>
    /// A use of a schema object by its parts as written, the last its name and the one before it its schema;
    /// a database or server before them is kept in the name, and the object matches by schema and name.
    /// </summary>
    private void Use(List<string> parts, int line)
    {
        var written = string.Join('.', parts);

        if (!seen.Add((written, line)))
        {
            return;
        }

        var schema = parts.Count > 1 ? parts[^2] : SqlReader.DefaultSchema;
        var full = declared.GetValueOrDefault(SqlReader.Key(schema, parts[^1]));

        file.References.Add(new Reference(within, new Target(written, full, [], 0), null, line));
    }

    /// <summary>A statement run as text: its value, as the argument of what runs it.</summary>
    private void Run(string runner, Value value, int line) =>
        file.Strings.Add(new StringUse(
            within,
            value,
            new ArgumentSite(new Argument(Target.Unresolved(runner, []), Position.At(0), null)),
            line));
}

/// <summary>The names a statement gives its common table expressions.</summary>
internal sealed class Expressions : TSqlFragmentVisitor
{
    /// <summary>The names, without regard to letter case.</summary>
    public HashSet<string> Names { get; } = new(StringComparer.OrdinalIgnoreCase);

    /// <inheritdoc />
    public override void Visit(CommonTableExpression node)
    {
        ArgumentNullException.ThrowIfNull(node);
        Names.Add(node.ExpressionName.Value);
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
dotnet test --solution readers/Readers.slnx
```

Expected: 6 tests pass, none fail: the two of `SessionTests` and the four of `SqlReaderTests`; the build has
no warning; `target/readers/bin/Sql/debug/yak-reader-sql.dll` exists.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
git add global.json readers
git commit -m "feat(graph): read SQL scripts with a reader program of their own"
```

Expected: both pass; the commit is made on `feat/yak-graph-readers`.

### Task 3: The C# reader

**Implements:** CS-1, CS-2, CS-3, CS-4, FACT-7, READ-1, READ-5, TEST-6

**Test:** `dotnet test --solution readers/Readers.slnx`

**Files:**
- Create: `readers/CSharp/CSharp.csproj`, `readers/CSharp/Program.cs`, `readers/CSharp/ProjectFiles.cs`,
  `readers/CSharp/CSharpReader.cs`, `readers/CSharp/FileReader.cs`, `readers/Tests/CSharpReaderTests.cs`
- Modify: `readers/Directory.Packages.props`, `readers/Readers.slnx`, `readers/Tests/Tests.csproj`

**Interfaces:**
- Consumes: task 2's `IReader`, `Messages`, `Session`, the fact records and the tests' `Project`.
- Produces: `Yak.Readers.CSharp.CSharpReader`, the program `yak-reader-csharp`.

- [ ] **Step 1: Write the failing tests**

```xml edit path=readers/Directory.Packages.props
<<<<<<< find
    <PackageVersion Include="Microsoft.SqlServer.TransactSql.ScriptDom" Version="[180.154.0]" />
=======
    <PackageVersion Include="Microsoft.CodeAnalysis.CSharp" Version="[5.12.0]" />
    <PackageVersion Include="Microsoft.SqlServer.TransactSql.ScriptDom" Version="[180.154.0]" />
>>>>>>> replace
```

```xml edit path=readers/Readers.slnx
<<<<<<< find
  <Project Path="Protocol/Protocol.csproj" />
=======
  <Project Path="CSharp/CSharp.csproj" />
  <Project Path="Protocol/Protocol.csproj" />
>>>>>>> replace
```

```xml edit path=readers/Tests/Tests.csproj
<<<<<<< find
    <ProjectReference Include="../Sql/Sql.csproj" />
=======
    <ProjectReference Include="../CSharp/CSharp.csproj" />
    <ProjectReference Include="../Sql/Sql.csproj" />
>>>>>>> replace
```

```csharp path=readers/Tests/CSharpReaderTests.cs
// The C# reader on made-up projects (yak-graph spec CS-1 to CS-4, FACT-1 to FACT-7, TEST-6).

using Xunit;
using Yak.Readers.CSharp;

namespace Yak.Readers.Tests;

/// <summary>What the C# reader reports of made-up projects.</summary>
public sealed class CSharpReaderTests
{
    /// <summary>A project file of a project that publishes no package, with nothing the reader does not follow.</summary>
    private const string Plain =
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <IsPackable>false</IsPackable>\n  </PropertyGroup>\n</Project>\n";

    // Types, nested types, members and a record's positional properties, with the string a constant and a property returning one are declared with (CS-1, FACT-1, FACT-2, FACT-4).
    [Fact]
    public void DeclaresTypesAndMembersAMethodsOverloadsOnceAndTheStringsTheyAreDeclaredWith()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Routes.cs", "namespace Shop;\n\npublic static class Routes\n{\n    public const string Items = \"api/items\";\n\n    public static string ById => Items + \"/{id}\";\n\n    public enum Kind { Plain, Special }\n\n    public static void Save(int id) { }\n\n    public static void Save(string name) { }\n}\n\npublic sealed record Order(int Id, string Note);\n\npublic interface IStore<T> { }\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Routes.cs","declarations":[{"kind":"type","name":"Routes","namespace":"Shop","line":3},{"kind":"member","name":"Items","within":"Shop.Routes","line":5},{"kind":"member","name":"ById","within":"Shop.Routes","line":7},{"kind":"type","name":"Kind","within":"Shop.Routes","line":9},{"kind":"member","name":"Plain","within":"Shop.Routes.Kind","line":9},{"kind":"member","name":"Special","within":"Shop.Routes.Kind","line":9},{"kind":"member","name":"Save","within":"Shop.Routes","line":11},{"kind":"type","name":"Order","namespace":"Shop","line":16},{"kind":"member","name":"Id","within":"Shop.Order","line":16},{"kind":"member","name":"Note","within":"Shop.Order","line":16},{"kind":"type","name":"IStore","namespace":"Shop","arity":1,"line":18}],"references":[{"within":"Shop.Routes.ById","to":{"name":"Items","full":"Shop.Routes.Items"},"line":7}],"strings":[{"within":"Shop.Routes.Items","value":"api/items","site":{"declared":"Items"},"line":5},{"within":"Shop.Routes.ById","value":"api/items/{id}","site":{"declared":"ById"},"line":7}]}""");
    }

    // A use given to a call, as `new GetItem(id)` passed to `Send`, with the call; a name not resolved, with the namespaces its file brings in (FACT-1, FACT-3, CS-3).
    [Fact]
    public void ReportsAUseGivenToACallWithTheCallAndTheNamespacesItsFileBringsIn()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Items.cs", "using MediatR;\n\nnamespace Shop;\n\npublic sealed record GetItem(int Id);\n\npublic sealed class Items(IMediator mediator)\n{\n    public object Get(int id) => mediator.Send(new GetItem(id));\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Items.cs","declarations":[{"kind":"type","name":"GetItem","namespace":"Shop","line":5},{"kind":"member","name":"Id","within":"Shop.GetItem","line":5},{"kind":"type","name":"Items","namespace":"Shop","line":7},{"kind":"member","name":"Get","within":"Shop.Items","line":9}],"references":[{"within":"Shop.Items","to":{"name":"IMediator","namespaces":["MediatR"]},"line":7},{"within":"Shop.Items.Get","to":{"name":"GetItem","full":"Shop.GetItem"},"call":{"call":{"name":"Send","namespaces":["MediatR"]},"position":0},"line":9}]}""");
    }

    // A string given to a call made on another call's result, directly or through a local assigned once (FACT-1).
    [Fact]
    public void FollowsAChainOfCallsAndALocalAssignedOnceToTheCallsAStringIsGivenTo()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Endpoints.cs", "namespace Shop;\n\npublic static class Endpoints\n{\n    public static void Map(WebApplication app)\n    {\n        var api = app.MapGroup(\"/api\");\n        api.MapGroup(\"/items\").MapGet(\"/{id}\", () => 1);\n    }\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Endpoints.cs","declarations":[{"kind":"type","name":"Endpoints","namespace":"Shop","line":3},{"kind":"member","name":"Map","within":"Shop.Endpoints","line":5}],"references":[{"within":"Shop.Endpoints.Map","to":{"name":"WebApplication"},"line":5}],"strings":[{"within":"Shop.Endpoints.Map","value":"/api","site":{"argument":{"call":{"name":"MapGroup"},"position":0}},"line":7},{"within":"Shop.Endpoints.Map","value":"/items","site":{"argument":{"call":{"name":"MapGroup"},"position":0,"receiver":{"call":{"name":"MapGroup"},"strings":[{"position":0,"value":"/api"}]}}},"line":8},{"within":"Shop.Endpoints.Map","value":"/{id}","site":{"argument":{"call":{"name":"MapGet"},"position":0,"receiver":{"call":{"name":"MapGroup"},"strings":[{"position":0,"value":"/items"}],"outer":{"call":{"name":"MapGroup"},"strings":[{"position":0,"value":"/api"}]}}}},"line":8}]}""");
    }

    // Interpolated and concatenated strings as templates, a variable as a value known only at run time, `nameof` as a constant (FACT-4).
    [Fact]
    public void ReportsAStringBuiltAtRunTimeAsATemplateOrWithNoValue()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Client.cs", "namespace Shop;\n\npublic sealed class Client(Http http)\n{\n    private const string Root = \"api\";\n\n    public void Call(int id, string path)\n    {\n        http.Get($\"{Root}/items/{id}\");\n        http.Get(Root + \"/orders/\" + id);\n        http.Get(path);\n        http.Get(nameof(Client));\n    }\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Client.cs","declarations":[{"kind":"type","name":"Client","namespace":"Shop","line":3},{"kind":"member","name":"Root","within":"Shop.Client","line":5},{"kind":"member","name":"Call","within":"Shop.Client","line":7}],"references":[{"within":"Shop.Client","to":{"name":"Http"},"line":3},{"within":"Shop.Client.Call","to":{"name":"Root","full":"Shop.Client.Root"},"line":9},{"within":"Shop.Client.Call","to":{"name":"Root","full":"Shop.Client.Root"},"line":10},{"within":"Shop.Client.Call","to":{"name":"Client","full":"Shop.Client"},"line":12}],"strings":[{"within":"Shop.Client.Root","value":"api","site":{"declared":"Root"},"line":5},{"within":"Shop.Client.Call","value":["api/items/",null],"site":{"argument":{"call":{"name":"Get"},"position":0}},"line":9},{"within":"Shop.Client.Call","value":["api/orders/",null],"site":{"argument":{"call":{"name":"Get"},"position":0}},"line":10},{"within":"Shop.Client.Call","value":null,"site":{"argument":{"call":{"name":"Get"},"position":0}},"line":11},{"within":"Shop.Client.Call","value":"Client","site":{"argument":{"call":{"name":"Get"},"position":0}},"line":12}]}""");
    }

    // An attribute's strings by position and by name, and the empty template for one given no positional argument (FACT-1, FACT-7).
    [Fact]
    public void ReportsAnAttributesStringsAndTheEmptyTemplateForOneGivenNoPositionalArgument()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("ItemsController.cs", "using Microsoft.AspNetCore.Mvc;\n\nnamespace Shop;\n\n[Route(\"api/items\")]\npublic sealed class ItemsController\n{\n    [HttpGet]\n    public int List() => 0;\n\n    [HttpGet(\"{id}\", Name = \"ById\")]\n    public int Get(int id) => id;\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"ItemsController.cs","declarations":[{"kind":"type","name":"ItemsController","namespace":"Shop","line":6},{"kind":"member","name":"List","within":"Shop.ItemsController","line":9},{"kind":"member","name":"Get","within":"Shop.ItemsController","line":12}],"references":[{"within":"Shop.ItemsController","to":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":5},{"within":"Shop.ItemsController.List","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":8},{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":11}],"strings":[{"within":"Shop.ItemsController","value":"api/items","site":{"attribute":{"name":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0}},"line":5},{"within":"Shop.ItemsController.List","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0}},"line":8},{"within":"Shop.ItemsController.Get","value":"{id}","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0}},"line":11},{"within":"Shop.ItemsController.Get","value":"ById","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":"Name"}},"line":11}]}""");
    }

    // A type's relations with their type arguments, resolved or not, and a member's to the interface or base member it implements or overrides (FACT-1, CS-4).
    [Fact]
    public void RelatesATypeToWhatItImplementsWithItsTypeArgumentsAndAMemberToWhatItImplements()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Handlers.cs", "using MediatR;\n\nnamespace Shop;\n\npublic interface IHandler<TRequest, TResult>\n{\n    TResult Handle(TRequest request);\n}\n\npublic sealed record GetItem(int Id);\n\npublic sealed record Item(int Id);\n\npublic sealed class GetItemHandler : IHandler<GetItem, Item>, IRequestHandler<GetItem, Item>\n{\n    public Item Handle(GetItem request) => new(request.Id);\n\n    public override string ToString() => \"handler\";\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Handlers.cs","declarations":[{"kind":"type","name":"IHandler","namespace":"Shop","arity":2,"line":5},{"kind":"member","name":"Handle","within":"Shop.IHandler","line":7},{"kind":"type","name":"GetItem","namespace":"Shop","line":10},{"kind":"member","name":"Id","within":"Shop.GetItem","line":10},{"kind":"type","name":"Item","namespace":"Shop","line":12},{"kind":"member","name":"Id","within":"Shop.Item","line":12},{"kind":"type","name":"GetItemHandler","namespace":"Shop","line":14},{"kind":"member","name":"Handle","within":"Shop.GetItemHandler","line":16},{"kind":"member","name":"ToString","within":"Shop.GetItemHandler","line":18}],"references":[{"within":"Shop.GetItemHandler","to":{"name":"IHandler","full":"Shop.IHandler","arity":2},"line":14},{"within":"Shop.GetItemHandler","to":{"name":"GetItem","full":"Shop.GetItem"},"line":14},{"within":"Shop.GetItemHandler","to":{"name":"Item","full":"Shop.Item"},"line":14},{"within":"Shop.GetItemHandler","to":{"name":"IRequestHandler","namespaces":["MediatR"],"arity":2},"line":14},{"within":"Shop.GetItemHandler.Handle","to":{"name":"Item","full":"Shop.Item"},"line":16},{"within":"Shop.GetItemHandler.Handle","to":{"name":"GetItem","full":"Shop.GetItem"},"line":16},{"within":"Shop.GetItemHandler.Handle","to":{"name":"Id","full":"Shop.GetItem.Id"},"line":16}],"relations":[{"from":"Shop.GetItemHandler","to":{"name":"IHandler","full":"Shop.IHandler","arity":2},"arguments":[{"name":"GetItem","full":"Shop.GetItem"},{"name":"Item","full":"Shop.Item"}]},{"from":"Shop.GetItemHandler","to":{"name":"IRequestHandler","namespaces":["MediatR"],"arity":2},"arguments":[{"name":"GetItem","full":"Shop.GetItem"},{"name":"Item","full":"Shop.Item"}]},{"from":"Shop.GetItemHandler.Handle","to":{"name":"IHandler.Handle","full":"Shop.IHandler.Handle"}},{"from":"Shop.GetItemHandler.ToString","to":{"name":"Object.ToString","full":"System.Object.ToString"}}]}""");
    }

    // The SDK's implicit usings, `Using` items, a project reference, central package versions, the package published, the build output left out, and a note for a condition (CS-2, FACT-6).
    [Fact]
    public void ReadsProjectFilesForGlobalUsingsReferencesAndPackagesAndNotesWhatItDoesNotFollow()
    {
        using var project = new Project(
            ("Directory.Build.props", "<Project>\n  <PropertyGroup>\n    <ImplicitUsings>enable</ImplicitUsings>\n  </PropertyGroup>\n  <ItemGroup>\n    <Using Include=\"Shop.Shared\" />\n  </ItemGroup>\n</Project>\n"),
            ("Directory.Packages.props", "<Project>\n  <ItemGroup>\n    <PackageVersion Include=\"MediatR\" Version=\"12.4.1\" />\n  </ItemGroup>\n</Project>\n"),
            ("src/Api/Api.csproj", "<Project Sdk=\"Microsoft.NET.Sdk.Web\">\n  <PropertyGroup>\n    <PackageId>Shop.Api</PackageId>\n    <Version>2.1.0</Version>\n  </PropertyGroup>\n  <ItemGroup>\n    <ProjectReference Include=\"..\\Shared\\Shared.csproj\" />\n    <PackageReference Include=\"MediatR\" />\n  </ItemGroup>\n  <ItemGroup Condition=\"'$(Configuration)' == 'Debug'\">\n    <PackageReference Include=\"Dapper\" Version=\"2.1.35\" />\n  </ItemGroup>\n</Project>\n"),
            ("src/Api/Program.cs", "var app = WebApplication.CreateBuilder(args).Build();\napp.MapGet(\"/items\", () => Catalog.Name);\nawait Task.CompletedTask;\n"),
            ("src/Api/obj/Generated.cs", "class Generated {\n"),
            ("src/Shared/Shared.csproj", Plain),
            ("src/Shared/Catalog.cs", "namespace Shop.Shared;\n\npublic static class Catalog\n{\n    public const string Name = \"catalog\";\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"src/Api/Program.cs","references":[{"to":{"name":"WebApplication","namespaces":["System","System.Collections.Generic","System.IO","System.Linq","System.Net.Http","System.Threading","System.Threading.Tasks","System.Net.Http.Json","Microsoft.AspNetCore.Builder","Microsoft.AspNetCore.Hosting","Microsoft.AspNetCore.Http","Microsoft.AspNetCore.Routing","Microsoft.Extensions.Configuration","Microsoft.Extensions.DependencyInjection","Microsoft.Extensions.Hosting","Microsoft.Extensions.Logging","Shop.Shared"]},"line":1},{"to":{"name":"WebApplication.CreateBuilder","namespaces":["System","System.Collections.Generic","System.IO","System.Linq","System.Net.Http","System.Threading","System.Threading.Tasks","System.Net.Http.Json","Microsoft.AspNetCore.Builder","Microsoft.AspNetCore.Hosting","Microsoft.AspNetCore.Http","Microsoft.AspNetCore.Routing","Microsoft.Extensions.Configuration","Microsoft.Extensions.DependencyInjection","Microsoft.Extensions.Hosting","Microsoft.Extensions.Logging","Shop.Shared"]},"line":1},{"to":{"name":"Catalog","full":"Shop.Shared.Catalog"},"line":2},{"to":{"name":"Catalog.Name","full":"Shop.Shared.Catalog.Name"},"line":2},{"to":{"name":"Task","full":"System.Threading.Tasks.Task"},"line":3},{"to":{"name":"Task.CompletedTask","full":"System.Threading.Tasks.Task.CompletedTask"},"line":3}],"strings":[{"value":"/items","site":{"argument":{"call":{"name":"MapGet","namespaces":["System","System.Collections.Generic","System.IO","System.Linq","System.Net.Http","System.Threading","System.Threading.Tasks","System.Net.Http.Json","Microsoft.AspNetCore.Builder","Microsoft.AspNetCore.Hosting","Microsoft.AspNetCore.Http","Microsoft.AspNetCore.Routing","Microsoft.Extensions.Configuration","Microsoft.Extensions.DependencyInjection","Microsoft.Extensions.Hosting","Microsoft.Extensions.Logging","Shop.Shared"]},"position":0,"receiver":{"call":{"name":"Build","namespaces":["System","System.Collections.Generic","System.IO","System.Linq","System.Net.Http","System.Threading","System.Threading.Tasks","System.Net.Http.Json","Microsoft.AspNetCore.Builder","Microsoft.AspNetCore.Hosting","Microsoft.AspNetCore.Http","Microsoft.AspNetCore.Routing","Microsoft.Extensions.Configuration","Microsoft.Extensions.DependencyInjection","Microsoft.Extensions.Hosting","Microsoft.Extensions.Logging","Shop.Shared"]},"outer":{"call":{"name":"WebApplication.CreateBuilder","namespaces":["System","System.Collections.Generic","System.IO","System.Linq","System.Net.Http","System.Threading","System.Threading.Tasks","System.Net.Http.Json","Microsoft.AspNetCore.Builder","Microsoft.AspNetCore.Hosting","Microsoft.AspNetCore.Http","Microsoft.AspNetCore.Routing","Microsoft.Extensions.Configuration","Microsoft.Extensions.DependencyInjection","Microsoft.Extensions.Hosting","Microsoft.Extensions.Logging","Shop.Shared"]}}}}},"line":2}]}""",
            """{"type":"file","path":"src/Shared/Catalog.cs","declarations":[{"kind":"type","name":"Catalog","namespace":"Shop.Shared","line":3},{"kind":"member","name":"Name","within":"Shop.Shared.Catalog","line":5}],"strings":[{"within":"Shop.Shared.Catalog.Name","value":"catalog","site":{"declared":"Name"},"line":5}]}""",
            """{"type":"note","path":"src/Api/Api.csproj","text":"not followed, as the reader reads project files as text: a condition"}""",
            """{"type":"published","ecosystem":"nuget","name":"Shop.Api","version":"2.1.0","file":"src/Api/Api.csproj","line":3}""",
            """{"type":"dependency","ecosystem":"nuget","name":"MediatR","range":"12.4.1","file":"src/Api/Api.csproj","line":8}""",
            """{"type":"dependency","ecosystem":"nuget","name":"Dapper","range":"2.1.35","file":"src/Api/Api.csproj","line":11}""");
    }

    // A file that does not parse, named with the reason, and the rest read (FACT-5).
    [Fact]
    public void NamesAFileThatDoesNotParseAndReadsTheRest()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Broken.cs", "namespace Shop;\n\npublic class Broken\n{\n    void M( {\n}\n"),
            ("Fine.cs", "namespace Shop;\n\npublic class Fine;\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"unparsed","path":"Broken.cs","reason":"line 5: ) expected"}""",
            """{"type":"file","path":"Fine.cs","declarations":[{"kind":"type","name":"Fine","namespace":"Shop","line":3}]}""");
    }

    [Fact]
    public void ChangesNoFileOfTheProjectItReads()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Items.cs", "namespace Shop;\n\npublic sealed class Items\n{\n    public const string Root = \"api/items\";\n}\n"));
        var before = project.Snapshot();

        project.Read(new CSharpReader());

        Assert.Equal(before, project.Snapshot());
    }
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
dotnet test --solution readers/Readers.slnx
```

Expected: the build fails: the solution's `CSharp` project does not exist.

- [ ] **Step 3: Write the code**

```xml path=readers/CSharp/CSharp.csproj
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>yak-reader-csharp</AssemblyName>
    <RootNamespace>Yak.Readers.CSharp</RootNamespace>
    <Version>0.1.0</Version>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../Protocol/Protocol.csproj" />
    <PackageReference Include="Microsoft.CodeAnalysis.CSharp" />
    <InternalsVisibleTo Include="Yak.Readers.Tests" />
  </ItemGroup>
</Project>
```

```csharp path=readers/CSharp/Program.cs
// The C# reader's program: one session with the analyzer on standard input and output.

using Yak.Readers.Protocol;

namespace Yak.Readers.CSharp;

/// <summary>Starts the C# reader.</summary>
internal static class Program
{
    /// <summary>Runs one session, and exits with its code.</summary>
    private static int Main() => Session.Run(new CSharpReader());
}
```

```csharp path=readers/CSharp/ProjectFiles.cs
// A C# project's files read as XML text, never evaluated: its properties, global usings, project and package
// references, and what it does that the reader does not follow (yak-graph spec CS-1, CS-2, FACT-6).

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Xml;
using System.Xml.Linq;
using Yak.Readers.Protocol;

namespace Yak.Readers.CSharp;

/// <summary>An MSBuild file read as text: a <c>.csproj</c> or a <c>.props</c>.</summary>
/// <param name="Path">Its path from the project's root, with <c>/</c> between folders.</param>
/// <param name="Root">Its root element.</param>
internal sealed record MsBuildFile(string Path, XElement Root)
{
    /// <summary>Reads a file, or says why it could not (yak-graph spec FACT-5).</summary>
    public static MsBuildFile? Load(string root, string path, Messages messages)
    {
        try
        {
            using var stream = File.OpenRead(System.IO.Path.Combine(root, path));
            var document = XDocument.Load(stream, LoadOptions.SetLineInfo);

            return document.Root is { } element ? new MsBuildFile(path, element) : null;
        }
        catch (Exception error) when (error is XmlException or IOException or UnauthorizedAccessException)
        {
            messages.Unparsed(path, error.Message);

            return null;
        }
    }

    /// <summary>The folder it is in, from the project's root: empty for the root itself.</summary>
    public string Folder => Folders.Of(Path);

    /// <summary>The values a property is set to, in the order the file sets them.</summary>
    public IEnumerable<XElement> Properties(string name) =>
        Root.Elements().Where(group => group.Name.LocalName == "PropertyGroup")
            .Elements().Where(property => property.Name.LocalName == name);

    /// <summary>The items of a kind, in the order the file gives them.</summary>
    public IEnumerable<XElement> Items(string kind) =>
        Root.Elements().Where(group => group.Name.LocalName == "ItemGroup")
            .Elements().Where(item => item.Name.LocalName == kind);

    /// <summary>What the file does that the reader does not follow, each said once (yak-graph spec CS-2).</summary>
    public IEnumerable<string> Unfollowed()
    {
        if (Root.DescendantsAndSelf().Any(element => element.Attribute("Condition") is not null))
        {
            yield return "a condition";
        }

        if (Root.Descendants().Any(element => element.Name.LocalName is "Import" or "ImportGroup"))
        {
            yield return "an import";
        }

        if (Items("Compile").Any())
        {
            yield return "a Compile item";
        }
    }

    /// <summary>An element's line, from 1.</summary>
    public static int Line(XElement element) => element is IXmlLineInfo info && info.HasLineInfo() ? info.LineNumber : 1;
}

/// <summary>Folders and paths from a project's root, with <c>/</c> between folders.</summary>
internal static class Folders
{
    /// <summary>The folder a path is in: empty for a file at the root.</summary>
    public static string Of(string path)
    {
        var slash = path.LastIndexOf('/');

        return slash < 0 ? string.Empty : path[..slash];
    }

    /// <summary>A folder, then each folder above it, the root last.</summary>
    public static IEnumerable<string> Upward(string folder)
    {
        for (var current = folder; ; current = Of(current))
        {
            yield return current;

            if (current.Length == 0)
            {
                yield break;
            }
        }
    }

    /// <summary>Whether a path below a project's folder is in its build output, <c>bin</c> or <c>obj</c>, which the SDK leaves out.</summary>
    public static bool Built(string below) =>
        below.Split('/')[0].ToUpperInvariant() is "BIN" or "OBJ";

    /// <summary>A path's file name.</summary>
    public static string Name(string path) => path[(path.LastIndexOf('/') + 1)..];

    /// <summary>Whether a path is in a folder or below it; every path is in the root's.</summary>
    public static bool Holds(string folder, string path) =>
        folder.Length == 0 || path.StartsWith(folder + "/", StringComparison.Ordinal);

    /// <summary>A path's part after a folder that holds it.</summary>
    public static string Below(string folder, string path) => folder.Length == 0 ? path : path[(folder.Length + 1)..];

    /// <summary>
    /// The path a project file's reference leads to, from the root, with <c>..</c> and <c>.</c> worked out
    /// and <c>\</c> read as <c>/</c>; or nothing when it leads out of the root.
    /// </summary>
    public static string? Join(string folder, string relative)
    {
        var parts = folder.Length == 0 ? new List<string>() : [.. folder.Split('/')];

        foreach (var part in relative.Replace('\\', '/').Split('/'))
        {
            if (part is "" or ".")
            {
                continue;
            }

            if (part == "..")
            {
                if (parts.Count == 0)
                {
                    return null;
                }

                parts.RemoveAt(parts.Count - 1);
            }
            else
            {
                parts.Add(part);
            }
        }

        return string.Join('/', parts);
    }
}

/// <summary>
/// One C# project, from its <c>.csproj</c> and the <c>Directory.Build.props</c> and
/// <c>Directory.Packages.props</c> files above it, as an SDK-style project builds it by default.
/// </summary>
internal sealed class CSharpProject
{
    /// <summary>The global usings the plain SDK adds when implicit usings are on.</summary>
    private static readonly string[] PlainUsings =
    [
        "System", "System.Collections.Generic", "System.IO", "System.Linq", "System.Net.Http", "System.Threading",
        "System.Threading.Tasks",
    ];

    /// <summary>The global usings the web SDK adds besides the plain SDK's.</summary>
    private static readonly string[] WebUsings =
    [
        "System.Net.Http.Json", "Microsoft.AspNetCore.Builder", "Microsoft.AspNetCore.Hosting", "Microsoft.AspNetCore.Http",
        "Microsoft.AspNetCore.Routing", "Microsoft.Extensions.Configuration", "Microsoft.Extensions.DependencyInjection",
        "Microsoft.Extensions.Hosting", "Microsoft.Extensions.Logging",
    ];

    /// <summary>A project with no project file: the C# files under no <c>.csproj</c>.</summary>
    public CSharpProject()
    {
        Name = "loose";
    }

    /// <summary>A project from its project file and the files above it that it takes settings from.</summary>
    /// <param name="file">The <c>.csproj</c>.</param>
    /// <param name="above">The <c>Directory.Build.props</c> files in its folder and above it, the root's first.</param>
    /// <param name="packages">The <c>Directory.Packages.props</c> nearest above it, if there is one.</param>
    public CSharpProject(MsBuildFile file, IReadOnlyList<MsBuildFile> above, MsBuildFile? packages)
    {
        ArgumentNullException.ThrowIfNull(file);
        ArgumentNullException.ThrowIfNull(above);

        File = file;
        Name = System.IO.Path.GetFileNameWithoutExtension(Folders.Name(file.Path));

        // Each file's settings in the order MSBuild takes them: the props above, then the project file.
        MsBuildFile[] settings = [.. above, file];
        var versions = (packages?.Items("PackageVersion") ?? [])
            .Where(item => item.Attribute("Include") is not null)
            .GroupBy(item => item.Attribute("Include")!.Value, StringComparer.OrdinalIgnoreCase)
            .ToDictionary(group => group.Key, group => group.Last().Attribute("Version")?.Value, StringComparer.OrdinalIgnoreCase);
        var implicitUsings = false;
        string? packageId = null;
        var packageLine = 1;

        foreach (var settingsFile in settings)
        {
            implicitUsings = Last(settingsFile, "ImplicitUsings") is { } value
                ? value.Equals("enable", StringComparison.OrdinalIgnoreCase) || value.Equals("true", StringComparison.OrdinalIgnoreCase)
                : implicitUsings;
            Version = Last(settingsFile, "Version") ?? Version;
            Packable = Last(settingsFile, "IsPackable") is { } packable
                ? !packable.Equals("false", StringComparison.OrdinalIgnoreCase)
                : Packable;

            if (settingsFile.Properties("PackageId").LastOrDefault() is { } id)
            {
                packageId = id.Value.Trim();
                packageLine = ReferenceEquals(settingsFile, file) ? MsBuildFile.Line(id) : 1;
            }

            foreach (var item in settingsFile.Items("Using"))
            {
                if (item.Attribute("Include")?.Value is { } include)
                {
                    Usings.Add(Using(include, item));
                }
                else if (item.Attribute("Remove")?.Value is { } remove)
                {
                    Usings.RemoveAll(written => written.Name == remove.Trim());
                }
            }

            foreach (var item in settingsFile.Items("PackageReference"))
            {
                if (item.Attribute("Include")?.Value is { } include)
                {
                    var range = item.Attribute("Version")?.Value
                        ?? item.Elements().FirstOrDefault(child => child.Name.LocalName == "Version")?.Value
                        ?? item.Attribute("VersionOverride")?.Value
                        ?? versions.GetValueOrDefault(include.Trim());

                    Dependencies.Add(new Package("nuget", include.Trim(), range?.Trim(), settingsFile.Path, MsBuildFile.Line(item)));
                }
            }

            Unfollowed.UnionWith(settingsFile.Unfollowed());
        }

        if (implicitUsings)
        {
            var sdk = file.Root.Attribute("Sdk")?.Value ?? string.Empty;
            var defaults = sdk.StartsWith("Microsoft.NET.Sdk.Web", StringComparison.OrdinalIgnoreCase)
                ? PlainUsings.Concat(WebUsings)
                : PlainUsings;

            Usings.InsertRange(0, defaults.Select(name => new GlobalUsing(name, null, false)));
        }

        foreach (var item in file.Items("ProjectReference"))
        {
            if (item.Attribute("Include")?.Value is { } include)
            {
                References.Add((include.Trim(), Folders.Join(file.Folder, include.Trim())));
            }
        }

        if (Packable)
        {
            Published = new Package("nuget", packageId ?? Name, Version?.Trim(), file.Path, packageLine);
        }
    }

    /// <summary>The project file, or nothing for the C# files under no project file.</summary>
    public MsBuildFile? File { get; }

    /// <summary>The project's name: its project file's name without the extension.</summary>
    public string Name { get; }

    /// <summary>The folder its C# files are under: its project file's, or the root's.</summary>
    public string Folder => File?.Folder ?? string.Empty;

    /// <summary>The paths of its C# files, from the root.</summary>
    public List<string> Sources { get; } = [];

    /// <summary>Its global usings, as the SDK and its <c>Using</c> items add them.</summary>
    public List<GlobalUsing> Usings { get; } = [];

    /// <summary>Its project references, each as written and as the path it leads to from the root, if it stays in the root.</summary>
    public List<(string Written, string? Path)> References { get; } = [];

    /// <summary>The packages it references (yak-graph spec FACT-6).</summary>
    public List<Package> Dependencies { get; } = [];

    /// <summary>The package it publishes, unless it is not packable (yak-graph spec FACT-6).</summary>
    public Package? Published { get; }

    /// <summary>Its <c>Version</c> property, where its files set one.</summary>
    public string? Version { get; private set; }

    /// <summary>Whether it is packable, as its <c>IsPackable</c> property says.</summary>
    public bool Packable { get; private set; } = true;

    /// <summary>What its files do that the reader does not follow (yak-graph spec CS-2).</summary>
    public SortedSet<string> Unfollowed { get; } = new(StringComparer.Ordinal);

    /// <summary>The last value a file gives a property, if it gives one.</summary>
    private static string? Last(MsBuildFile file, string name) => file.Properties(name).LastOrDefault()?.Value.Trim();

    /// <summary>A <c>Using</c> item as a global using.</summary>
    private static GlobalUsing Using(string include, XElement item) =>
        new(
            include.Trim(),
            item.Attribute("Alias")?.Value.Trim(),
            string.Equals(item.Attribute("Static")?.Value.Trim(), "true", StringComparison.OrdinalIgnoreCase));
}

/// <summary>A global using a project's files or its SDK add.</summary>
/// <param name="Name">The namespace or type it brings in.</param>
/// <param name="Alias">The alias it gives it, if any.</param>
/// <param name="Static">Whether it brings in a type's static members.</param>
internal sealed record GlobalUsing(string Name, string? Alias, bool Static)
{
    /// <summary>It as a line of C#.</summary>
    public string Code =>
        Alias is not null ? $"global using {Alias} = global::{Name};"
        : Static ? $"global using static global::{Name};"
        : $"global using global::{Name};";
}
```

```csharp path=readers/CSharp/CSharpReader.cs
// The C# reader: one compilation per C# project, built from its source files alone, and each file's facts
// (yak-graph spec CS-1 to CS-4).

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Yak.Readers.Protocol;

namespace Yak.Readers.CSharp;

/// <summary>Reads C# projects with Roslyn, source-only (yak-graph spec CS-1).</summary>
internal sealed class CSharpReader : IReader
{
    /// <summary>
    /// The assemblies of the .NET runtime the reader runs on, its trusted platform assemblies: the only
    /// references a compilation has besides the project's own (yak-graph spec CS-1).
    /// </summary>
    private static readonly Lazy<IReadOnlyList<MetadataReference>> Runtime = new(() =>
        [.. ((AppContext.GetData("TRUSTED_PLATFORM_ASSEMBLIES") as string) ?? string.Empty)
            .Split(Path.PathSeparator, StringSplitOptions.RemoveEmptyEntries)
            .Order(StringComparer.Ordinal)
            .Select(path => MetadataReference.CreateFromFile(path))]);

    /// <summary>How each C# file is parsed: the latest language version, as a project of today's SDK builds it.</summary>
    private static readonly CSharpParseOptions Parsing = new(LanguageVersion.Latest, DocumentationMode.None);

    /// <inheritdoc />
    public string Name => "csharp";

    /// <inheritdoc />
    public string Version { get; } = Session.VersionOf(typeof(CSharpReader));

    /// <inheritdoc />
    public IReadOnlyList<string> Extensions { get; } = [".cs", ".csproj", ".props"];

    /// <inheritdoc />
    public void Read(string root, IReadOnlyList<string> files, Messages messages)
    {
        ArgumentNullException.ThrowIfNull(files);
        ArgumentNullException.ThrowIfNull(messages);

        var projects = Projects(root, files, messages);
        var trees = new Dictionary<string, SyntaxTree>(StringComparer.Ordinal);

        foreach (var path in projects.SelectMany(project => project.Sources))
        {
            if (Parse(root, path, messages) is { } tree)
            {
                trees[path] = tree;
            }
        }

        var compilations = new Compilations(projects, trees);
        var read = new Dictionary<string, FileFacts>(StringComparer.Ordinal);

        foreach (var project in projects)
        {
            var compilation = compilations.Of(project);
            var globals = Globals(project, compilation);

            foreach (var path in project.Sources.Where(trees.ContainsKey))
            {
                var tree = trees[path];
                var facts = new FileFacts(path);

                new FileReader(compilation, compilation.GetSemanticModel(tree), Brought(tree, globals), facts).Visit(tree.GetRoot());
                read[path] = facts;
            }
        }

        foreach (var path in files.Where(read.ContainsKey))
        {
            messages.File(read[path]);
        }

        foreach (var project in projects.Where(project => project.File is not null))
        {
            var unfollowed = project.Unfollowed
                .Concat(project.References.Where(reference => reference.Path is null || !projects.Any(other => other.File?.Path == reference.Path))
                    .Select(reference => $"the project reference `{reference.Written}`, which is not among the project's files"))
                .ToList();

            if (unfollowed.Count > 0)
            {
                messages.Note(project.File!.Path, $"not followed, as the reader reads project files as text: {string.Join("; ", unfollowed)}");
            }

            if (project.Published is { } published)
            {
                messages.Published(published);
            }

            foreach (var dependency in project.Dependencies)
            {
                messages.Dependency(dependency);
            }
        }
    }

    /// <summary>
    /// The C# projects among the files: one for each <c>.csproj</c>, its C# files those under its folder and
    /// not under a deeper project's, leaving out <c>bin</c> and <c>obj</c>; and one for the C# files under no
    /// project file, when there are any (yak-graph spec CS-2).
    /// </summary>
    private static List<CSharpProject> Projects(string root, IReadOnlyList<string> files, Messages messages)
    {
        var props = new Dictionary<string, MsBuildFile>(StringComparer.Ordinal);

        foreach (var path in files.Where(path => Folders.Name(path) is "Directory.Build.props" or "Directory.Packages.props"))
        {
            if (MsBuildFile.Load(root, path, messages) is { } file)
            {
                props[path] = file;
            }
        }

        var projects = new List<CSharpProject>();

        foreach (var path in files.Where(path => path.EndsWith(".csproj", StringComparison.OrdinalIgnoreCase)))
        {
            if (MsBuildFile.Load(root, path, messages) is { } file)
            {
                projects.Add(new CSharpProject(file, Above(file.Folder, "Directory.Build.props", props), Nearest(file.Folder, props)));
            }
        }

        var loose = new CSharpProject();

        foreach (var path in files.Where(path => path.EndsWith(".cs", StringComparison.OrdinalIgnoreCase)))
        {
            var owner = projects.Where(project => Folders.Holds(project.Folder, path)).MaxBy(project => project.Folder.Length);

            if (owner is null)
            {
                loose.Sources.Add(path);
            }
            else if (!Folders.Built(Folders.Below(owner.Folder, path)))
            {
                owner.Sources.Add(path);
            }
        }

        if (loose.Sources.Count > 0)
        {
            projects.Add(loose);
        }

        return projects;
    }

    /// <summary>The files of a name in a folder and in each folder above it, the root's first.</summary>
    private static List<MsBuildFile> Above(string folder, string name, Dictionary<string, MsBuildFile> props) =>
        [.. Folders.Upward(folder).Reverse()
            .Select(above => props.GetValueOrDefault(above.Length == 0 ? name : $"{above}/{name}"))
            .OfType<MsBuildFile>()];

    /// <summary>The <c>Directory.Packages.props</c> nearest above a folder, if there is one.</summary>
    private static MsBuildFile? Nearest(string folder, Dictionary<string, MsBuildFile> props) =>
        Folders.Upward(folder)
            .Select(above => props.GetValueOrDefault(above.Length == 0 ? "Directory.Packages.props" : $"{above}/Directory.Packages.props"))
            .FirstOrDefault(file => file is not null);

    /// <summary>Parses one C# file, or says why it could not (yak-graph spec FACT-5).</summary>
    private static SyntaxTree? Parse(string root, string path, Messages messages)
    {
        string text;

        try
        {
            text = File.ReadAllText(Path.Combine(root, path));
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException)
        {
            messages.Unparsed(path, error.Message);

            return null;
        }

        var tree = CSharpSyntaxTree.ParseText(text, Parsing, path);

        if (tree.GetDiagnostics().FirstOrDefault(diagnostic => diagnostic.Severity == DiagnosticSeverity.Error) is { } fault)
        {
            var line = fault.Location.GetLineSpan().StartLinePosition.Line + 1;

            messages.Unparsed(path, $"line {line}: {fault.GetMessage(System.Globalization.CultureInfo.InvariantCulture)}");

            return null;
        }

        return tree;
    }

    /// <summary>The namespaces every file of a project brings in: its global usings, from the SDK, its items and its files.</summary>
    private static List<string> Globals(CSharpProject project, CSharpCompilation compilation) =>
        [.. project.Usings.Where(written => written.Alias is null && !written.Static).Select(written => written.Name)
            .Concat(compilation.SyntaxTrees
                .SelectMany(tree => tree.GetCompilationUnitRoot().Usings)
                .Where(directive => directive.GlobalKeyword.IsKind(SyntaxKind.GlobalKeyword) && directive.Alias is null
                    && directive.StaticKeyword.IsKind(SyntaxKind.None) && directive.Name is not null)
                .Select(directive => Unqualified(directive.Name!.ToString())))
            .Distinct(StringComparer.Ordinal)];

    /// <summary>The namespaces a file brings in: its own using directives, then the project's global ones (yak-graph spec CS-3).</summary>
    private static List<string> Brought(SyntaxTree tree, List<string> globals) =>
        [.. tree.GetCompilationUnitRoot()
            .DescendantNodes(node => node is Microsoft.CodeAnalysis.CSharp.Syntax.CompilationUnitSyntax
                or Microsoft.CodeAnalysis.CSharp.Syntax.BaseNamespaceDeclarationSyntax)
            .OfType<Microsoft.CodeAnalysis.CSharp.Syntax.UsingDirectiveSyntax>()
            .Where(directive => directive.Alias is null && directive.StaticKeyword.IsKind(SyntaxKind.None) && directive.Name is not null)
            .Select(directive => Unqualified(directive.Name!.ToString()))
            .Concat(globals)
            .Distinct(StringComparer.Ordinal)];

    /// <summary>A namespace's name without <c>global::</c>.</summary>
    private static string Unqualified(string name) => name.StartsWith("global::", StringComparison.Ordinal) ? name[8..] : name;

    /// <summary>The compilation of each project, each built once, with the projects it references built first.</summary>
    /// <param name="projects">The projects.</param>
    /// <param name="trees">Each C# file that parsed, by its path.</param>
    private sealed class Compilations(List<CSharpProject> projects, Dictionary<string, SyntaxTree> trees)
    {
        /// <summary>Each project's compilation, once built.</summary>
        private readonly Dictionary<CSharpProject, CSharpCompilation> built = [];

        /// <summary>The projects whose compilation is being built, so a cycle of references ends.</summary>
        private readonly HashSet<CSharpProject> building = [];

        /// <summary>A project's compilation.</summary>
        public CSharpCompilation Of(CSharpProject project)
        {
            if (built.TryGetValue(project, out var compilation))
            {
                return compilation;
            }

            building.Add(project);

            var references = new List<MetadataReference>(Runtime.Value);

            // A project reference adds the referenced project's declarations (yak-graph spec CS-2).
            foreach (var (_, path) in project.References)
            {
                if (projects.FirstOrDefault(other => other.File?.Path == path) is { } other && !building.Contains(other))
                {
                    references.Add(Of(other).ToMetadataReference());
                }
            }

            var usings = string.Concat(project.Usings.Select(written => written.Code + "\n"));
            var sources = project.Sources.Where(trees.ContainsKey).Select(path => trees[path]);

            compilation = CSharpCompilation.Create(
                project.Name,
                [CSharpSyntaxTree.ParseText(usings, Parsing, "<global usings>"), .. sources],
                references,
                new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, nullableContextOptions: NullableContextOptions.Enable));
            building.Remove(project);
            built[project] = compilation;

            return compilation;
        }
    }
}
```

```csharp path=readers/CSharp/FileReader.cs
// One C# file's facts, read from its syntax and its compilation's semantic model (yak-graph spec FACT-1 to
// FACT-4, FACT-7, CS-3, CS-4).

using System;
using System.Collections.Generic;
using System.Linq;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Yak.Readers.Protocol;

namespace Yak.Readers.CSharp;

/// <summary>Walks one C# file and adds its facts.</summary>
/// <param name="compilation">The file's project's compilation.</param>
/// <param name="model">The file's semantic model.</param>
/// <param name="namespaces">The namespaces the file brings in, for each name it uses that cannot be resolved.</param>
/// <param name="file">The file's facts.</param>
internal sealed class FileReader(CSharpCompilation compilation, SemanticModel model, IReadOnlyList<string> namespaces, FileFacts file)
    : CSharpSyntaxWalker
{
    /// <summary>How many steps of a chain of calls, or of constants built from constants, are followed.</summary>
    private const int Deepest = 16;

    /// <summary>The members the file declares, by full name, so a method's overloads are one symbol.</summary>
    private readonly HashSet<string> declared = new(StringComparer.Ordinal);

    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line)> seen = [];

    /// <summary>The relations already noted.</summary>
    private readonly HashSet<(string From, string? Full, string Name)> related = [];

    /// <inheritdoc />
    public override void VisitClassDeclaration(ClassDeclarationSyntax node)
    {
        Type(node);
        base.VisitClassDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitStructDeclaration(StructDeclarationSyntax node)
    {
        Type(node);
        base.VisitStructDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitInterfaceDeclaration(InterfaceDeclarationSyntax node)
    {
        Type(node);
        base.VisitInterfaceDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitRecordDeclaration(RecordDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        Type(node);

        // A record's positional parameters are its properties.
        foreach (var parameter in node.ParameterList?.Parameters ?? [])
        {
            if (Declared(node) is { } type)
            {
                Member(type, parameter.Identifier);
            }
        }

        base.VisitRecordDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitEnumDeclaration(EnumDeclarationSyntax node)
    {
        Type(node);
        base.VisitEnumDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitDelegateDeclaration(DelegateDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        if (model.GetDeclaredSymbol(node) is { } symbol)
        {
            Declare(symbol, node.Identifier);
        }

        base.VisitDelegateDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitMethodDeclaration(MethodDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);
        base.VisitMethodDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitPropertyDeclaration(PropertyDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);

        // A property's value, from its initializer or its body, when it is a string (yak-graph spec FACT-1).
        var value = node.Initializer?.Value ?? node.ExpressionBody?.Expression ?? Returned(node.AccessorList);

        if (value is not null && Within(node) is { } within && StringValue(value, 0) is { } text and not UnknownValue)
        {
            file.Strings.Add(new StringUse(within, text, new DeclaredSite(node.Identifier.ValueText), Line(value)));
        }

        base.VisitPropertyDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitEventDeclaration(EventDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);
        base.VisitEventDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitEnumMemberDeclaration(EnumMemberDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);
        base.VisitEnumMemberDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitVariableDeclarator(VariableDeclaratorSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var symbol = model.GetDeclaredSymbol(node);

        if (symbol is IFieldSymbol or IEventSymbol)
        {
            MemberOf(node, node.Identifier);
        }

        // A string a constant, a field or a local assigned once is declared with (yak-graph spec FACT-1).
        if (node.Initializer?.Value is { } value
            && (symbol is IFieldSymbol || (symbol is ILocalSymbol local && AssignedOnce(local)))
            && StringValue(value, 0) is { } text and not UnknownValue)
        {
            file.Strings.Add(new StringUse(Within(node), text, new DeclaredSite(node.Identifier.ValueText), Line(value)));
        }

        base.VisitVariableDeclarator(node);
    }

    /// <inheritdoc />
    public override void VisitIdentifierName(IdentifierNameSyntax node)
    {
        Use(node);
        base.VisitIdentifierName(node);
    }

    /// <inheritdoc />
    public override void VisitGenericName(GenericNameSyntax node)
    {
        Use(node);
        base.VisitGenericName(node);
    }

    /// <inheritdoc />
    public override void VisitArgument(ArgumentSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // A string given to a call, by position or by name (yak-graph spec FACT-1, FACT-4).
        if (node.Parent is BaseArgumentListSyntax list && Called(list.Parent) is { } call && StringValue(node.Expression, 0) is { } value)
        {
            var site = new ArgumentSite(new Argument(call, Position(node, list), Receiver(list.Parent)));

            file.Strings.Add(new StringUse(Within(node), value, site, Line(node)));
        }

        base.VisitArgument(node);
    }

    /// <inheritdoc />
    public override void VisitAttribute(AttributeSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var name = Target(node.Name, model.GetTypeInfo(node).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } type ? type : null);
        var within = Within(node);
        var arguments = node.ArgumentList?.Arguments ?? [];
        var index = 0;

        foreach (var argument in arguments)
        {
            Position position = argument.NameEquals is { } equals ? Protocol.Position.Named(equals.Name.Identifier.ValueText)
                : argument.NameColon is { } colon ? Protocol.Position.Named(colon.Name.Identifier.ValueText)
                : Protocol.Position.At(index++);

            if (StringValue(argument.Expression, 0) is { } value)
            {
                file.Strings.Add(new StringUse(within, value, new AttributeSite(name, position), Line(argument)));
            }
        }

        // An attribute given no positional argument gives the empty template (yak-graph spec FACT-7).
        if (index == 0)
        {
            file.Strings.Add(new StringUse(within, new Constant(string.Empty), new AttributeSite(name, Protocol.Position.At(0)), Line(node)));
        }

        base.VisitAttribute(node);
    }

    /// <inheritdoc />
    public override void VisitAssignmentExpression(AssignmentExpressionSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // A string assigned to a member, in an assignment or an object initializer (yak-graph spec FACT-1).
        var member = node.Left switch
        {
            MemberAccessExpressionSyntax access => access.Name.Identifier.ValueText,
            MemberBindingExpressionSyntax binding => binding.Name.Identifier.ValueText,
            IdentifierNameSyntax name when node.Parent is InitializerExpressionSyntax || model.GetSymbolInfo(name).Symbol is IFieldSymbol or IPropertySymbol =>
                name.Identifier.ValueText,
            _ => null,
        };

        if (node.IsKind(SyntaxKind.SimpleAssignmentExpression) && member is not null && StringValue(node.Right, 0) is { } value and not UnknownValue)
        {
            file.Strings.Add(new StringUse(Within(node), value, new AssignedSite(member), Line(node.Right)));
        }

        base.VisitAssignmentExpression(node);
    }

    /// <summary>A type the file declares, and what it implements or extends.</summary>
    private void Type(BaseTypeDeclarationSyntax node)
    {
        if (model.GetDeclaredSymbol(node) is not INamedTypeSymbol symbol)
        {
            return;
        }

        Declare(symbol, node.Identifier);

        var from = Names.Full(symbol);

        // A type relates to each type its base list names, with the type arguments it gives (yak-graph spec CS-4).
        foreach (var written in node.BaseList?.Types ?? [])
        {
            var type = model.GetTypeInfo(written.Type).Type as INamedTypeSymbol;
            var arguments = (Last(written.Type) as GenericNameSyntax)?.TypeArgumentList.Arguments
                .Select(argument => Target(argument, model.GetTypeInfo(argument).Type as INamedTypeSymbol))
                .ToList() ?? [];

            Relate(from, Target(written.Type, type is { TypeKind: not TypeKind.Error } ? type : null), arguments);
        }
    }

    /// <summary>A member the file declares, and the interface or base member it implements or overrides.</summary>
    private void MemberOf(SyntaxNode node, SyntaxToken identifier)
    {
        var symbol = model.GetDeclaredSymbol(node);

        if (symbol?.ContainingType is not { } type)
        {
            return;
        }

        Member(type, identifier);

        var from = Names.Full(symbol);

        foreach (var implemented in Implemented(symbol))
        {
            Relate(from, Protocol.Target.Resolved($"{implemented.ContainingType.Name}.{implemented.Name}", Names.Full(implemented.OriginalDefinition)), []);
        }
    }

    /// <summary>A member of a type, declared once for each name, so a method's overloads are one symbol.</summary>
    private void Member(INamedTypeSymbol type, SyntaxToken identifier)
    {
        var within = Names.Full(type);

        if (declared.Add($"{within}.{identifier.ValueText}"))
        {
            file.Declarations.Add(new Declaration(Protocol.SymbolKind.Member, identifier.ValueText, null, within, 0, Line(identifier)));
        }
    }

    /// <summary>A type's declaration.</summary>
    private void Declare(INamedTypeSymbol symbol, SyntaxToken identifier)
    {
        var outer = symbol.ContainingType is { } containing ? Names.Full(containing) : null;

        file.Declarations.Add(new Declaration(
            Protocol.SymbolKind.Type, symbol.Name, outer is null ? Names.Namespace(symbol) : null, outer, symbol.Arity, Line(identifier)));
    }

    /// <summary>The members a member implements or overrides: an interface's, or a base type's.</summary>
    private static IEnumerable<ISymbol> Implemented(ISymbol symbol)
    {
        var overridden = symbol switch
        {
            IMethodSymbol method => (ISymbol?)method.OverriddenMethod,
            IPropertySymbol property => property.OverriddenProperty,
            IEventSymbol @event => @event.OverriddenEvent,
            _ => null,
        };

        if (overridden is not null)
        {
            yield return overridden;
        }

        var explicitly = symbol switch
        {
            IMethodSymbol method => method.ExplicitInterfaceImplementations.Cast<ISymbol>(),
            IPropertySymbol property => property.ExplicitInterfaceImplementations,
            IEventSymbol @event => @event.ExplicitInterfaceImplementations,
            _ => [],
        };

        foreach (var member in explicitly)
        {
            yield return member;
        }

        foreach (var @interface in symbol.ContainingType.AllInterfaces)
        {
            foreach (var member in @interface.GetMembers(symbol.Name))
            {
                if (SymbolEqualityComparer.Default.Equals(symbol.ContainingType.FindImplementationForInterfaceMember(member), symbol))
                {
                    yield return member;
                }
            }
        }
    }

    /// <summary>A relation, noted once.</summary>
    private void Relate(string from, Target to, List<Target> arguments)
    {
        if (related.Add((from, to.Full, to.Name)))
        {
            file.Relations.Add(new Relation(from, to, arguments));
        }
    }

    /// <summary>A use of a type or a member by a name (yak-graph spec FACT-1, FACT-3).</summary>
    private void Use(SimpleNameSyntax node)
    {
        // A namespace's own name, the names using directives bring in, an argument's name and `nameof` are no
        // uses.
        if (node.IsVar || node.Parent is NameColonSyntax or NameEqualsSyntax || IsNameOf(node.Parent)
            || node.AncestorsAndSelf().Any(ancestor => ancestor is UsingDirectiveSyntax
                || ancestor.Parent is BaseNamespaceDeclarationSyntax declaration && declaration.Name == ancestor))
        {
            return;
        }

        var symbol = Bound(node);

        if (symbol is null ? !Named(node) : !Names.IsSymbol(symbol))
        {
            return;
        }

        var target = Target(node, symbol);
        var within = Within(node);
        var line = Line(node);

        if (seen.Add((within, target.Name, target.Full, line)))
        {
            file.References.Add(new Reference(within, target, Argument(node), line));
        }
    }

    /// <summary>
    /// Whether a name no symbol is bound to is a name of its own: written alone, or after a type or a
    /// namespace; not a member of a value, as <c>app.Services</c>, whose type is not resolved.
    /// </summary>
    private bool Named(SimpleNameSyntax node) =>
        node.Parent switch
        {
            MemberAccessExpressionSyntax access when access.Name == node => TypeLike(access.Expression) is not null,
            MemberBindingExpressionSyntax => false,
            _ => true,
        };

    /// <summary>When a use is an argument of a call, as <c>new GetItem(id)</c> passed to <c>Send</c>, that call.</summary>
    private Argument? Argument(SimpleNameSyntax node)
    {
        SyntaxNode use = node;

        while (use.Parent is MemberAccessExpressionSyntax access && access.Name == use || use.Parent is QualifiedNameSyntax qualified && qualified.Right == use)
        {
            use = use.Parent;
        }

        if (use.Parent is ObjectCreationExpressionSyntax creation && creation.Type == use)
        {
            use = creation;
        }

        return use.Parent is ArgumentSyntax argument && argument.Parent is ArgumentListSyntax list && list.Parent is InvocationExpressionSyntax
            && Called(list.Parent) is { } call
                ? new Argument(call, Position(argument, list), Receiver(list.Parent))
                : null;
    }

    /// <summary>The method or type a call or an object creation calls, as a target; nothing when it is not called by a name.</summary>
    private Target? Called(SyntaxNode? call)
    {
        switch (call)
        {
            case InvocationExpressionSyntax invocation when !IsNameOf(invocation):
                var name = invocation.Expression switch
                {
                    SimpleNameSyntax simple => simple,
                    MemberAccessExpressionSyntax access => access.Name,
                    MemberBindingExpressionSyntax binding => binding.Name,
                    _ => null,
                };

                return name is null ? null : Target(name, Bound(invocation));
            case ObjectCreationExpressionSyntax creation:
                return Target(creation.Type, model.GetTypeInfo(creation).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } type ? type : null);
            case ImplicitObjectCreationExpressionSyntax implicitly:
                return model.GetTypeInfo(implicitly).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } created
                    ? Protocol.Target.Resolved(created.Name, Names.Full(created), created.Arity)
                    : null;
            default:
                return null;
        }
    }

    /// <summary>
    /// The call whose result a call is made on, in the same method: directly, or through a local variable
    /// assigned once from it; with its string arguments and, in turn, its own (yak-graph spec FACT-1).
    /// </summary>
    private Receiver? Receiver(SyntaxNode? call, int depth = 0)
    {
        if (depth == Deepest || call is not InvocationExpressionSyntax { Expression: MemberAccessExpressionSyntax access })
        {
            return null;
        }

        var on = Unwrapped(access.Expression);

        if (on is IdentifierNameSyntax variable && model.GetSymbolInfo(variable).Symbol is ILocalSymbol local && AssignedOnce(local))
        {
            on = local.DeclaringSyntaxReferences.Select(reference => reference.GetSyntax()).OfType<VariableDeclaratorSyntax>()
                .FirstOrDefault()?.Initializer?.Value is { } value ? Unwrapped(value) : null;
        }

        if (on is not InvocationExpressionSyntax outer || Called(outer) is not { } target)
        {
            return null;
        }

        var strings = new List<Given>();

        foreach (var argument in outer.ArgumentList.Arguments)
        {
            if (StringValue(argument.Expression, 0) is { } value)
            {
                strings.Add(new Given(Position(argument, outer.ArgumentList), value));
            }
        }

        return new Receiver(target, strings, Receiver(outer, depth + 1));
    }

    /// <summary>Whether a node is a <c>nameof</c>, which the compiler makes a constant and calls nothing.</summary>
    private bool IsNameOf(SyntaxNode? node) =>
        node is InvocationExpressionSyntax { Expression: IdentifierNameSyntax { Identifier.ValueText: "nameof" } } invocation
            && Model(invocation).GetConstantValue(invocation).HasValue;

    /// <summary>An argument's position, from 0, or its name.</summary>
    private static Position Position(ArgumentSyntax argument, BaseArgumentListSyntax list) =>
        argument.NameColon is { } colon ? Protocol.Position.Named(colon.Name.Identifier.ValueText) : Protocol.Position.At(list.Arguments.IndexOf(argument));

    /// <summary>
    /// A string's value: a constant, worked out where it is built from constants or from a property returning
    /// one; a template of constant text and holes; a value known only at run time; or nothing when the
    /// expression is not a string (yak-graph spec FACT-4).
    /// </summary>
    private Value? StringValue(ExpressionSyntax expression, int depth)
    {
        var expressionModel = Model(expression);

        if (expressionModel.GetConstantValue(expression) is { HasValue: true, Value: string text })
        {
            return new Constant(text);
        }

        var pieces = depth < Deepest ? Pieces(expression, depth) : null;

        if (pieces is not null)
        {
            return pieces.Contains(null) ? new Template(Merged(pieces)) : new Constant(string.Concat(pieces));
        }

        if (depth < Deepest && expressionModel.GetSymbolInfo(expression).Symbol is IPropertySymbol property
            && property.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax() is PropertyDeclarationSyntax declaration
            && (declaration.ExpressionBody?.Expression ?? Returned(declaration.AccessorList) ?? (IsGetOnly(declaration) ? declaration.Initializer?.Value : null)) is { } returned
            && StringValue(returned, depth + 1) is Constant constant)
        {
            return constant;
        }

        var type = expressionModel.GetTypeInfo(expression).Type;

        return type?.SpecialType == SpecialType.System_String ? Value.Unknown : null;
    }

    /// <summary>The pieces of an interpolated string or a string concatenation, each text or <c>null</c> for a hole; nothing for any other expression.</summary>
    private List<string?>? Pieces(ExpressionSyntax expression, int depth)
    {
        switch (expression)
        {
            case InterpolatedStringExpressionSyntax interpolated:
                var pieces = new List<string?>();

                foreach (var content in interpolated.Contents)
                {
                    pieces.Add(content switch
                    {
                        InterpolatedStringTextSyntax text => text.TextToken.ValueText,
                        InterpolationSyntax { AlignmentClause: null, FormatClause: null } hole =>
                            StringValue(hole.Expression, depth + 1) is Constant constant ? constant.Text : null,
                        _ => null,
                    });
                }

                return pieces;
            case BinaryExpressionSyntax binary when binary.IsKind(SyntaxKind.AddExpression)
                && Model(binary).GetTypeInfo(binary).Type?.SpecialType == SpecialType.System_String:
                return [.. Part(binary.Left, depth), .. Part(binary.Right, depth)];
            case ParenthesizedExpressionSyntax parenthesized:
                return Pieces(parenthesized.Expression, depth);
            default:
                return null;
        }
    }

    /// <summary>One side of a concatenation, as pieces.</summary>
    private List<string?> Part(ExpressionSyntax side, int depth) =>
        StringValue(side, depth + 1) switch
        {
            Constant constant => [constant.Text],
            Template template => [.. template.Pieces],
            _ => [null],
        };

    /// <summary>A template's pieces with adjacent text joined, and empty text left out.</summary>
    private static List<string?> Merged(List<string?> pieces)
    {
        var merged = new List<string?>();

        foreach (var piece in pieces)
        {
            if (piece is null)
            {
                merged.Add(null);
            }
            else if (piece.Length > 0)
            {
                if (merged.Count > 0 && merged[^1] is { } before)
                {
                    merged[^1] = before + piece;
                }
                else
                {
                    merged.Add(piece);
                }
            }
        }

        return merged;
    }

    /// <summary>The expression a property's <c>get</c> returns, when its body is that one return.</summary>
    private static ExpressionSyntax? Returned(AccessorListSyntax? accessors) =>
        accessors?.Accessors.FirstOrDefault(accessor => accessor.IsKind(SyntaxKind.GetAccessorDeclaration)) is { } get
            ? get.ExpressionBody?.Expression ?? (get.Body?.Statements is [ReturnStatementSyntax { Expression: { } returned }] ? returned : null)
            : null;

    /// <summary>Whether a property has a <c>get</c> and no <c>set</c> or <c>init</c>, so its initializer is the value it always returns.</summary>
    private static bool IsGetOnly(PropertyDeclarationSyntax property) =>
        property.AccessorList?.Accessors is [{ Body: null, ExpressionBody: null } only] && only.IsKind(SyntaxKind.GetAccessorDeclaration);

    /// <summary>Whether a local variable is assigned only where it is declared.</summary>
    private bool AssignedOnce(ILocalSymbol local)
    {
        var declaration = local.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax();
        var body = declaration?.Ancestors().FirstOrDefault(ancestor => ancestor is BaseMethodDeclarationSyntax or AccessorDeclarationSyntax
            or LocalFunctionStatementSyntax or AnonymousFunctionExpressionSyntax or GlobalStatementSyntax or CompilationUnitSyntax);

        if (declaration is not VariableDeclaratorSyntax { Initializer: not null } || body is null)
        {
            return false;
        }

        var scope = body is GlobalStatementSyntax ? body.Parent! : body;

        return !scope.DescendantNodes().Any(node => node switch
        {
            AssignmentExpressionSyntax assignment => Refers(assignment.Left, local),
            PrefixUnaryExpressionSyntax or PostfixUnaryExpressionSyntax => node.ChildNodes().Any(operand => Refers(operand, local)),
            ArgumentSyntax argument => !argument.RefKindKeyword.IsKind(SyntaxKind.None) && Refers(argument.Expression, local),
            _ => false,
        });
    }

    /// <summary>Whether an expression names a local variable.</summary>
    private bool Refers(SyntaxNode expression, ILocalSymbol local) =>
        expression is IdentifierNameSyntax name && SymbolEqualityComparer.Default.Equals(Model(name).GetSymbolInfo(name).Symbol, local);

    /// <summary>An expression without the parentheses or the <c>!</c> around it.</summary>
    private static ExpressionSyntax Unwrapped(ExpressionSyntax expression) =>
        expression switch
        {
            ParenthesizedExpressionSyntax parenthesized => Unwrapped(parenthesized.Expression),
            PostfixUnaryExpressionSyntax postfix when postfix.IsKind(SyntaxKind.SuppressNullableWarningExpression) => Unwrapped(postfix.Operand),
            _ => expression,
        };

    /// <summary>
    /// The symbol a name or a call is bound to: the one the compiler chose, or the one its candidates all
    /// name, as a method whose overloads the compiler could not choose between.
    /// </summary>
    private ISymbol? Bound(SyntaxNode node)
    {
        var info = Model(node).GetSymbolInfo(node);

        if (info.Symbol is { } symbol)
        {
            return symbol;
        }

        var candidates = info.CandidateSymbols.Where(Names.IsSymbol).ToList();

        return candidates.Count > 0 && candidates.Select(Names.Full).Distinct(StringComparer.Ordinal).Count() == 1 ? candidates[0] : null;
    }

    /// <summary>A symbol as a use names it: as written, with its full name when it is resolved, else with the namespaces the file brings in.</summary>
    private Target Target(SyntaxNode written, ISymbol? symbol)
    {
        var name = Written(written);
        var arity = Last(written) is GenericNameSyntax generic ? generic.TypeArgumentList.Arguments.Count : 0;

        return symbol is null || symbol is ITypeSymbol { TypeKind: TypeKind.Error }
            ? Protocol.Target.Unresolved(name, namespaces, arity)
            : Protocol.Target.Resolved(name, Names.Full(symbol), arity);
    }

    /// <summary>A name as the code writes it, with the names of types and namespaces the code writes before it, and no type arguments.</summary>
    private string Written(SyntaxNode node) =>
        node switch
        {
            SimpleNameSyntax simple when simple.Parent is MemberAccessExpressionSyntax access && access.Name == simple =>
                TypeLike(access.Expression) is { } before ? $"{before}.{simple.Identifier.ValueText}" : simple.Identifier.ValueText,
            SimpleNameSyntax simple when simple.Parent is QualifiedNameSyntax qualified && qualified.Right == simple =>
                $"{Written(qualified.Left)}.{simple.Identifier.ValueText}",
            SimpleNameSyntax simple => simple.Identifier.ValueText,
            QualifiedNameSyntax qualified => $"{Written(qualified.Left)}.{qualified.Right.Identifier.ValueText}",
            AliasQualifiedNameSyntax alias => alias.Name.Identifier.ValueText,
            PredefinedTypeSyntax predefined => predefined.Keyword.ValueText,
            NullableTypeSyntax nullable => Written(nullable.ElementType),
            _ => node.ToString(),
        };

    /// <summary>
    /// How the code writes an expression that names a type or a namespace, or may, as a name no symbol is
    /// bound to; or nothing when it is a value, as a variable, a member or a call.
    /// </summary>
    private string? TypeLike(ExpressionSyntax expression)
    {
        switch (expression)
        {
            case SimpleNameSyntax name:
                return Bound(name) is null or ITypeSymbol or INamespaceSymbol or IAliasSymbol ? name.Identifier.ValueText : null;
            case MemberAccessExpressionSyntax access:
                var before = TypeLike(access.Expression);

                return before is not null && Bound(access.Name) is null or ITypeSymbol or INamespaceSymbol
                    ? $"{before}.{access.Name.Identifier.ValueText}"
                    : null;
            case QualifiedNameSyntax qualified:
                return Written(qualified);
            case AliasQualifiedNameSyntax alias:
                return alias.Name.Identifier.ValueText;
            case PredefinedTypeSyntax predefined:
                return predefined.Keyword.ValueText;
            default:
                return null;
        }
    }

    /// <summary>The last simple name of a written name.</summary>
    private static SyntaxNode Last(SyntaxNode node) =>
        node switch
        {
            QualifiedNameSyntax qualified => qualified.Right,
            AliasQualifiedNameSyntax alias => alias.Name,
            NullableTypeSyntax nullable => Last(nullable.ElementType),
            _ => node,
        };

    /// <summary>
    /// The full name of the symbol a node is in: the member it is in, or else the type; or nothing outside
    /// every type, as in top-level statements.
    /// </summary>
    private string? Within(SyntaxNode node)
    {
        foreach (var ancestor in node.AncestorsAndSelf())
        {
            var symbol = ancestor switch
            {
                VariableDeclaratorSyntax variable when variable.Parent?.Parent is BaseFieldDeclarationSyntax => model.GetDeclaredSymbol(variable),
                MethodDeclarationSyntax or PropertyDeclarationSyntax or EventDeclarationSyntax or EnumMemberDeclarationSyntax =>
                    model.GetDeclaredSymbol(ancestor),
                BaseTypeDeclarationSyntax or DelegateDeclarationSyntax => model.GetDeclaredSymbol(ancestor),
                _ => null,
            };

            if (symbol is not null)
            {
                return Names.Full(symbol);
            }
        }

        return null;
    }

    /// <summary>The type a record declares, if the model knows it.</summary>
    private INamedTypeSymbol? Declared(RecordDeclarationSyntax node) => model.GetDeclaredSymbol(node);

    /// <summary>The semantic model of the tree a node is in: the file's, or another file's of the compilation, as a property's declaration.</summary>
    private SemanticModel Model(SyntaxNode node) =>
        node.SyntaxTree == model.SyntaxTree ? model : compilation.GetSemanticModel(node.SyntaxTree);

    /// <summary>A node's line, from 1.</summary>
    private static int Line(SyntaxNode node) => node.GetLocation().GetLineSpan().StartLinePosition.Line + 1;

    /// <summary>A token's line, from 1.</summary>
    private static int Line(SyntaxToken token) => token.GetLocation().GetLineSpan().StartLinePosition.Line + 1;
}

/// <summary>How the facts name a symbol.</summary>
internal static class Names
{
    /// <summary>
    /// A symbol's full name: its namespace, or the full name of the type it is declared in, then its simple
    /// name, joined by <c>.</c>; a constructor is its type, and a property's accessor its property.
    /// </summary>
    public static string Full(ISymbol symbol)
    {
        ArgumentNullException.ThrowIfNull(symbol);

        symbol = Normal(symbol);

        if (symbol is INamedTypeSymbol type)
        {
            return type.ContainingType is { } containing ? $"{Full(containing)}.{type.Name}"
                : Namespace(type) is { } name ? $"{name}.{type.Name}"
                : type.Name;
        }

        return symbol.ContainingType is { } owner ? $"{Full(owner)}.{symbol.Name}" : symbol.Name;
    }

    /// <summary>A type's namespace, or nothing for the global namespace.</summary>
    public static string? Namespace(ISymbol symbol)
    {
        ArgumentNullException.ThrowIfNull(symbol);

        return symbol.ContainingNamespace is { IsGlobalNamespace: false } name ? name.ToDisplayString() : null;
    }

    /// <summary>Whether a symbol is one a use is a fact of: a type or a type's member, not a variable, a parameter or a namespace.</summary>
    public static bool IsSymbol(ISymbol symbol) =>
        Normal(symbol) is INamedTypeSymbol { TypeKind: not TypeKind.Error } or IMethodSymbol { MethodKind: not MethodKind.LocalFunction and not MethodKind.AnonymousFunction }
            or IPropertySymbol or IFieldSymbol or IEventSymbol;

    /// <summary>The symbol a use names, as the facts name it: a generic's definition, a constructor's type, an accessor's property, an extension method as declared.</summary>
    private static ISymbol Normal(ISymbol symbol) =>
        symbol switch
        {
            IAliasSymbol alias => Normal(alias.Target),
            IMethodSymbol { MethodKind: MethodKind.Constructor or MethodKind.StaticConstructor } constructor => constructor.ContainingType.OriginalDefinition,
            IMethodSymbol { AssociatedSymbol: { } associated } => associated.OriginalDefinition,
            IMethodSymbol { ReducedFrom: { } reduced } => reduced.OriginalDefinition,
            _ => symbol.OriginalDefinition,
        };
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
dotnet test --solution readers/Readers.slnx
```

Expected: 15 tests pass, none fail, the nine of `CSharpReaderTests` among them; the build has no warning;
`target/readers/bin/CSharp/debug/yak-reader-csharp.dll` exists.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
git add readers
git commit -m "feat(graph): read C# projects from their source with a reader program of their own"
```

Expected: both pass; the commit is made on `feat/yak-graph-readers`.

### Task 4: The readers' gate, locally and in CI

**Implements:** AMD-2, TEST-4

**Test:** `node --test scripts/contributing.test.mjs scripts/workflow.test.mjs`

**Files:**
- Modify: `scripts/contributing.test.mjs`, `scripts/workflow.test.mjs`, `CONTRIBUTING.md`,
  `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: task 2's and task 3's solution, `readers/Readers.slnx`.
- Produces: the gate `dotnet test --solution readers/Readers.slnx`, before `cargo test`, in CONTRIBUTING.md
  and in CI's target job.

- [ ] **Step 1: Write the failing tests**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
  assert.ok(guide.includes('node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"'));
});
=======
test("the gates it names run the scripts' tests as well as the launcher's (spec GATE-2)", () => {
  assert.ok(guide.includes('node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"'));
});

test('the gates build and test the readers before the Rust tests, and the toolchain names the .NET SDK (yak-graph spec AMD-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');
  const readers = text.indexOf('dotnet test --solution readers/Readers.slnx\n');

  assert.ok(text.includes('- The .NET 10 SDK or later, for the C# and SQL readers in `readers/`.'));
  assert.ok(readers > 0);
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});
>>>>>>> replace
```

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
    );
  }
});
=======
    );
  }
});

test("every target builds and tests the readers, with the .NET SDK, before the Rust tests (yak-graph spec TEST-4, AMD-2)", () => {
  const sdk = workflow.indexOf('uses: actions/setup-dotnet@');
  const readers = workflow.indexOf('run: dotnet test --solution readers/Readers.slnx');
  const target = workflow.indexOf('\n  target:');
  const after = workflow.indexOf('\n  rehearse:');

  assert.equal(count('uses: actions/setup-dotnet@'), 1);
  assert.equal(count('run: dotnet test --solution readers/Readers.slnx'), 1);
  assert.ok(target < sdk && sdk < readers && readers < workflow.indexOf('run: cargo test --release --locked') && readers < after);
});
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
node --test scripts/contributing.test.mjs scripts/workflow.test.mjs
```

Expected: the two new tests fail, and every other passes.

- [ ] **Step 3: Write the change**

````markdown edit path=CONTRIBUTING.md
<<<<<<< find
  fetches that version by itself the first time it runs here.
- Node 22.18 or later, for the launcher, its tests and the scripts in `scripts/`. They need no
  package beyond Node itself.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and
`Cargo.lock` is committed.

## The gates

Four commands. All four pass before a change is reviewable.

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```
=======
  fetches that version by itself the first time it runs here.
- Node 22.18 or later, for the launcher, its tests and the scripts in `scripts/`. They need no
  package beyond Node itself.
- The .NET 10 SDK or later, for the C# and SQL readers in `readers/`. `global.json` runs their
  tests on Microsoft.Testing.Platform, and their packages are pinned in
  `readers/Directory.Packages.props`.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and
`Cargo.lock` is committed.

## The gates

Five commands. All five pass before a change is reviewable.

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/Readers.slnx
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```
>>>>>>> replace
````

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
        run: cargo fmt --check
      - name: Lint
        run: cargo clippy --release --all-targets --locked -- -D warnings
      - name: Tests, on the release build that is packed
        run: cargo test --release --locked
      - name: What the binary asks of the system
=======
        run: cargo fmt --check
      - name: Lint
        run: cargo clippy --release --all-targets --locked -- -D warnings
      # The C# and SQL readers, built and tested; the Rust tests that start a reader find them built (spec TEST-4,
      # AMD-2). The SDK runs without ICU, which the manylinux images lack.
      - uses: actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73 # v6.1.0
        with:
          dotnet-version: 10.0.x
      - name: The readers' tests
        run: dotnet test --solution readers/Readers.slnx
        env:
          DOTNET_SYSTEM_GLOBALIZATION_INVARIANT: 'true'
      - name: Tests, on the release build that is packed
        run: cargo test --release --locked
      - name: What the binary asks of the system
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
node --test scripts/contributing.test.mjs scripts/workflow.test.mjs
```

Expected: every test passes.

- [ ] **Step 5: Run the gates and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/Readers.slnx
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add CONTRIBUTING.md .github/workflows/ci.yml scripts
git commit -m "ci: build and test the readers on every target, before the Rust tests"
```

Expected: all five gates pass; the commit is made on `feat/yak-graph-readers`.
