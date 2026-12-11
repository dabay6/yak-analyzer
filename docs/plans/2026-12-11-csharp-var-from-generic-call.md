# C# reader: type a value from an unseen generic call's type argument: implementation plan

**Goal:** A member called on a value from an unseen generic call, as `var repository =
services.GetRequiredService<IRepository>(); repository.Get(id);`, links to `IRepository.Get` as the
same call through an injected field does.

**Architecture:** Four small helpers in the C# reader's `FileReader.cs`: `Guessed` gives a guessable
call's type (the one definition of the guess), `GuessedType` follows a value to such a call through
`var` locals, `GuessedMember` looks a name up on that type, and `Overridden` lets an override stand
for what it overrides. `Use` and `Called` fall back to `GuessedMember` when nothing binds, and
`WrittenType` (FACT-8) gains a case for a guessable call, so a member use, a call's name and a value
given to a call all read the same type. The README describes the guess.

**Spec:** docs/specs/2026-12-11-csharp-var-from-generic-call-design.md

**Implements:** GUESS-1 to GUESS-6, GTEST-1 to GTEST-5

## Global constraints

- The reader stays source-only (first slice CS-1): no package is loaded, and the protocol's shape
  does not change (spec non-goals).
- The guess replaces only Roslyn's error type, and only for a type argument declared in the analyzed
  code (GUESS-1, Terms); nothing reported today disappears, and the one change is a call on a guessed
  value named resolved (GUESS-5).
- The gates of `CONTRIBUTING.md` pass; for this plan, `dotnet test --solution
  readers/dotnet/Readers.slnx`, which builds the readers with their analyzers and runs every reader
  test.
- Tests use made-up projects (`CONTRIBUTING.md`), read with `CSharpReader` and compared whole with
  `Project.Expect`, as `CSharpReaderTests.cs` does.

## The decisions this plan makes

- **One task.** The code is four helpers and three one-line hooks, and GTEST-1 to GTEST-4 each need
  all of it; splitting would leave a task whose tests cannot fail on their own. Session's call.
- **`Guessed` holds the whole definition of a guessable call** (GUESS-1, Terms): the one type
  argument, no symbol and no one-type-parameter candidate, the call's type still Roslyn's error type,
  and a class, interface, struct or enum declared in source (`Locations.Any(IsInSource)`, the test
  `ValueType` already uses for "declared in the reader's projects", which covers a referenced C#
  project's types, CS-5). `GuessedType` and `WrittenType` both reach the guess only through it.
  Session's call.
- **Hiding is left to `LookupSymbols`.** C#'s member lookup already leaves out a member another
  member hides with `new`, so the lookup never returns a hidden member beside the one hiding it;
  overrides are dropped explicitly through `Overridden`, compared by `OriginalDefinition`, whether or
  not the lookup already left the base member out (GUESS-3). Session's call.
- **What the builder was to find out (spec Terms, Risks), found by running a prototype of this
  plan's code:**
  - `GetRequiredService<IRepository>()` on `IServiceProvider` is unseen in the test host: the
    motivating case links, and today's reader reports no reference to `GetRequiredService` at all.
  - `GetService<IRepository>()` on `IServiceProvider` is not given the error type: Roslyn types the
    wrong-arity call from its candidate, so there is no guess, and GTEST-1 and GTEST-4 hold today's
    facts for it (the reference to `System.IServiceProvider.GetService`, no reference to `Get`, no
    FACT-8 reference).
- **The tests' other cases call `Resolve<T>` on `Container`,** a type no file declares, so no
  extension method can bind in any test host (spec Risks). Session's call.
- **GTEST-3's test holds today's facts, so it passes before the code too,** as the spec means it to:
  it pins what must not change. The task's Test line still fails before the code, through GTEST-1,
  GTEST-2 and GTEST-4. Session's call.
- **Test names** follow the file's sentence-like names: one test per GTEST requirement, GTEST-5 being
  the whole suite the Test line runs. Session's call.

## Review focus

- **A generic guessed type with a package's type argument, `Resolve<IRepository<ExternalDto>>()`:**
  Terms makes it guessable; `Guessed` checks only the outer type's locations, and `LookupSymbols`
  on the constructed type finds the members of `IRepository<T>`. No test pins it; the reviewer
  checks `Guessed`'s pattern reads `IRepository<ExternalDto>` as declared in source.
- **Nested conditional access, `a?.B()?.C()`:** Roslyn nests the second conditional access inside the
  first's `WhenNotNull`, so `GuessedMember` takes the receiver of the conditional access whose
  `WhenNotNull` holds the binding, not the nearest one. GTEST-2's `Nested` case pins it.
- **A guessed local in a lambda or a local function:** `GuessedType` follows the local's own
  declaration, wherever it is, with `Model(name)` for its tree. No test of its own.
- **Speed:** `GuessedMember` runs only when `Bound` finds nothing, and does no lookup unless the
  receiver leads to a guessable call within `Deepest` steps.

### Task 1: Type a value from an unseen generic call's type argument

**Implements:** GUESS-1 to GUESS-6, GTEST-1 to GTEST-5

**Test:** `dotnet test --solution readers/dotnet/Readers.slnx`

**Files:**
- Modify: `readers/dotnet/CSharp/FileReader.cs`, `readers/dotnet/Tests/CSharpReaderTests.cs`,
  `readers/dotnet/CSharp/README.md`

**Interfaces:**
- Consumes: `FileReader`'s `Model`, `Unwrapped`, `Bound`, `Target`, `Deepest`, `Names.Full`,
  `Names.IsSymbol`, `Protocol.Target.Resolved`; Roslyn's `SemanticModel.LookupSymbols`,
  `GetSymbolInfo`, `GetTypeInfo`; the tests' `Project`, `Project.Expect` and `Plain`.
- Produces: private `FileReader.Guessed`, `GuessedType`, `GuessedMember`, `Overridden` and `OneByName`; no public
  API changes, and the reader protocol is unchanged.

- [ ] **Step 1: Write the failing tests**

Four tests, one per GTEST requirement, before the test of a project the reader changes no file of:

```csharp edit path=readers/dotnet/Tests/CSharpReaderTests.cs
<<<<<<< find
    /// <summary>The reader changes no file of the project it reads (READ-5).</summary>
=======
    /// <summary>
    /// A member called on a local from an unseen generic call, as from `GetRequiredService` of a package, links as
    /// the same call through an injected field does; `GetService`'s wrong-arity call keeps the type the compiler
    /// gives it (csharp-var-from-generic-call spec GTEST-1).
    /// </summary>
    [Fact]
    public void TypesALocalFromAnUnseenGenericCallsTypeArgumentAsAnInjectedFieldIsTyped()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Uses.cs", "using Microsoft.Extensions.DependencyInjection;\nusing System;\n\nnamespace Shop;\n\npublic interface IRepository\n{\n    int Get(int id);\n}\n\npublic sealed class Items(IRepository repository)\n{\n    public int ByField(int id) => repository.Get(id);\n\n    public int ByLocal(IServiceProvider services, int id)\n    {\n        var local = services.GetRequiredService<IRepository>();\n        return local.Get(id);\n    }\n\n    public int ByService(IServiceProvider services, int id)\n    {\n        var local = services.GetService<IRepository>();\n        return local.Get(id);\n    }\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Uses.cs","declarations":[{"kind":"type","name":"IRepository","namespace":"Shop","line":6},{"kind":"member","name":"Get","within":"Shop.IRepository","line":8},{"kind":"type","name":"Items","namespace":"Shop","line":11},{"kind":"member","name":"ByField","within":"Shop.Items","line":13},{"kind":"member","name":"ByLocal","within":"Shop.Items","line":15},{"kind":"member","name":"ByService","within":"Shop.Items","line":21}],"references":[{"within":"Shop.Items","to":{"name":"IRepository","full":"Shop.IRepository"},"line":11},{"within":"Shop.Items.ByField","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":13},{"within":"Shop.Items.ByLocal","to":{"name":"IServiceProvider","full":"System.IServiceProvider"},"line":15},{"within":"Shop.Items.ByLocal","to":{"name":"IRepository","full":"Shop.IRepository"},"line":17},{"within":"Shop.Items.ByLocal","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":18},{"within":"Shop.Items.ByService","to":{"name":"IServiceProvider","full":"System.IServiceProvider"},"line":21},{"within":"Shop.Items.ByService","to":{"name":"GetService","full":"System.IServiceProvider.GetService","arity":1},"line":23},{"within":"Shop.Items.ByService","to":{"name":"IRepository","full":"Shop.IRepository"},"line":23}]}""");
    }

    /// <summary>
    /// The guess through a chained call, `?.` once or twice, a reassigned local and a local from another, to a member
    /// an interface inherits and to a class's override (csharp-var-from-generic-call spec GTEST-2).
    /// </summary>
    [Fact]
    public void GuessesThroughAChainALocalFollowedOrReassignedAnInheritedMemberAndAnOverride()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Uses.cs", "namespace Shop;\n\npublic interface IReader\n{\n    int Count();\n}\n\npublic interface IRepository : IReader\n{\n    int Get(int id);\n}\n\npublic class Store\n{\n    public virtual int Load() => 0;\n}\n\npublic sealed class Cached : Store\n{\n    public override int Load() => 1;\n}\n\npublic static class Uses\n{\n    public static int Chained(Container services) => services.Resolve<IRepository>().Get(1);\n\n    public static int? Conditional(Container services)\n    {\n        var repository = services.Resolve<IRepository>();\n        return repository?.Get(2);\n    }\n\n    public static int Reassigned(Container services, Container other)\n    {\n        var repository = services.Resolve<IRepository>();\n        repository = other.Resolve<IRepository>();\n        return repository.Get(3);\n    }\n\n    public static int Followed(Container services)\n    {\n        var first = services.Resolve<IRepository>();\n        var second = first;\n        return second.Get(4);\n    }\n\n    public static int Inherited(Container services) => services.Resolve<IRepository>().Count();\n\n    public static int Overrides(Container services) => services.Resolve<Cached>().Load();\n\n    public static int? Nested(Container services) => services.Resolve<IRepository>()?.Get(5).ToString()?.Length;\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Uses.cs","declarations":[{"kind":"type","name":"IReader","namespace":"Shop","line":3},{"kind":"member","name":"Count","within":"Shop.IReader","line":5},{"kind":"type","name":"IRepository","namespace":"Shop","line":8},{"kind":"member","name":"Get","within":"Shop.IRepository","line":10},{"kind":"type","name":"Store","namespace":"Shop","line":13},{"kind":"member","name":"Load","within":"Shop.Store","line":15},{"kind":"type","name":"Cached","namespace":"Shop","line":18},{"kind":"member","name":"Load","within":"Shop.Cached","line":20},{"kind":"type","name":"Uses","namespace":"Shop","line":23},{"kind":"member","name":"Chained","within":"Shop.Uses","line":25},{"kind":"member","name":"Conditional","within":"Shop.Uses","line":27},{"kind":"member","name":"Reassigned","within":"Shop.Uses","line":33},{"kind":"member","name":"Followed","within":"Shop.Uses","line":40},{"kind":"member","name":"Inherited","within":"Shop.Uses","line":47},{"kind":"member","name":"Overrides","within":"Shop.Uses","line":49},{"kind":"member","name":"Nested","within":"Shop.Uses","line":51}],"references":[{"within":"Shop.IRepository","to":{"name":"IReader","full":"Shop.IReader"},"line":8},{"within":"Shop.Cached","to":{"name":"Store","full":"Shop.Store"},"line":18},{"within":"Shop.Uses.Chained","to":{"name":"Container"},"line":25},{"within":"Shop.Uses.Chained","to":{"name":"IRepository","full":"Shop.IRepository"},"line":25},{"within":"Shop.Uses.Chained","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":25},{"within":"Shop.Uses.Conditional","to":{"name":"Container"},"line":27},{"within":"Shop.Uses.Conditional","to":{"name":"IRepository","full":"Shop.IRepository"},"line":29},{"within":"Shop.Uses.Conditional","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":30},{"within":"Shop.Uses.Reassigned","to":{"name":"Container"},"line":33},{"within":"Shop.Uses.Reassigned","to":{"name":"IRepository","full":"Shop.IRepository"},"line":35},{"within":"Shop.Uses.Reassigned","to":{"name":"IRepository","full":"Shop.IRepository"},"line":36},{"within":"Shop.Uses.Reassigned","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":37},{"within":"Shop.Uses.Followed","to":{"name":"Container"},"line":40},{"within":"Shop.Uses.Followed","to":{"name":"IRepository","full":"Shop.IRepository"},"line":42},{"within":"Shop.Uses.Followed","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":44},{"within":"Shop.Uses.Inherited","to":{"name":"Container"},"line":47},{"within":"Shop.Uses.Inherited","to":{"name":"IRepository","full":"Shop.IRepository"},"line":47},{"within":"Shop.Uses.Inherited","to":{"name":"Count","full":"Shop.IReader.Count"},"line":47},{"within":"Shop.Uses.Overrides","to":{"name":"Container"},"line":49},{"within":"Shop.Uses.Overrides","to":{"name":"Cached","full":"Shop.Cached"},"line":49},{"within":"Shop.Uses.Overrides","to":{"name":"Load","full":"Shop.Cached.Load"},"line":49},{"within":"Shop.Uses.Nested","to":{"name":"Container"},"line":51},{"within":"Shop.Uses.Nested","to":{"name":"IRepository","full":"Shop.IRepository"},"line":51},{"within":"Shop.Uses.Nested","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":51}],"relations":[{"from":"Shop.IRepository","to":{"name":"IReader","full":"Shop.IReader"}},{"from":"Shop.Cached","to":{"name":"Store","full":"Shop.Store"}},{"from":"Shop.Cached.Load","to":{"name":"Store.Load","full":"Shop.Store.Load"}}]}""");
    }

    /// <summary>
    /// No guess for a package's type, a type parameter, two type arguments, a seen method, an array, a name the
    /// guessed type lacks or one two interfaces declare: today's facts (csharp-var-from-generic-call spec GTEST-3).
    /// </summary>
    [Fact]
    public void MakesNoGuessForAPackagesTypeAParameterTwoArgumentsASeenMethodAnArrayOrAnUnclearMember()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Uses.cs", "using Microsoft.Extensions.Logging;\nusing System.Linq;\n\nnamespace Shop;\n\npublic sealed class Item\n{\n    public int Where() => 0;\n}\n\npublic interface IFirst\n{\n    int Same();\n}\n\npublic interface ISecond\n{\n    int Same();\n}\n\npublic interface IBoth : IFirst, ISecond\n{\n}\n\npublic interface IRepository\n{\n    int Get(int id);\n}\n\npublic sealed class Box\n{\n    public T Get<T>() => default!;\n\n    public IQueryable<T> Query<T>() => null!;\n}\n\npublic static class Uses\n{\n    public static void Package(Container services) => services.Resolve<ILogger<Item>>().LogInformation(\"x\");\n\n    public static int Parameter<T>(Container services) => services.Resolve<T>().Where();\n\n    public static int Two(Container services) => services.Resolve<IRepository, Item>().Get(1);\n\n    public static int Seen(Box box) => box.Get<IRepository>().Get(1);\n\n    public static object Query(Box box) => box.Query<Item>().Where();\n\n    public static int Array(Container services) => services.Resolve<Item[]>().Where();\n\n    public static int Missing(Container services) => services.Resolve<IRepository>().Nothing();\n\n    public static int Ambiguous(Container services) => services.Resolve<IBoth>().Same();\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Uses.cs","declarations":[{"kind":"type","name":"Item","namespace":"Shop","line":6},{"kind":"member","name":"Where","within":"Shop.Item","line":8},{"kind":"type","name":"IFirst","namespace":"Shop","line":11},{"kind":"member","name":"Same","within":"Shop.IFirst","line":13},{"kind":"type","name":"ISecond","namespace":"Shop","line":16},{"kind":"member","name":"Same","within":"Shop.ISecond","line":18},{"kind":"type","name":"IBoth","namespace":"Shop","line":21},{"kind":"type","name":"IRepository","namespace":"Shop","line":25},{"kind":"member","name":"Get","within":"Shop.IRepository","line":27},{"kind":"type","name":"Box","namespace":"Shop","line":30},{"kind":"member","name":"Get","within":"Shop.Box","line":32},{"kind":"member","name":"Query","within":"Shop.Box","line":34},{"kind":"type","name":"Uses","namespace":"Shop","line":37},{"kind":"member","name":"Package","within":"Shop.Uses","line":39},{"kind":"member","name":"Parameter","within":"Shop.Uses","line":41},{"kind":"member","name":"Two","within":"Shop.Uses","line":43},{"kind":"member","name":"Seen","within":"Shop.Uses","line":45},{"kind":"member","name":"Query","within":"Shop.Uses","line":47},{"kind":"member","name":"Array","within":"Shop.Uses","line":49},{"kind":"member","name":"Missing","within":"Shop.Uses","line":51},{"kind":"member","name":"Ambiguous","within":"Shop.Uses","line":53}],"references":[{"within":"Shop.IBoth","to":{"name":"IFirst","full":"Shop.IFirst"},"line":21},{"within":"Shop.IBoth","to":{"name":"ISecond","full":"Shop.ISecond"},"line":21},{"within":"Shop.Box.Query","to":{"name":"IQueryable","full":"System.Linq.IQueryable","arity":1},"line":34},{"within":"Shop.Uses.Package","to":{"name":"Container","namespaces":["Microsoft.Extensions.Logging","System.Linq"]},"line":39},{"within":"Shop.Uses.Package","to":{"name":"ILogger","namespaces":["Microsoft.Extensions.Logging","System.Linq"],"arity":1},"line":39},{"within":"Shop.Uses.Package","to":{"name":"Item","full":"Shop.Item"},"line":39},{"within":"Shop.Uses.Parameter","to":{"name":"Container","namespaces":["Microsoft.Extensions.Logging","System.Linq"]},"line":41},{"within":"Shop.Uses.Two","to":{"name":"Container","namespaces":["Microsoft.Extensions.Logging","System.Linq"]},"line":43},{"within":"Shop.Uses.Two","to":{"name":"IRepository","full":"Shop.IRepository"},"line":43},{"within":"Shop.Uses.Two","to":{"name":"Item","full":"Shop.Item"},"line":43},{"within":"Shop.Uses.Seen","to":{"name":"Box","full":"Shop.Box"},"line":45},{"within":"Shop.Uses.Seen","to":{"name":"Get","full":"Shop.Box.Get","arity":1},"line":45},{"within":"Shop.Uses.Seen","to":{"name":"IRepository","full":"Shop.IRepository"},"line":45},{"within":"Shop.Uses.Seen","to":{"name":"Get","full":"Shop.IRepository.Get"},"line":45},{"within":"Shop.Uses.Query","to":{"name":"Box","full":"Shop.Box"},"line":47},{"within":"Shop.Uses.Query","to":{"name":"Query","full":"Shop.Box.Query","arity":1},"line":47},{"within":"Shop.Uses.Query","to":{"name":"Item","full":"Shop.Item"},"line":47},{"within":"Shop.Uses.Array","to":{"name":"Container","namespaces":["Microsoft.Extensions.Logging","System.Linq"]},"line":49},{"within":"Shop.Uses.Array","to":{"name":"Item","full":"Shop.Item"},"line":49},{"within":"Shop.Uses.Missing","to":{"name":"Container","namespaces":["Microsoft.Extensions.Logging","System.Linq"]},"line":51},{"within":"Shop.Uses.Missing","to":{"name":"IRepository","full":"Shop.IRepository"},"line":51},{"within":"Shop.Uses.Ambiguous","to":{"name":"Container","namespaces":["Microsoft.Extensions.Logging","System.Linq"]},"line":53},{"within":"Shop.Uses.Ambiguous","to":{"name":"IBoth","full":"Shop.IBoth"},"line":53}],"strings":[{"within":"Shop.Uses.Package","value":"x","site":{"argument":{"call":{"name":"LogInformation","namespaces":["Microsoft.Extensions.Logging","System.Linq"]},"position":0,"receiver":{"call":{"name":"Resolve","namespaces":["Microsoft.Extensions.Logging","System.Linq"],"arity":1}}}},"line":39}],"relations":[{"from":"Shop.IBoth","to":{"name":"IFirst","full":"Shop.IFirst"}},{"from":"Shop.IBoth","to":{"name":"ISecond","full":"Shop.ISecond"}}]}""");
    }

    /// <summary>
    /// A guessed value given to a call gives its type, by a local or directly, and a call on it is named resolved, as
    /// the call a value or a string is given to and as a receiver; `GetService`'s wrong-arity call gives today's
    /// facts (csharp-var-from-generic-call spec GTEST-4).
    /// </summary>
    [Fact]
    public void GivesAGuessedValuesTypeToTheCallItIsGivenToAndNamesCallsOnItResolved()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Uses.cs", "using System;\n\nnamespace Shop;\n\npublic sealed record GetItem(int Id);\n\npublic sealed record Item(int Id);\n\npublic interface IRepository\n{\n    void Save(Item item);\n\n    IRepository Query(string sql);\n\n    void Run(string sql);\n}\n\npublic static class Uses\n{\n    public static void Sent(Container services, Bus bus)\n    {\n        var repository = services.Resolve<IRepository>();\n        bus.Send(repository);\n    }\n\n    public static void Direct(Container services, Bus bus) => bus.Send(services.Resolve<GetItem>());\n\n    public static void Saved(Container services, Item item)\n    {\n        var repository = services.Resolve<IRepository>();\n        repository.Save(item);\n        repository.Query(\"a\").Run(\"b\");\n    }\n\n    public static void Service(IServiceProvider services, Bus bus) => bus.Send(services.GetService<GetItem>());\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Uses.cs","declarations":[{"kind":"type","name":"GetItem","namespace":"Shop","line":5},{"kind":"member","name":"Id","within":"Shop.GetItem","line":5},{"kind":"type","name":"Item","namespace":"Shop","line":7},{"kind":"member","name":"Id","within":"Shop.Item","line":7},{"kind":"type","name":"IRepository","namespace":"Shop","line":9},{"kind":"member","name":"Save","within":"Shop.IRepository","line":11},{"kind":"member","name":"Query","within":"Shop.IRepository","line":13},{"kind":"member","name":"Run","within":"Shop.IRepository","line":15},{"kind":"type","name":"Uses","namespace":"Shop","line":18},{"kind":"member","name":"Sent","within":"Shop.Uses","line":20},{"kind":"member","name":"Direct","within":"Shop.Uses","line":26},{"kind":"member","name":"Saved","within":"Shop.Uses","line":28},{"kind":"member","name":"Service","within":"Shop.Uses","line":35}],"references":[{"within":"Shop.IRepository.Save","to":{"name":"Item","full":"Shop.Item"},"line":11},{"within":"Shop.IRepository.Query","to":{"name":"IRepository","full":"Shop.IRepository"},"line":13},{"within":"Shop.Uses.Sent","to":{"name":"Container","namespaces":["System"]},"line":20},{"within":"Shop.Uses.Sent","to":{"name":"Bus","namespaces":["System"]},"line":20},{"within":"Shop.Uses.Sent","to":{"name":"IRepository","full":"Shop.IRepository"},"line":22},{"within":"Shop.Uses.Sent","to":{"name":"IRepository","full":"Shop.IRepository"},"call":{"call":{"name":"Send","namespaces":["System"]},"position":0},"line":23},{"within":"Shop.Uses.Direct","to":{"name":"Container","namespaces":["System"]},"line":26},{"within":"Shop.Uses.Direct","to":{"name":"Bus","namespaces":["System"]},"line":26},{"within":"Shop.Uses.Direct","to":{"name":"GetItem","full":"Shop.GetItem"},"call":{"call":{"name":"Send","namespaces":["System"]},"position":0},"line":26},{"within":"Shop.Uses.Direct","to":{"name":"GetItem","full":"Shop.GetItem"},"line":26},{"within":"Shop.Uses.Saved","to":{"name":"Container","namespaces":["System"]},"line":28},{"within":"Shop.Uses.Saved","to":{"name":"Item","full":"Shop.Item"},"line":28},{"within":"Shop.Uses.Saved","to":{"name":"IRepository","full":"Shop.IRepository"},"line":30},{"within":"Shop.Uses.Saved","to":{"name":"Save","full":"Shop.IRepository.Save"},"line":31},{"within":"Shop.Uses.Saved","to":{"name":"Item","full":"Shop.Item"},"call":{"call":{"name":"Save","full":"Shop.IRepository.Save"},"position":0,"receiver":{"call":{"name":"Resolve","namespaces":["System"],"arity":1}}},"line":31},{"within":"Shop.Uses.Saved","to":{"name":"Query","full":"Shop.IRepository.Query"},"line":32},{"within":"Shop.Uses.Service","to":{"name":"IServiceProvider","full":"System.IServiceProvider"},"line":35},{"within":"Shop.Uses.Service","to":{"name":"Bus","namespaces":["System"]},"line":35},{"within":"Shop.Uses.Service","to":{"name":"GetService","full":"System.IServiceProvider.GetService","arity":1},"line":35},{"within":"Shop.Uses.Service","to":{"name":"GetItem","full":"Shop.GetItem"},"line":35}],"strings":[{"within":"Shop.Uses.Saved","value":"a","site":{"argument":{"call":{"name":"Query","full":"Shop.IRepository.Query"},"position":0,"receiver":{"call":{"name":"Resolve","namespaces":["System"],"arity":1}}}},"line":32},{"within":"Shop.Uses.Saved","value":"b","site":{"argument":{"call":{"name":"Run","namespaces":["System"]},"position":0,"receiver":{"call":{"name":"Query","full":"Shop.IRepository.Query"},"strings":[{"position":0,"value":"a"}],"outer":{"call":{"name":"Resolve","namespaces":["System"],"arity":1}}}}},"line":32}]}""");
    }

    /// <summary>The reader changes no file of the project it reads (READ-5).</summary>
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
dotnet test --solution readers/dotnet/Readers.slnx
```

Expected: FAIL. The GTEST-1, GTEST-2 and GTEST-4 tests fail, their expected references to
`Shop.IRepository.Get`, `Shop.IReader.Count`, `Shop.Cached.Load`, `Shop.IRepository.Save` and the
FACT-8 references to `IRepository` and `GetItem` missing; the GTEST-3 test and every existing test
pass.

- [ ] **Step 3: Write the guess**

The file's header names the requirements it now covers, and `WrittenType`'s summary names the
guessed call it now follows to:

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
// One C# file's facts, read from its syntax and its compilation's semantic model (yak-graph spec FACT-1 to
// FACT-4, FACT-7, FACT-8, CS-3, CS-4, CS-6).
=======
// One C# file's facts, read from its syntax and its compilation's semantic model (yak-graph spec FACT-1 to
// FACT-4, FACT-7, FACT-8, CS-3, CS-4, CS-6; csharp-var-from-generic-call spec GUESS-1 to GUESS-4).
>>>>>>> replace
```

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
    /// a <c>var</c> local's <c>new</c> expression's type, a <c>with</c> expression's operand's, followed until a
    /// type is written; nothing for a type parameter or a value with no written type (yak-graph spec FACT-8).
=======
    /// a <c>var</c> local's <c>new</c> expression's type, a <c>with</c> expression's operand's, followed until a
    /// type is written, or a guessable call's guessed type (csharp-var-from-generic-call spec GUESS-4); nothing for
    /// a type parameter or a value with no written type (yak-graph spec FACT-8).
>>>>>>> replace
```

`Use` falls back to the guessed member when nothing binds (GUESS-3):

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
        var symbol = Bound(node);

        if (symbol is null ? !Named(node) : !Names.IsSymbol(symbol))
=======
        var symbol = Bound(node) ?? GuessedMember(node);

        if (symbol is null ? !Named(node) : !Names.IsSymbol(symbol))
>>>>>>> replace
```

`Called` names a call on a guessed value by its member, resolved (GUESS-3's second paragraph,
GUESS-5):

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
                return name is null ? null : Target(name, Bound(invocation));
=======
                return name is null ? null : Target(name, Bound(invocation) ?? GuessedMember(name));
>>>>>>> replace
```

`WrittenType` gives a guessable call's type to FACT-8, directly or through a `var` local it already
follows (GUESS-2, GUESS-4):

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
            case ObjectCreationExpressionSyntax creation:
                return UnresolvedType(creation.Type);
            case IdentifierNameSyntax name:
=======
            case ObjectCreationExpressionSyntax creation:
                return UnresolvedType(creation.Type);
            case InvocationExpressionSyntax invocation:
                return Guessed(invocation) is { } guessed ? Protocol.Target.Resolved(guessed.Name, Names.Full(guessed), guessed.Arity) : null;
            case IdentifierNameSyntax name:
>>>>>>> replace
```

`Compiled` takes its overridden member from `Overridden`, and `Bound`'s one-full-name check moves to
`OneByName`, which `GuessedMember` shares, so neither rule has a second copy:

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
        var overridden = symbol switch
        {
            IMethodSymbol method => (ISymbol?)method.OverriddenMethod,
            IPropertySymbol property => property.OverriddenProperty,
            IEventSymbol @event => @event.OverriddenEvent,
            _ => null,
        };
=======
        var overridden = Overridden(symbol);
>>>>>>> replace
```

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
        var candidates = info.CandidateSymbols.Where(Names.IsSymbol).ToList();

        return candidates.Count > 0 && candidates.Select(Names.Full).Distinct(StringComparer.Ordinal).Count() == 1 ? candidates[0] : null;
    }
=======
        return OneByName([.. info.CandidateSymbols.Where(Names.IsSymbol)]);
    }

    /// <summary>
    /// The first of the symbols, when they are all of one full name, as a method's overloads are; nothing otherwise.
    /// </summary>
    private static ISymbol? OneByName(List<ISymbol> symbols) =>
        symbols.Count > 0 && symbols.Select(Names.Full).Distinct(StringComparer.Ordinal).Count() == 1 ? symbols[0] : null;
>>>>>>> replace
```

The four helpers, before `Relate` (GUESS-1 to GUESS-3, GUESS-6's doc comment):

```csharp edit path=readers/dotnet/CSharp/FileReader.cs
<<<<<<< find
    /// <summary>A relation, noted once.</summary>
=======
    /// <summary>
    /// The type a call's result is guessed to have when the compiler cannot type it
    /// (csharp-var-from-generic-call spec GUESS-1): its one type argument, when no method of the call's name that
    /// takes one type parameter is in sight, as with
    /// <c>services.GetRequiredService&lt;IRepository&gt;()</c> from a package the reader never loads, and that argument
    /// is a class, interface, struct or enum declared in the analyzed code. It is a guess: an unseen method may
    /// return something else, so a type of a package, the runtime, a type parameter, an array or a tuple is never
    /// guessed, and a type the compiler gives the call is never replaced.
    /// </summary>
    private INamedTypeSymbol? Guessed(InvocationExpressionSyntax invocation)
    {
        var name = invocation.Expression switch
        {
            GenericNameSyntax generic => generic,
            MemberAccessExpressionSyntax { Name: GenericNameSyntax generic } => generic,
            MemberBindingExpressionSyntax { Name: GenericNameSyntax generic } => generic,
            _ => null,
        };
        var info = Model(invocation).GetSymbolInfo(invocation);

        if (name?.TypeArgumentList.Arguments is not [{ } argument] || info.Symbol is not null
            || info.CandidateSymbols.Any(candidate => candidate is IMethodSymbol { Arity: 1 })
            || Model(invocation).GetTypeInfo(invocation).Type is not { TypeKind: TypeKind.Error })
        {
            return null;
        }

        return Model(argument).GetTypeInfo(argument).Type is INamedTypeSymbol
            {
                TypeKind: TypeKind.Class or TypeKind.Interface or TypeKind.Struct or TypeKind.Enum, IsTupleType: false,
            } type && type.Locations.Any(location => location.IsInSource)
            ? type
            : null;
    }

    /// <summary>
    /// The type a value is guessed to have (csharp-var-from-generic-call spec GUESS-2): a guessable call's, or a
    /// <c>var</c> local's whose initializer has one, followed through locals.
    /// </summary>
    private INamedTypeSymbol? GuessedType(ExpressionSyntax expression, int depth) =>
        depth == Deepest
            ? null
            : Unwrapped(expression) switch
            {
                InvocationExpressionSyntax invocation => Guessed(invocation),
                IdentifierNameSyntax name when Model(name).GetSymbolInfo(name).Symbol is ILocalSymbol local
                    && local.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax() is VariableDeclaratorSyntax
                    {
                        Parent: VariableDeclarationSyntax { Type.IsVar: true }, Initializer.Value: { } initial,
                    } => GuessedType(initial, depth + 1),
                _ => null,
            };

    /// <summary>
    /// The member a name names on a value whose type is guessed, as the compiler's lookup finds it on that type, an
    /// override standing for what it overrides; nothing when it finds none, or members of more than one full name
    /// (csharp-var-from-generic-call spec GUESS-3).
    /// </summary>
    private ISymbol? GuessedMember(SimpleNameSyntax node)
    {
        var receiver = node.Parent switch
        {
            MemberAccessExpressionSyntax access when access.Name == node => access.Expression,
            MemberBindingExpressionSyntax binding when binding.Name == node =>
                binding.Ancestors().OfType<ConditionalAccessExpressionSyntax>()
                    .FirstOrDefault(access => access.WhenNotNull.Span.Contains(binding.Span))?.Expression,
            _ => null,
        };

        if (receiver is null || GuessedType(receiver, 0) is not { } type)
        {
            return null;
        }

        var found = Model(node).LookupSymbols(node.SpanStart, type, node.Identifier.ValueText).Where(Names.IsSymbol).ToList();
        var overridden = new HashSet<ISymbol>(
            found.Select(Overridden).OfType<ISymbol>().Select(member => member.OriginalDefinition), SymbolEqualityComparer.Default);
        var members = found.Where(member => !overridden.Contains(member.OriginalDefinition)).ToList();

        return OneByName(members);
    }

    /// <summary>The member a method, a property or an event overrides; nothing for any other.</summary>
    private static ISymbol? Overridden(ISymbol symbol) =>
        symbol switch
        {
            IMethodSymbol method => method.OverriddenMethod,
            IPropertySymbol property => property.OverriddenProperty,
            IEventSymbol @event => @event.OverriddenEvent,
            _ => null,
        };

    /// <summary>A relation, noted once.</summary>
>>>>>>> replace
```

The README says the reader guesses, and what limits it (GUESS-6):

```markdown edit path=readers/dotnet/CSharp/README.md
<<<<<<< find
the routes they map, the calls they make, the packages they publish and depend on. It never builds
the project, runs its code or uses the network.
=======
the routes they map, the calls they make, the packages they publish and depend on. It never builds
the project, runs its code or uses the network.

Where the compiler cannot type a value because it comes from a package the reader never loads, the
reader guesses in one case: a call to a generic method it cannot see, with one type argument that is
a type of the analyzed code, as `services.GetRequiredService<IRepository>()`, is taken to return that
type, so the members called on its result link to that type's members. The guess never replaces a
type the compiler knows, and is never made for a package's type, the runtime's, a type parameter, an
array or a tuple.
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
dotnet test --solution readers/dotnet/Readers.slnx
```

Expected: PASS, every reader test, the existing ones unchanged (GTEST-5).

- [ ] **Step 5: Format, check and commit**

```sh
yak stack format
yak stack check
git add readers/dotnet/CSharp/FileReader.cs readers/dotnet/CSharp/README.md readers/dotnet/Tests/CSharpReaderTests.cs
git commit -m "feat(readers): type a value from an unseen generic call"
```

Expected: the format changes nothing, the check reports no problem, and the commit lands on
`feat/csharp-var-from-generic-call`.
