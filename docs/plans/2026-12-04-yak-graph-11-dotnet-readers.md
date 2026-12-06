# yak-graph plan 11: the .NET readers in readers/dotnet: implementation plan

**Goal:** the C# and SQL readers, their protocol library, tests, solution and shared MSBuild files move
from `readers/` to `readers/dotnet/`, so a reader written in another language can sit beside them in a
folder of its own, before any reader's first release.

**Architecture:** a move, with no change to what the readers do: `readers/dotnet/` holds the solution,
`Directory.Build.props`, `Directory.Packages.props`, `Protocol`, `CSharp`, `Sql` and `Tests`, and the build
still leaves the readers under `target/readers/`, where the Rust tests look for them. Everything that names
a reader's folder follows it: the release components (VERS-2), the readers' release guard and packing
scripts, CI's test step, the Rust tests' hint, the npm packages' home pages and CONTRIBUTING, which says how
`readers/` is laid out. This is plan 11, its own pull request stacked on plan 10's; nothing of the stack
merges until the live check passes.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** VERS-2

## Global constraints

- The readers' folder layout is the builder's call (the spec's "Left to the builder"); the owner chose on
  2026-12-04 that the .NET readers move to `readers/dotnet/` in a plan of their own, after plan 10 and
  before any reader is released.
- Each external reader is still released and versioned on its own (VERS-2): its folder is its release
  component, and a commit that changes what it is built from touches its folder too (the readers' guard).
- A reader never runs the project's code, writes inside a checkout, uses the network or starts a program
  (READ-5); the move changes no reader's code.
- Nothing of this item's stacked branches merges until TEST-5 passes on the motivating repositories.

## The decisions this plan makes

1. **One folder per runtime.** `readers/dotnet/` holds every .NET reader and what they share; a reader in
   another language goes in `readers/<language>/` with its own build. The npm packages stay where they are,
   under `npm/readers/`, one per reader, since a package is per reader, not per runtime.
2. **The build output does not move.** `Directory.Build.props` writes to `target/readers/` as before
   (`../../target/readers` from its new folder), so the Rust tests, the packing script and CI find the
   readers where they did.
3. **One task, one commit.** The move and every reference to it go in one commit, so no commit has a
   broken build or a failing guard: the readers' release guard asks a commit that touches the protocol
   library or the npm packages to touch each reader's folder, which the move does. The commit is a
   `refactor`, which release-please does not release.
4. **The files are written whole at their new paths, and the old ones removed with `git rm`.** The plan
   format has no move block; the moved files' content is unchanged but for `Directory.Build.props`'s
   artifacts path, and git records the commit as renames.
5. **`global.json` stays at the repository's root,** where `dotnet` finds it from `readers/dotnet/` as it
   did from `readers/`.
6. **The approved spec and the earlier plans keep the old paths:** they are records of what was decided
   then, and an approved spec's text is not rewritten.

## Review focus

- **A path missed.** Every file that named `readers/CSharp`, `readers/Sql`, `readers/Protocol`,
  `readers/Tests`, `readers/Readers.slnx` or the shared `.props` is changed; the readers' scripts' tests
  pin the components, the guard's shared paths and the CI step, and the readers' tests build the moved
  solution.
- **release-please's components.** Their keys move to `readers/dotnet/CSharp` and `readers/dotnet/Sql`;
  `.release-please-manifest.json` holds no reader yet, so no version is lost. The analyzer's
  `exclude-paths` still leaves out `readers` and `npm/readers`.
- **The pack job.** `node scripts/pack-readers.mjs` builds from the new project paths; the job's guard
  takes the move's one commit, which touches both readers' folders.

### Task 1: Move the .NET readers to readers/dotnet

**Implements:** VERS-2

**Test:** `dotnet test --solution readers/dotnet/Readers.slnx && node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"`

**Files:**
- Create: every file under `readers/dotnet/`, as each stands under `readers/` today
- Delete: `readers/Readers.slnx`, `readers/Directory.Build.props`, `readers/Directory.Packages.props`,
  `readers/Protocol/`, `readers/CSharp/`, `readers/Sql/`, `readers/Tests/`
- Modify: `scripts/lib/readers.mjs`, `scripts/readers.test.mjs`, `scripts/workflow.test.mjs`,
  `scripts/contributing.test.mjs`, `release-please-config.json`, `.github/workflows/ci.yml`,
  `tests/support/store.rs`, `CONTRIBUTING.md`, `npm/readers/csharp/package.json`,
  `npm/readers/sql/package.json`

**Interfaces:**
- Consumes: the readers as plan 10 leaves them.
- Produces: the solution `readers/dotnet/Readers.slnx`; each reader's folder `readers/dotnet/CSharp` and
  `readers/dotnet/Sql` as its release component; `READERS` and `SHARED` in `scripts/lib/readers.mjs`
  naming the new paths; the gate `dotnet test --solution readers/dotnet/Readers.slnx`.

- [ ] **Step 1: Write the failing tests**

The readers' tests at their new paths, and the scripts' tests naming the new folders.

```csharp path=readers/dotnet/Tests/CSharpReaderTests.cs
// The C# reader on made-up projects (yak-graph spec CS-1 to CS-4, FACT-1 to FACT-7, TEST-6).

namespace Yak.Readers.Tests;

#region USINGS

using CSharp;
using System.Linq;
using Xunit;

#endregion

/// <summary>What the C# reader reports of made-up projects.</summary>
public sealed class CSharpReaderTests
{
    /// <summary>A project file of a project that publishes no package, with nothing the reader does not follow.</summary>
    private const string Plain =
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <IsPackable>false</IsPackable>\n  </PropertyGroup>\n</Project>\n";

    /// <summary>Types, nested types, members and a record's positional properties, with the string a constant and a property returning one are declared with (CS-1, FACT-1, FACT-2, FACT-4).</summary>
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

    /// <summary>A use given to a call, as `new GetItem(id)` passed to `Send`, with the call; a name not resolved, with the namespaces its file brings in (FACT-1, FACT-3, CS-3).</summary>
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

    /// <summary>A string given to a call made on another call's result, directly or through a local assigned once (FACT-1).</summary>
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

    /// <summary>Interpolated and concatenated strings as templates, a variable as a value known only at run time, `nameof` as a constant (FACT-4).</summary>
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

    /// <summary>An attribute's strings by position and by name, and the empty template for one given no positional argument (FACT-1, FACT-7).</summary>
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

    /// <summary>An attribute on a field declaration, or a field-like event's, with its strings, within each field it declares (FACT-7).</summary>
    [Fact]
    public void ReportsAnAttributeOnAFieldDeclarationWithinEachFieldItDeclares()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Settings.cs", "namespace Shop;\n\npublic sealed class Settings\n{\n    [Column(\"name\")]\n    public string First, Second;\n\n    [Logged]\n    public event Handler Changed;\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Settings.cs","declarations":[{"kind":"type","name":"Settings","namespace":"Shop","line":3},{"kind":"member","name":"First","within":"Shop.Settings","line":6},{"kind":"member","name":"Second","within":"Shop.Settings","line":6},{"kind":"member","name":"Changed","within":"Shop.Settings","line":9}],"references":[{"within":"Shop.Settings.First","to":{"name":"Column"},"line":5},{"within":"Shop.Settings.Second","to":{"name":"Column"},"line":5},{"within":"Shop.Settings.Changed","to":{"name":"Logged"},"line":8},{"within":"Shop.Settings","to":{"name":"Handler"},"line":9}],"strings":[{"within":"Shop.Settings.First","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0}},"line":5},{"within":"Shop.Settings.Second","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0}},"line":5},{"within":"Shop.Settings.Changed","value":"","site":{"attribute":{"name":{"name":"Logged"},"position":0}},"line":8}]}""");
    }

    /// <summary>A type's relations with their type arguments, resolved or not, and a member's to the interface or base member it implements or overrides (FACT-1, CS-4).</summary>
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

    /// <summary>An explicit implementation of a method, a property and an event, named by its plain name as declared, in its relation and in what is inside it (CS-4).</summary>
    [Fact]
    public void NamesAnExplicitImplementationAndWhatIsInsideItByItsPlainName()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Handlers.cs", "using System;\n\nnamespace Shop;\n\npublic interface IHandler\n{\n    int Handle(int id);\n\n    string Name { get; }\n\n    event EventHandler Changed;\n}\n\npublic sealed class Handler : IHandler, IDisposable\n{\n    int IHandler.Handle(int id) => id;\n\n    string IHandler.Name => \"handler\";\n\n    event EventHandler IHandler.Changed { add { } remove { } }\n\n    void IDisposable.Dispose() { }\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Handlers.cs","declarations":[{"kind":"type","name":"IHandler","namespace":"Shop","line":5},{"kind":"member","name":"Handle","within":"Shop.IHandler","line":7},{"kind":"member","name":"Name","within":"Shop.IHandler","line":9},{"kind":"member","name":"Changed","within":"Shop.IHandler","line":11},{"kind":"type","name":"Handler","namespace":"Shop","line":14},{"kind":"member","name":"Handle","within":"Shop.Handler","line":16},{"kind":"member","name":"Name","within":"Shop.Handler","line":18},{"kind":"member","name":"Changed","within":"Shop.Handler","line":20},{"kind":"member","name":"Dispose","within":"Shop.Handler","line":22}],"references":[{"within":"Shop.IHandler","to":{"name":"EventHandler","full":"System.EventHandler"},"line":11},{"within":"Shop.Handler","to":{"name":"IHandler","full":"Shop.IHandler"},"line":14},{"within":"Shop.Handler","to":{"name":"IDisposable","full":"System.IDisposable"},"line":14},{"within":"Shop.Handler.Handle","to":{"name":"IHandler","full":"Shop.IHandler"},"line":16},{"within":"Shop.Handler.Name","to":{"name":"IHandler","full":"Shop.IHandler"},"line":18},{"within":"Shop.Handler.Changed","to":{"name":"EventHandler","full":"System.EventHandler"},"line":20},{"within":"Shop.Handler.Changed","to":{"name":"IHandler","full":"Shop.IHandler"},"line":20},{"within":"Shop.Handler.Dispose","to":{"name":"IDisposable","full":"System.IDisposable"},"line":22}],"strings":[{"within":"Shop.Handler.Name","value":"handler","site":{"declared":"Name"},"line":18}],"relations":[{"from":"Shop.Handler","to":{"name":"IHandler","full":"Shop.IHandler"}},{"from":"Shop.Handler","to":{"name":"IDisposable","full":"System.IDisposable"}},{"from":"Shop.Handler.Handle","to":{"name":"IHandler.Handle","full":"Shop.IHandler.Handle"}},{"from":"Shop.Handler.Name","to":{"name":"IHandler.Name","full":"Shop.IHandler.Name"}},{"from":"Shop.Handler.Changed","to":{"name":"IHandler.Changed","full":"Shop.IHandler.Changed"}},{"from":"Shop.Handler.Dispose","to":{"name":"IDisposable.Dispose","full":"System.IDisposable.Dispose"}}]}""");
    }

    /// <summary>The SDK's implicit usings, `Using` items, a project reference, central package versions, the package published, the build output left out, and a note for a condition (CS-2, FACT-6).</summary>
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

    /// <summary>A `Using` item's removal of one of the SDK's implicit usings, applied after the SDK adds them (CS-2).</summary>
    [Fact]
    public void RemovesAnImplicitUsingAUsingItemRemoves()
    {
        using var project = new Project(
            ("Shop.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <IsPackable>false</IsPackable>\n    <ImplicitUsings>enable</ImplicitUsings>\n  </PropertyGroup>\n  <ItemGroup>\n    <Using Remove=\"System.Net.Http\" />\n  </ItemGroup>\n</Project>\n"),
            ("Items.cs", "namespace Shop;\n\npublic sealed class Items(Store store);\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Items.cs","declarations":[{"kind":"type","name":"Items","namespace":"Shop","line":3}],"references":[{"within":"Shop.Items","to":{"name":"Store","namespaces":["System","System.Collections.Generic","System.IO","System.Linq","System.Threading","System.Threading.Tasks"]},"line":3}]}""");
    }

    /// <summary>An implicit using a `Using` item in a `Directory.Build.props` file removes, kept, as MSBuild takes that file before the SDK adds it (CS-2).</summary>
    [Fact]
    public void KeepsAnImplicitUsingADirectoryBuildPropsUsingItemRemoves()
    {
        using var project = new Project(
            ("Directory.Build.props", "<Project>\n  <ItemGroup>\n    <Using Remove=\"System.Net.Http\" />\n  </ItemGroup>\n</Project>\n"),
            ("Shop.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <IsPackable>false</IsPackable>\n    <ImplicitUsings>enable</ImplicitUsings>\n  </PropertyGroup>\n</Project>\n"),
            ("Items.cs", "namespace Shop;\n\npublic sealed class Items(Store store);\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Items.cs","declarations":[{"kind":"type","name":"Items","namespace":"Shop","line":3}],"references":[{"within":"Shop.Items","to":{"name":"Store","namespaces":["System","System.Collections.Generic","System.IO","System.Linq","System.Net.Http","System.Threading","System.Threading.Tasks"]},"line":3}]}""");
    }

    /// <summary>A string given by a property declared in a referenced project, as the constant it returns (CS-2, FACT-4).</summary>
    [Fact]
    public void FollowsAPropertyDeclaredInAReferencedProjectToTheStringItReturns()
    {
        using var project = new Project(
            ("src/Api/Api.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <IsPackable>false</IsPackable>\n  </PropertyGroup>\n  <ItemGroup>\n    <ProjectReference Include=\"..\\Shared\\Shared.csproj\" />\n  </ItemGroup>\n</Project>\n"),
            ("src/Api/Endpoints.cs", "using Shop.Shared;\n\nnamespace Shop.Api;\n\npublic static class Endpoints\n{\n    public static void Map(WebApplication app) => app.MapGet(Routes.ById, () => 1);\n}\n"),
            ("src/Shared/Shared.csproj", Plain),
            ("src/Shared/Routes.cs", "namespace Shop.Shared;\n\npublic static class Routes\n{\n    public const string Items = \"api/items\";\n\n    public static string ById => Items + \"/{id}\";\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"src/Api/Endpoints.cs","declarations":[{"kind":"type","name":"Endpoints","namespace":"Shop.Api","line":5},{"kind":"member","name":"Map","within":"Shop.Api.Endpoints","line":7}],"references":[{"within":"Shop.Api.Endpoints.Map","to":{"name":"WebApplication","namespaces":["Shop.Shared"]},"line":7},{"within":"Shop.Api.Endpoints.Map","to":{"name":"Routes","full":"Shop.Shared.Routes"},"line":7},{"within":"Shop.Api.Endpoints.Map","to":{"name":"Routes.ById","full":"Shop.Shared.Routes.ById"},"call":{"call":{"name":"MapGet","namespaces":["Shop.Shared"]},"position":0},"line":7}],"strings":[{"within":"Shop.Api.Endpoints.Map","value":"api/items/{id}","site":{"argument":{"call":{"name":"MapGet","namespaces":["Shop.Shared"]},"position":0}},"line":7}]}""",
            """{"type":"file","path":"src/Shared/Routes.cs","declarations":[{"kind":"type","name":"Routes","namespace":"Shop.Shared","line":3},{"kind":"member","name":"Items","within":"Shop.Shared.Routes","line":5},{"kind":"member","name":"ById","within":"Shop.Shared.Routes","line":7}],"references":[{"within":"Shop.Shared.Routes.ById","to":{"name":"Items","full":"Shop.Shared.Routes.Items"},"line":7}],"strings":[{"within":"Shop.Shared.Routes.Items","value":"api/items","site":{"declared":"Items"},"line":5},{"within":"Shop.Shared.Routes.ById","value":"api/items/{id}","site":{"declared":"ById"},"line":7}]}""");
    }

    /// <summary>A type declared in a project a referenced project references, resolved, as MSBuild compiles against it by default (CS-5).</summary>
    [Fact]
    public void ResolvesATypeOfAProjectReferencedThroughAnotherProject()
    {
        using var project = new Project(
            ("src/Api/Api.csproj", Referencing("..\\Infra\\Infra.csproj")),
            ("src/Api/Orders.cs", "using Shop.App;\n\nnamespace Shop.Api;\n\npublic sealed class Orders(OrderService service);\n"),
            ("src/Infra/Infra.csproj", Referencing("..\\App\\App.csproj")),
            ("src/Infra/Store.cs", "namespace Shop.Infra;\n\npublic sealed class Store;\n"),
            ("src/App/App.csproj", Plain),
            ("src/App/OrderService.cs", "namespace Shop.App;\n\npublic sealed class OrderService;\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"src/Api/Orders.cs","declarations":[{"kind":"type","name":"Orders","namespace":"Shop.Api","line":5}],"references":[{"within":"Shop.Api.Orders","to":{"name":"OrderService","full":"Shop.App.OrderService"},"line":5}]}""",
            """{"type":"file","path":"src/App/OrderService.cs","declarations":[{"kind":"type","name":"OrderService","namespace":"Shop.App","line":3}]}""",
            """{"type":"file","path":"src/Infra/Store.cs","declarations":[{"kind":"type","name":"Store","namespace":"Shop.Infra","line":3}]}""");
    }

    /// <summary>
    /// A member related to the interface member it implements in another project when the signature holds a type
    /// neither project resolves: by name, kind and signature, a generic interface's type arguments put in, an
    /// explicit implementation counting, and a member of another name not matched (CS-6).
    /// </summary>
    [Fact]
    public void RelatesAMemberToTheInterfaceMemberOfAnotherProjectItMatchesWhenTheSignatureHoldsAnUnresolvedType()
    {
        using var project = new Project(
            ("src/Contracts/Contracts.csproj", Plain),
            ("src/Contracts/Ledger.cs", "using System.Threading.Tasks;\nusing Outside.Results;\n\nnamespace Shop.Contracts;\n\npublic interface ILedger\n{\n    Task<Outcome> Post(int amount);\n}\n\npublic interface IRepo<T>\n{\n    Task<Outcome> Save(T item);\n}\n\npublic interface IAudit\n{\n    Outcome Last { get; }\n}\n"),
            ("src/Store/Store.csproj", Referencing("..\\Contracts\\Contracts.csproj")),
            ("src/Store/Ledger.cs", "using System.Threading.Tasks;\nusing Outside.Results;\nusing Shop.Contracts;\n\nnamespace Shop.Store;\n\npublic sealed record Item(int Id);\n\npublic sealed class Ledger : ILedger, IRepo<Item>, IAudit\n{\n    public Task<Outcome> Post(int amount) => null!;\n\n    public Task<Outcome> Record(int amount) => null!;\n\n    public Task<Outcome> Save(Item item) => null!;\n\n    Outcome IAudit.Last => null!;\n}\n"));

        // The file declares a type that implements interfaces, so its message has relations.
        var relations = project.Read(new CSharpReader())
            .Single(message => (string?)message["path"] == "src/Store/Ledger.cs")["relations"]!.ToJsonString();

        Assert.Equal(
            """[{"from":"Shop.Store.Ledger","to":{"name":"ILedger","full":"Shop.Contracts.ILedger"}},{"from":"Shop.Store.Ledger","to":{"name":"IRepo","full":"Shop.Contracts.IRepo","arity":1},"arguments":[{"name":"Item","full":"Shop.Store.Item"}]},{"from":"Shop.Store.Ledger","to":{"name":"IAudit","full":"Shop.Contracts.IAudit"}},{"from":"Shop.Store.Ledger.Post","to":{"name":"ILedger.Post","full":"Shop.Contracts.ILedger.Post"}},{"from":"Shop.Store.Ledger.Save","to":{"name":"IRepo.Save","full":"Shop.Contracts.IRepo.Save"}},{"from":"Shop.Store.Ledger.Last","to":{"name":"IAudit.Last","full":"Shop.Contracts.IAudit.Last"}}]""",
            relations);
    }

    /// <summary>A value given to a call, as `item with { … }`, a reference to its type declared in the project, with the call; one of the framework's types none (FACT-8).</summary>
    [Fact]
    public void ReportsAValueGivenToACallAsAReferenceToItsTypeDeclaredInTheProject()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Orders.cs", "using System.Threading;\nusing System.Threading.Tasks;\n\nnamespace Shop;\n\npublic sealed record PlaceOrder(int Id)\n{\n    public int UserId { get; init; }\n}\n\npublic sealed class Orders\n{\n    public Task Handle(PlaceOrder item, IBus bus, CancellationToken token) => bus.SendAsync(item with { UserId = 1 }, token);\n\n    public Task Name(IBus bus, string name) => bus.SendAsync(name);\n}\n"));

        // The file makes calls, so its message has references, and the Where keeps only the ones that are not null.
        var references = project.Read(new CSharpReader()).Single()["references"]!.AsArray()
            .Where(reference => reference?["call"] is not null)
            .Select(reference => reference!.ToJsonString());

        Assert.Equal(
            ["""{"within":"Shop.Orders.Handle","to":{"name":"PlaceOrder","full":"Shop.PlaceOrder"},"call":{"call":{"name":"SendAsync","namespaces":["System.Threading","System.Threading.Tasks"]},"position":0},"line":13}"""],
            references);
    }

    /// <summary>
    /// A value given to a call whose type is not resolved, a reference to the type written where it is declared: a
    /// parameter's, a `var` local's `new` expression's, through a `with` expression; a type parameter's none (FACT-8).
    /// </summary>
    [Fact]
    public void ReportsAValueOfAnUnresolvedTypeGivenToACallAsAReferenceToTheTypeWrittenWhereItIsDeclared()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Relay.cs", "using Acme.Messages;\n\nnamespace Shop;\n\npublic sealed class Relay(IBus bus)\n{\n    public void Forward(PlaceOrder item) => bus.Send(item with { UserId = 1 });\n\n    public void Create()\n    {\n        var order = new PlaceOrder(1);\n        bus.Send(order);\n    }\n\n    public void Pass<TMessage>(TMessage message) => bus.Send(message);\n}\n"));

        // The file makes calls, so its message has references, and the Where keeps only the ones that are not null.
        var references = project.Read(new CSharpReader()).Single()["references"]!.AsArray()
            .Where(reference => reference?["call"] is not null)
            .Select(reference => reference!.ToJsonString());

        Assert.Equal(
            [
                """{"within":"Shop.Relay.Forward","to":{"name":"PlaceOrder","namespaces":["Acme.Messages"]},"call":{"call":{"name":"Send","namespaces":["Acme.Messages"]},"position":0},"line":7}""",
                """{"within":"Shop.Relay.Create","to":{"name":"PlaceOrder","namespaces":["Acme.Messages"]},"call":{"call":{"name":"Send","namespaces":["Acme.Messages"]},"position":0},"line":12}""",
            ],
            references);
    }

    /// <summary>A file that does not parse, named with the reason, and the rest read (FACT-5).</summary>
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

    /// <summary>The reader changes no file of the project it reads (READ-5).</summary>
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

    /// <summary>A project file of a project that publishes no package and references the projects given.</summary>
    private static string Referencing(params string[] paths) =>
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <IsPackable>false</IsPackable>\n  </PropertyGroup>\n  <ItemGroup>\n"
            + string.Concat(paths.Select(path => $"    <ProjectReference Include=\"{path}\" />\n"))
            + "  </ItemGroup>\n</Project>\n";
}
```

```csharp path=readers/dotnet/Tests/Project.cs
// Made-up projects written for a test, read by a reader, and what it printed, each line checked against the
// protocol's schema (yak-graph spec TEST-6, PROTO-6).

namespace Yak.Readers.Tests;

#region USINGS

using Json.Schema;
using Protocol;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using Xunit;

#endregion

/// <summary>A made-up project in a folder of its own, removed when the test ends.</summary>
internal sealed class Project : IDisposable
{
    #region Static Fields and Constants

    /// <summary>The protocol's schema, from the repository's <c>tests/reader/</c>.</summary>
    private static readonly Lazy<JsonSchema> Schema = new(() => JsonSchema.FromText(File.ReadAllText(SchemaPath())));

    #endregion

    #region Public Constructors

    /// <summary>A project of the files given, each path from the root with its text.</summary>
    /// <param name="files">Each file: its path from the root, and its text.</param>
    public Project(params (string Path, string Text)[] files)
    {
        ArgumentNullException.ThrowIfNull(files);
        Root = Path.Combine(Path.GetTempPath(), "yak-readers-" + Guid.NewGuid().ToString("N"));

        foreach (var (path, text) in files)
        {
            var full = Path.Combine(Root, path);

            // The path is under the root, so it has a folder and GetDirectoryName is not null.
            Directory.CreateDirectory(Path.GetDirectoryName(full)!);
            File.WriteAllText(full, text);
        }

        Files = [.. files.Select(file => file.Path).Order(StringComparer.Ordinal)];
    }

    #endregion

    #region Public Properties

    /// <summary>The project's root.</summary>
    public string Root { get; }

    /// <summary>The paths of its files, from the root, sorted.</summary>
    public IReadOnlyList<string> Files { get; }

    #endregion

    #region Public Methods

    /// <summary>What the reader prints for a <c>read</c> of every file of the project, one message to a line, each checked against the schema.</summary>
    /// <param name="reader">The reader.</param>
    /// <returns>The messages printed.</returns>
    public IReadOnlyList<JsonNode> Read(IReader reader) => Read(reader, Files);

    /// <summary>What the reader prints for a <c>read</c> of the files given, one message to a line, each checked against the schema.</summary>
    /// <param name="reader">The reader.</param>
    /// <param name="files">The paths of the files to read, from the root.</param>
    /// <returns>The messages printed.</returns>
    public IReadOnlyList<JsonNode> Read(IReader reader, IReadOnlyList<string> files)
    {
        ArgumentNullException.ThrowIfNull(reader);

        using var output = new StringWriter();

        reader.Read(Root, files, new Messages(output));

        return Lines(output.ToString());
    }

    /// <summary>Each file under the root, with its bytes and when it was last written.</summary>
    /// <returns>Each file's path, its bytes in base 64, and when it was last written.</returns>
    public IReadOnlyList<(string Path, string Bytes, DateTime Written)> Snapshot() =>
        [.. Directory.EnumerateFiles(Root, "*", SearchOption.AllDirectories)
            .Order(StringComparer.Ordinal)
            .Select(path => (path, Convert.ToBase64String(File.ReadAllBytes(path)), File.GetLastWriteTimeUtc(path)))];

    /// <inheritdoc />
    public void Dispose() => Directory.Delete(Root, recursive: true);

    /// <summary>Each line printed, read as JSON and checked against the protocol's schema.</summary>
    /// <param name="printed">What the reader printed.</param>
    /// <returns>The messages, one to a line.</returns>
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
            // The schema holds every message to be an object, so the line is not JSON's null and Parse is not null.
            messages.Add(JsonNode.Parse(line)!);
        }

        return messages;
    }

    /// <summary>Asserts that the messages are those expected, each written as JSON.</summary>
    /// <param name="messages">The messages printed.</param>
    /// <param name="expected">Each message expected, written as JSON.</param>
    public static void Expect(IReadOnlyList<JsonNode> messages, params string[] expected)
    {
        ArgumentNullException.ThrowIfNull(messages);
        ArgumentNullException.ThrowIfNull(expected);
        // Each line expected is a message, a JSON object, so Parse is not null.
        Assert.Equal(
            expected.Select(line => JsonNode.Parse(line)!.ToJsonString()),
            messages.Select(message => message.ToJsonString()));
    }

    #endregion

    #region Private Methods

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

    #endregion
}
```

```csharp path=readers/dotnet/Tests/SessionTests.cs
// A reader's session with the analyzer, on the SQL reader (yak-graph spec PROTO-1 to PROTO-5).

namespace Yak.Readers.Tests;

#region USINGS

using Protocol;
using Sql;
using System.IO;
using System.Text.Json;
using Xunit;

#endregion

/// <summary>How a reader speaks the protocol.</summary>
public sealed class SessionTests
{
    /// <summary>The reader's <c>hello</c>, each project a <c>read</c> names read, a <c>read</c> with no files failed, and nothing after <c>shutdown</c>.</summary>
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

    /// <summary>A line that is not a message ends the session with exit code 1, a line on standard error and nothing on standard output.</summary>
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

```csharp path=readers/dotnet/Tests/SqlReaderTests.cs
// The SQL reader on made-up database projects (yak-graph spec SQL-1 to SQL-3, FACT-5, TEST-6).

namespace Yak.Readers.Tests;

#region USINGS

using Sql;
using Xunit;

#endregion

/// <summary>What the SQL reader reports of made-up scripts.</summary>
public sealed class SqlReaderTests
{
    /// <summary>Each object a script creates or alters, in <c>dbo</c> when the script names no schema, and each object its body names, by the name it was declared with whatever its brackets and letter case (SQL-2).</summary>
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

    /// <summary>A statement run by a name that is not constant as a string with no value, and one run from a constant with its value (SQL-3).</summary>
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

    /// <summary>A script that does not parse, named with the reason, and the rest read (FACT-5).</summary>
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

    /// <summary>The reader changes no file of the project it reads (READ-5).</summary>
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

```xml path=readers/dotnet/Tests/Tests.csproj
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>Yak.Readers.Tests</AssemblyName>
    <RootNamespace>Yak.Readers.Tests</RootNamespace>
    <IsPackable>false</IsPackable>
    <GenerateDocumentationFile>false</GenerateDocumentationFile>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../CSharp/CSharp.csproj" />
    <ProjectReference Include="../Sql/Sql.csproj" />
    <PackageReference Include="JsonSchema.Net" />
    <PackageReference Include="xunit.v3" />
  </ItemGroup>
</Project>
```

```js edit path=scripts/readers.test.mjs
<<<<<<< find
  }
});

test('the readers are the projects under readers/ that build a reader program, each in its own folder', () => {
  const programs = readdirSync(join(ROOT, 'readers'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => {
      return readdirSync(join(ROOT, 'readers', entry.name))
        .filter((file) => file.endsWith('.csproj'))
        .map((file) => `readers/${entry.name}/${file}`);
    })
    .filter((project) => readFileSync(join(ROOT, project), 'utf8').includes('<AssemblyName>yak-reader-'));

=======
  }
});

test('the readers are the projects under readers/dotnet/ that build a reader program, each in its own folder', () => {
  const programs = readdirSync(join(ROOT, 'readers', 'dotnet'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => {
      return readdirSync(join(ROOT, 'readers', 'dotnet', entry.name))
        .filter((file) => file.endsWith('.csproj'))
        .map((file) => `readers/dotnet/${entry.name}/${file}`);
    })
    .filter((project) => readFileSync(join(ROOT, project), 'utf8').includes('<AssemblyName>yak-reader-'));

>>>>>>> replace
<<<<<<< find

test('a reader is built from its folder, the shared protocol library and settings, and its npm package', () => {
  assert.deepEqual(sources(READERS[0]), [
    'readers/CSharp/',
    'readers/Protocol/',
    'readers/Directory.Build.props',
    'readers/Directory.Packages.props',
    'npm/readers/csharp/',
  ]);
  assert.deepEqual(SHARED.filter((path) => !existsSync(join(ROOT, path))), []);
=======

test('a reader is built from its folder, the shared protocol library and settings, and its npm package', () => {
  assert.deepEqual(sources(READERS[0]), [
    'readers/dotnet/CSharp/',
    'readers/dotnet/Protocol/',
    'readers/dotnet/Directory.Build.props',
    'readers/dotnet/Directory.Packages.props',
    'npm/readers/csharp/',
  ]);
  assert.deepEqual(SHARED.filter((path) => !existsSync(join(ROOT, path))), []);
>>>>>>> replace
<<<<<<< find

test("a commit that changes what a reader is built from without touching the reader's folder is found, for each reader", () => {
  const found = unreleased([
    { files: ['readers/Protocol/Messages.cs'], sha: 'a' },
    { files: ['readers/Protocol/Session.cs', 'readers/CSharp/README.md'], sha: 'b' },
    { files: ['readers/Directory.Packages.props', 'readers/CSharp/CSharp.csproj', 'readers/Sql/Sql.csproj'], sha: 'c' },
    { files: ['npm/readers/sql/package.json'], sha: 'd' },
    { files: ['readers/Tests/SessionTests.cs', 'src/main.rs', 'readers/Readers.slnx'], sha: 'e' },
    { files: ['readers/CSharp/CSharpReader.cs'], sha: 'f' },
  ]);

  assert.deepEqual(found, [
    { assembly: 'yak-reader-csharp', folder: 'readers/CSharp', path: 'readers/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/Sql', path: 'readers/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/Sql', path: 'readers/Protocol/', sha: 'b' },
    { assembly: 'yak-reader-sql', folder: 'readers/Sql', path: 'npm/readers/sql/', sha: 'd' },
  ]);
});

=======

test("a commit that changes what a reader is built from without touching the reader's folder is found, for each reader", () => {
  const found = unreleased([
    { files: ['readers/dotnet/Protocol/Messages.cs'], sha: 'a' },
    { files: ['readers/dotnet/Protocol/Session.cs', 'readers/dotnet/CSharp/README.md'], sha: 'b' },
    { files: ['readers/dotnet/Directory.Packages.props', 'readers/dotnet/CSharp/CSharp.csproj', 'readers/dotnet/Sql/Sql.csproj'], sha: 'c' },
    { files: ['npm/readers/sql/package.json'], sha: 'd' },
    { files: ['readers/dotnet/Tests/SessionTests.cs', 'src/main.rs', 'readers/dotnet/Readers.slnx'], sha: 'e' },
    { files: ['readers/dotnet/CSharp/CSharpReader.cs'], sha: 'f' },
  ]);

  assert.deepEqual(found, [
    { assembly: 'yak-reader-csharp', folder: 'readers/dotnet/CSharp', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'a' },
    { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'readers/dotnet/Protocol/', sha: 'b' },
    { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', path: 'npm/readers/sql/', sha: 'd' },
  ]);
});

>>>>>>> replace
```

```js edit path=scripts/workflow.test.mjs
<<<<<<< find
test("every target builds and tests the readers, with the .NET SDK, before the Rust tests (yak-graph spec TEST-4, AMD-2)", () => {
  const target = job('target');
  const sdk = target.indexOf('uses: actions/setup-dotnet@');
  const readers = target.indexOf('run: dotnet test --solution readers/Readers.slnx');
  const cargo = target.indexOf('run: cargo test --release --locked');

  assert.equal(count('run: dotnet test --solution readers/Readers.slnx'), 1);
  assert.ok(sdk >= 0, 'the .NET SDK is set up in the target job');
  assert.ok(sdk < readers, 'the .NET SDK is set up before the readers are tested');
  assert.ok(readers < cargo, 'the readers are tested before the Rust tests');
=======
test("every target builds and tests the readers, with the .NET SDK, before the Rust tests (yak-graph spec TEST-4, AMD-2)", () => {
  const target = job('target');
  const sdk = target.indexOf('uses: actions/setup-dotnet@');
  const readers = target.indexOf('run: dotnet test --solution readers/dotnet/Readers.slnx');
  const cargo = target.indexOf('run: cargo test --release --locked');

  assert.equal(count('run: dotnet test --solution readers/dotnet/Readers.slnx'), 1);
  assert.ok(sdk >= 0, 'the .NET SDK is set up in the target job');
  assert.ok(sdk < readers, 'the .NET SDK is set up before the readers are tested');
  assert.ok(readers < cargo, 'the readers are tested before the Rust tests');
>>>>>>> replace
```

```js edit path=scripts/contributing.test.mjs
<<<<<<< find

test('the gates build and test the readers before the Rust tests, and the toolchain names the .NET SDK (yak-graph spec AMD-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');
  const readers = text.indexOf('dotnet test --solution readers/Readers.slnx\n');

  assert.ok(text.includes('- The .NET 10 SDK or later, for the C# and SQL readers in `readers/`.'));
  assert.ok(readers > 0);
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});
=======

test('the gates build and test the readers before the Rust tests, and the toolchain names the .NET SDK (yak-graph spec AMD-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');
  const readers = text.indexOf('dotnet test --solution readers/dotnet/Readers.slnx\n');

  assert.ok(text.includes('- The .NET 10 SDK or later, for the C# and SQL readers in `readers/dotnet/`.'));
  assert.ok(readers > 0);
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
dotnet test --solution readers/dotnet/Readers.slnx && node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

Expected: it fails: the tests' project references `../CSharp/CSharp.csproj` and `../Sql/Sql.csproj`, which
are not yet under `readers/dotnet/`.

- [ ] **Step 3: Write the code**

The readers, the protocol library, the solution and the shared MSBuild files at their new paths:

```xml path=readers/dotnet/CSharp/CSharp.csproj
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

```csharp path=readers/dotnet/CSharp/CSharpProject.cs
// A C# project's files read as XML text, never evaluated: its properties, global usings, project and package
// references, and what it does that the reader does not follow (yak-graph spec CS-1, CS-2, FACT-6).

namespace Yak.Readers.CSharp;

#region USINGS

using Protocol;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Xml.Linq;

#endregion

/// <summary>
/// One C# project, from its <c>.csproj</c> and the <c>Directory.Build.props</c> and
/// <c>Directory.Packages.props</c> files above it, as an SDK-style project builds it by default.
/// </summary>
internal sealed class CSharpProject
{
    #region Static Fields and Constants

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

    #endregion

    #region Public Constructors

    /// <summary>A project with no project file: the C# files under no <c>.csproj</c>.</summary>
    public CSharpProject() => Name = "loose";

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
            // The Where above keeps only the items with an Include, so the attribute is not null here.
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

        foreach (var item in above.SelectMany(settingsFile => settingsFile.Items("Using")))
        {
            ApplyUsing(item);
        }

        // MSBuild imports the Directory.Build.props files before the SDK adds its implicit usings, and the project
        // file after, so only a Using item in the project file can remove one. They are listed first, as the SDK's.
        if (implicitUsings)
        {
            var sdk = file.Root.Attribute("Sdk")?.Value ?? string.Empty;
            var defaults = sdk.StartsWith("Microsoft.NET.Sdk.Web", StringComparison.OrdinalIgnoreCase)
                ? PlainUsings.Concat(WebUsings)
                : PlainUsings;

            Usings.InsertRange(0, defaults.Select(name => new GlobalUsing(name, null, false)));
        }

        foreach (var item in file.Items("Using"))
        {
            ApplyUsing(item);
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

    #endregion

    #region Public Properties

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

    #endregion

    #region Private Methods

    /// <summary>The last value a file gives a property, if it gives one.</summary>
    private static string? Last(MsBuildFile file, string name) => file.Properties(name).LastOrDefault()?.Value.Trim();

    /// <summary>A <c>Using</c> item applied to the usings so far: the one it includes added, or the one it removes taken out.</summary>
    private void ApplyUsing(XElement item)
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

    /// <summary>A <c>Using</c> item as a global using.</summary>
    private static GlobalUsing Using(string include, XElement item) =>
        new(
            include.Trim(),
            item.Attribute("Alias")?.Value.Trim(),
            string.Equals(item.Attribute("Static")?.Value.Trim(), "true", StringComparison.OrdinalIgnoreCase));

    #endregion
}
```

```csharp path=readers/dotnet/CSharp/CSharpReader.cs
// The C# reader: one compilation per C# project, built from its source files alone, and each file's facts
// (yak-graph spec CS-1 to CS-5).

namespace Yak.Readers.CSharp;

#region USINGS

using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Protocol;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

#endregion

/// <summary>Reads C# projects with Roslyn, source-only (yak-graph spec CS-1).</summary>
internal sealed class CSharpReader : IReader
{
    #region Static Fields and Constants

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

    #endregion

    #region Public Properties

    /// <inheritdoc />
    public string Name => "csharp";

    /// <inheritdoc />
    public string Version { get; } = Session.VersionOf(typeof(CSharpReader));

    /// <inheritdoc />
    public IReadOnlyList<string> Extensions { get; } = [".cs", ".csproj", ".props"];

    #endregion

    #region Public Methods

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
                // The loop takes only the projects with a project file, so File is not null here.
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

    #endregion

    #region Private Methods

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
                // The Where above keeps only the directives with a name, so Name is not null here.
                .Select(directive => Unqualified(directive.Name!.ToString())))
            .Distinct(StringComparer.Ordinal)];

    /// <summary>The namespaces a file brings in: its own using directives, then the project's global ones (yak-graph spec CS-3).</summary>
    private static List<string> Brought(SyntaxTree tree, List<string> globals) =>
        [.. tree.GetCompilationUnitRoot()
            .DescendantNodes(node => node is Microsoft.CodeAnalysis.CSharp.Syntax.CompilationUnitSyntax
                or Microsoft.CodeAnalysis.CSharp.Syntax.BaseNamespaceDeclarationSyntax)
            .OfType<Microsoft.CodeAnalysis.CSharp.Syntax.UsingDirectiveSyntax>()
            .Where(directive => directive.Alias is null && directive.StaticKeyword.IsKind(SyntaxKind.None) && directive.Name is not null)
            // The Where above keeps only the directives with a name, so Name is not null here.
            .Select(directive => Unqualified(directive.Name!.ToString()))
            .Concat(globals)
            .Distinct(StringComparer.Ordinal)];

    /// <summary>A namespace's name without <c>global::</c>.</summary>
    private static string Unqualified(string name) => name.StartsWith("global::", StringComparison.Ordinal) ? name[8..] : name;

    #endregion

    #region Class Nested Types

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

            // A project reference adds the referenced project's declarations, and those of each project it
            // references in turn, each once, as MSBuild does by default (yak-graph spec CS-2, CS-5).
            foreach (var other in Referenced(project).Where(other => !building.Contains(other)))
            {
                references.Add(Of(other).ToMetadataReference());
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

        /// <summary>
        /// The projects a project references, and each one those reference in turn, each once, nearest first; not
        /// the project itself, when a cycle of references comes back to it (yak-graph spec CS-5).
        /// </summary>
        private List<CSharpProject> Referenced(CSharpProject project)
        {
            var found = new List<CSharpProject>();
            var visited = new HashSet<CSharpProject> { project };
            var next = new Queue<CSharpProject>([project]);

            while (next.TryDequeue(out var from))
            {
                foreach (var (_, path) in from.References)
                {
                    if (projects.FirstOrDefault(other => other.File?.Path == path) is { } other && visited.Add(other))
                    {
                        found.Add(other);
                        next.Enqueue(other);
                    }
                }
            }

            return found;
        }
    }

    #endregion
}
```

```csharp path=readers/dotnet/CSharp/FileReader.cs
// One C# file's facts, read from its syntax and its compilation's semantic model (yak-graph spec FACT-1 to
// FACT-4, FACT-7, FACT-8, CS-3, CS-4, CS-6).

namespace Yak.Readers.CSharp;

#region USINGS

using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Protocol;
using System;
using System.Collections.Generic;
using System.Linq;

#endregion

/// <summary>Walks one C# file and adds its facts.</summary>
/// <param name="compilation">The file's project's compilation.</param>
/// <param name="model">The file's semantic model.</param>
/// <param name="namespaces">The namespaces the file brings in, for each name it uses that cannot be resolved.</param>
/// <param name="file">The file's facts.</param>
internal sealed class FileReader(CSharpCompilation compilation, SemanticModel model, IReadOnlyList<string> namespaces, FileFacts file)
    : CSharpSyntaxWalker
{
    #region Static Fields and Constants

    /// <summary>How many steps of a chain of calls, or of constants built from constants, are followed.</summary>
    private const int Deepest = 16;

    #endregion

    #region Private Fields

    /// <summary>The members the file declares, by full name, so a method's overloads are one symbol.</summary>
    private readonly HashSet<string> declared = new(StringComparer.Ordinal);

    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line)> seen = [];

    /// <summary>The values given to calls already noted, so a value given twice on one line to one call's argument is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line, string Call, Position Position)> given = [];

    /// <summary>The relations already noted.</summary>
    private readonly HashSet<(string From, string? Full, string Name)> related = [];

    #endregion

    #region Public Methods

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

        // A value given to a call, as a reference to its type, with the call (yak-graph spec FACT-8).
        if (node.Parent is ArgumentListSyntax { Parent: InvocationExpressionSyntax invocation } arguments
            && Called(invocation) is { } called && ValueType(node.Expression) is { } type)
        {
            var within = Within(node);
            var position = Position(node, arguments);
            var line = Line(node);

            if (given.Add((within, type.Name, type.Full, line, called.Name, position)))
            {
                file.References.Add(new Reference(within, type, new Argument(called, position, Receiver(invocation)), line));
            }
        }

        base.VisitArgument(node);
    }

    /// <inheritdoc />
    public override void VisitAttribute(AttributeSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var name = Target(node.Name, model.GetTypeInfo(node).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } type ? type : null);
        var withins = Withins(node);
        var arguments = node.ArgumentList?.Arguments ?? [];
        var index = 0;

        foreach (var argument in arguments)
        {
            Position position = argument.NameEquals is { } equals ? Protocol.Position.Named(equals.Name.Identifier.ValueText)
                : argument.NameColon is { } colon ? Protocol.Position.Named(colon.Name.Identifier.ValueText)
                : Protocol.Position.At(index++);

            if (StringValue(argument.Expression, 0) is { } value)
            {
                foreach (var within in withins)
                {
                    file.Strings.Add(new StringUse(within, value, new AttributeSite(name, position), Line(argument)));
                }
            }
        }

        // An attribute given no positional argument gives the empty template (yak-graph spec FACT-7).
        if (index == 0)
        {
            foreach (var within in withins)
            {
                file.Strings.Add(new StringUse(within, new Constant(string.Empty), new AttributeSite(name, Protocol.Position.At(0)), Line(node)));
            }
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

    #endregion

    #region Private Methods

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

    /// <summary>
    /// The members a member implements or overrides: an interface's, or a base type's, as the compiler says; and
    /// the interface members it matches where the compiler found no implementation (yak-graph spec CS-6).
    /// </summary>
    private IEnumerable<ISymbol> Implemented(ISymbol symbol) => Compiled(symbol).Concat(Matched(symbol));

    /// <summary>The members a member implements or overrides, as the compiler says: an interface's, or a base type's.</summary>
    private static IEnumerable<ISymbol> Compiled(ISymbol symbol)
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

    /// <summary>
    /// The interface members of a member's type that the compiler found no implementation for and whose signature
    /// holds a type the reader cannot resolve, that the member matches: of its name and kind, with its signature
    /// once the interface's type arguments are put in, compared as written; for an explicit implementation, only
    /// those of the interface it names (yak-graph spec CS-6).
    /// </summary>
    private IEnumerable<ISymbol> Matched(ISymbol symbol)
    {
        var specifier = symbol.DeclaringSyntaxReferences
            .Select(reference => reference.GetSyntax() switch
            {
                MethodDeclarationSyntax method => method.ExplicitInterfaceSpecifier,
                BasePropertyDeclarationSyntax property => property.ExplicitInterfaceSpecifier,
                _ => null,
            })
            .FirstOrDefault(found => found is not null);
        var named = specifier is null ? null : Model(specifier).GetSymbolInfo(specifier.Name).Symbol;

        // An explicit implementation's name is qualified by its interface; the interface member has the plain name.
        var name = symbol.Name[(symbol.Name.LastIndexOf('.') + 1)..];

        if (Signature(symbol) is not { } signature)
        {
            yield break;
        }

        foreach (var @interface in symbol.ContainingType.AllInterfaces)
        {
            if (specifier is not null && !SymbolEqualityComparer.Default.Equals(named, @interface))
            {
                continue;
            }

            foreach (var member in @interface.GetMembers(name))
            {
                if (symbol.ContainingType.FindImplementationForInterfaceMember(member) is null
                    && Signature(member) is { } wanted && wanted.Types.Any(HoldsUnresolved) && Alike(signature, wanted))
                {
                    yield return member;
                }
            }
        }
    }

    /// <summary>
    /// A member's signature, as an interface member is matched by (yak-graph spec CS-6): its kind, its number of
    /// type parameters, each parameter's modifier, and its parameter types then its return type; nothing for a
    /// member that is not a method, a property, an indexer or an event.
    /// </summary>
    private static (string Kind, int Arity, List<RefKind> Modifiers, List<ITypeSymbol> Types)? Signature(ISymbol symbol) =>
        symbol switch
        {
            IMethodSymbol { MethodKind: MethodKind.Ordinary or MethodKind.ExplicitInterfaceImplementation } method =>
                ("method", method.Arity, [.. method.Parameters.Select(parameter => parameter.RefKind)],
                    [.. method.Parameters.Select(parameter => parameter.Type), method.ReturnType]),
            IPropertySymbol property => (property.IsIndexer ? "indexer" : "property", 0, [.. property.Parameters.Select(parameter => parameter.RefKind)],
                [.. property.Parameters.Select(parameter => parameter.Type), property.Type]),
            IEventSymbol @event => ("event", 0, [], [@event.Type]),
            _ => null,
        };

    /// <summary>Whether two signatures are alike: the same kind, type parameters, modifiers and types as written.</summary>
    private static bool Alike(
        (string Kind, int Arity, List<RefKind> Modifiers, List<ITypeSymbol> Types) member,
        (string Kind, int Arity, List<RefKind> Modifiers, List<ITypeSymbol> Types) wanted) =>
        member.Kind == wanted.Kind && member.Arity == wanted.Arity && member.Modifiers.SequenceEqual(wanted.Modifiers)
            && member.Types.Select(AsWritten).SequenceEqual(wanted.Types.Select(AsWritten), StringComparer.Ordinal);

    /// <summary>Whether a type is one the reader cannot resolve, or is built from one, as <c>Task&lt;Outcome&gt;</c>.</summary>
    private static bool HoldsUnresolved(ITypeSymbol type) =>
        type switch
        {
            { TypeKind: TypeKind.Error } => true,
            IArrayTypeSymbol array => HoldsUnresolved(array.ElementType),
            IPointerTypeSymbol pointer => HoldsUnresolved(pointer.PointedAtType),
            INamedTypeSymbol named => named.TypeArguments.Any(HoldsUnresolved),
            _ => false,
        };

    /// <summary>
    /// A type as a signature is compared by (yak-graph spec CS-6): a resolved type by its full name, an unresolved
    /// one by its written name without a namespace, each with its type arguments; a method's type parameter by its
    /// position, a type's by its name.
    /// </summary>
    private static string AsWritten(ITypeSymbol type) =>
        type switch
        {
            INamedTypeSymbol { TypeKind: TypeKind.Error } unresolved => unresolved.Name + Arguments(unresolved),
            IArrayTypeSymbol array => $"{AsWritten(array.ElementType)}[{new string(',', array.Rank - 1)}]",
            IPointerTypeSymbol pointer => $"{AsWritten(pointer.PointedAtType)}*",
            ITypeParameterSymbol { TypeParameterKind: TypeParameterKind.Method } parameter => $"!!{parameter.Ordinal}",
            ITypeParameterSymbol parameter => $"!{parameter.Name}",
            INamedTypeSymbol named => Names.Full(named) + Arguments(named),
            _ => type.ToDisplayString(),
        };

    /// <summary>A generic type's type arguments as a signature is compared by, or nothing for a type with none.</summary>
    private static string Arguments(INamedTypeSymbol type) =>
        type.TypeArguments.Length == 0 ? string.Empty : $"<{string.Join(",", type.TypeArguments.Select(AsWritten))}>";

    /// <summary>
    /// The type of a value given to a call, as a reference names it (yak-graph spec FACT-8): a type the reader's
    /// projects declare, by its full name; one not resolved, as written where the value is declared; nothing for a
    /// type's name, an object created by a type written there (its name's own use is the reference), a type
    /// parameter, or a type of the framework or a package that resolves.
    /// </summary>
    private Target? ValueType(ExpressionSyntax expression)
    {
        var value = Unwrapped(expression);

        if (value is ObjectCreationExpressionSyntax || Bound(value) is ITypeSymbol or INamespaceSymbol or IAliasSymbol)
        {
            return null;
        }

        return Model(value).GetTypeInfo(value).Type switch
        {
            { TypeKind: TypeKind.Error } => WrittenType(value, 0),
            INamedTypeSymbol { IsAnonymousType: false } named when named.Locations.Any(location => location.IsInSource) =>
                Protocol.Target.Resolved(named.Name, Names.Full(named), named.Arity),
            _ => null,
        };
    }

    /// <summary>
    /// The type written where a value of a type not resolved is declared: a parameter's or a local's declared type,
    /// a <c>var</c> local's <c>new</c> expression's type, a <c>with</c> expression's operand's, followed until a
    /// type is written; nothing for a type parameter or a value with no written type (yak-graph spec FACT-8).
    /// </summary>
    private Target? WrittenType(ExpressionSyntax expression, int depth)
    {
        if (depth == Deepest)
        {
            return null;
        }

        switch (Unwrapped(expression))
        {
            case WithExpressionSyntax with:
                return WrittenType(with.Expression, depth + 1);
            case ObjectCreationExpressionSyntax creation:
                return UnresolvedType(creation.Type);
            case IdentifierNameSyntax name:
                var declaration = Model(name).GetSymbolInfo(name).Symbol switch
                {
                    { } symbol when symbol is IParameterSymbol or ILocalSymbol => symbol.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax(),
                    _ => null,
                };

                return declaration switch
                {
                    ParameterSyntax { Type: { } type } => UnresolvedType(type),
                    VariableDeclaratorSyntax { Parent: VariableDeclarationSyntax { Type.IsVar: true } } declarator =>
                        declarator.Initializer?.Value is { } initial ? WrittenType(initial, depth + 1) : null,
                    VariableDeclaratorSyntax { Parent: VariableDeclarationSyntax { Type: { } type } } => UnresolvedType(type),
                    ForEachStatementSyntax { Type.IsVar: false } loop => UnresolvedType(loop.Type),
                    _ => null,
                };
            default:
                return null;
        }
    }

    /// <summary>A written type the reader cannot resolve, as a use names it; nothing for a type parameter or one that resolves.</summary>
    private Target? UnresolvedType(TypeSyntax type) =>
        Model(type).GetTypeInfo(type).Type is { TypeKind: TypeKind.Error } ? Target(type, null) : null;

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
        var line = Line(node);

        foreach (var within in Withins(node))
        {
            if (seen.Add((within, target.Name, target.Full, line)))
            {
                file.References.Add(new Reference(within, target, Argument(node), line));
            }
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

        // A global statement is always in a compilation unit, so its Parent is not null.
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

    /// <summary>
    /// The full names of the symbols a node is in: for a node in a field declaration's attributes, each field
    /// it declares; else the one <see cref="Within" /> names.
    /// </summary>
    private List<string?> Withins(SyntaxNode node) =>
        node.FirstAncestorOrSelf<AttributeListSyntax>()?.Parent is BaseFieldDeclarationSyntax field
            ? [.. field.Declaration.Variables.Select(variable => Within(variable))]
            : [Within(node)];

    /// <summary>The type a record declares, if the model knows it.</summary>
    private INamedTypeSymbol? Declared(RecordDeclarationSyntax node) => model.GetDeclaredSymbol(node);

    /// <summary>
    /// The semantic model of the tree a node is in: the file's, or another file's of the compilation or of a
    /// project it references, as a property's declaration.
    /// </summary>
    private SemanticModel Model(SyntaxNode node) =>
        node.SyntaxTree == model.SyntaxTree ? model : (Owner(compilation, node.SyntaxTree) ?? compilation).GetSemanticModel(node.SyntaxTree);

    /// <summary>The compilation a tree is in: this one, or one it references as a project, as for a property declared in a referenced project.</summary>
    private static Compilation? Owner(Compilation within, SyntaxTree tree) =>
        within.ContainsSyntaxTree(tree) ? within
            : within.References.OfType<CompilationReference>()
                .Select(reference => Owner(reference.Compilation, tree))
                .FirstOrDefault(owner => owner is not null);

    /// <summary>A node's line, from 1.</summary>
    private static int Line(SyntaxNode node) => node.GetLocation().GetLineSpan().StartLinePosition.Line + 1;

    /// <summary>A token's line, from 1.</summary>
    private static int Line(SyntaxToken token) => token.GetLocation().GetLineSpan().StartLinePosition.Line + 1;

    #endregion
}
```

```csharp path=readers/dotnet/CSharp/Folders.cs
// Folders and paths from a project's root, as the C# reader finds a project's files (yak-graph spec CS-2).

namespace Yak.Readers.CSharp;

#region USINGS

using System;
using System.Collections.Generic;

#endregion

/// <summary>Folders and paths from a project's root, with <c>/</c> between folders.</summary>
internal static class Folders
{
    /// <summary>The folder a path is in: empty for a file at the root.</summary>
    /// <param name="path">The path.</param>
    /// <returns>The folder it is in.</returns>
    public static string Of(string path)
    {
        var slash = path.LastIndexOf('/');

        return slash < 0 ? string.Empty : path[..slash];
    }

    /// <summary>A folder, then each folder above it, the root last.</summary>
    /// <param name="folder">The folder.</param>
    /// <returns>It and each folder above it.</returns>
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
    /// <param name="below">The path, from the project's folder.</param>
    /// <returns>Whether it is in the build output.</returns>
    public static bool Built(string below) =>
        below.Split('/')[0].ToUpperInvariant() is "BIN" or "OBJ";

    /// <summary>A path's file name.</summary>
    /// <param name="path">The path.</param>
    /// <returns>Its file name.</returns>
    public static string Name(string path) => path[(path.LastIndexOf('/') + 1)..];

    /// <summary>Whether a path is in a folder or below it; every path is in the root's.</summary>
    /// <param name="folder">The folder.</param>
    /// <param name="path">The path.</param>
    /// <returns>Whether the folder holds the path.</returns>
    public static bool Holds(string folder, string path) =>
        folder.Length == 0 || path.StartsWith(folder + "/", StringComparison.Ordinal);

    /// <summary>A path's part after a folder that holds it.</summary>
    /// <param name="folder">The folder, which holds the path.</param>
    /// <param name="path">The path.</param>
    /// <returns>The path from the folder.</returns>
    public static string Below(string folder, string path) => folder.Length == 0 ? path : path[(folder.Length + 1)..];

    /// <summary>
    /// The path a project file's reference leads to, from the root, with <c>..</c> and <c>.</c> worked out
    /// and <c>\</c> read as <c>/</c>; or nothing when it leads out of the root.
    /// </summary>
    /// <param name="folder">The project file's folder.</param>
    /// <param name="relative">The reference as the project file writes it.</param>
    /// <returns>The path it leads to, or <c>null</c> when it leads out of the root.</returns>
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
```

```csharp path=readers/dotnet/CSharp/GlobalUsing.cs
// A global using a C# project's files or its SDK add (yak-graph spec CS-2, CS-3).

namespace Yak.Readers.CSharp;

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

```csharp path=readers/dotnet/CSharp/MsBuildFile.cs
// An MSBuild file of a C# project, a .csproj or a .props, read as XML text and never evaluated (yak-graph spec
// CS-1, CS-2, FACT-6).

namespace Yak.Readers.CSharp;

#region USINGS

using Protocol;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Xml;
using System.Xml.Linq;

#endregion

/// <summary>An MSBuild file read as text: a <c>.csproj</c> or a <c>.props</c>.</summary>
/// <param name="Path">Its path from the project's root, with <c>/</c> between folders.</param>
/// <param name="Root">Its root element.</param>
internal sealed record MsBuildFile(string Path, XElement Root)
{
    #region Public Properties

    /// <summary>The folder it is in, from the project's root: empty for the root itself.</summary>
    public string Folder => Folders.Of(Path);

    #endregion

    #region Public Methods

    /// <summary>Reads a file, or says why it could not (yak-graph spec FACT-5).</summary>
    /// <param name="root">The project's root, an absolute path.</param>
    /// <param name="path">The file's path from the root.</param>
    /// <param name="messages">Where the reason goes when it cannot be read.</param>
    /// <returns>The file, or <c>null</c> when it cannot be read.</returns>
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

    /// <summary>An element's line, from 1.</summary>
    /// <param name="element">The element.</param>
    /// <returns>Its line, or 1 when it has none.</returns>
    public static int Line(XElement element) => element is IXmlLineInfo info && info.HasLineInfo() ? info.LineNumber : 1;

    /// <summary>The values a property is set to, in the order the file sets them.</summary>
    /// <param name="name">The property's name.</param>
    /// <returns>Each element that sets it.</returns>
    public IEnumerable<XElement> Properties(string name) =>
        Root.Elements().Where(group => group.Name.LocalName == "PropertyGroup")
            .Elements().Where(property => property.Name.LocalName == name);

    /// <summary>The items of a kind, in the order the file gives them.</summary>
    /// <param name="kind">The items' kind, as <c>PackageReference</c>.</param>
    /// <returns>Each item of the kind.</returns>
    public IEnumerable<XElement> Items(string kind) =>
        Root.Elements().Where(group => group.Name.LocalName == "ItemGroup")
            .Elements().Where(item => item.Name.LocalName == kind);

    /// <summary>What the file does that the reader does not follow, each said once (yak-graph spec CS-2).</summary>
    /// <returns>Each thing not followed, as the note says it.</returns>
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

    #endregion
}
```

```csharp path=readers/dotnet/CSharp/Names.cs
// How the C# reader's facts name a symbol: its full name, its namespace, and whether a use of it is a fact
// (yak-graph spec FACT-3).

namespace Yak.Readers.CSharp;

#region USINGS

using Microsoft.CodeAnalysis;
using System;

#endregion

/// <summary>How the facts name a symbol.</summary>
internal static class Names
{
    #region Public Methods

    /// <summary>
    /// A symbol's full name: its namespace, or the full name of the type it is declared in, then its simple
    /// name, joined by <c>.</c>; a constructor is its type, a property's accessor its property, and an explicit
    /// implementation its plain name, as declared.
    /// </summary>
    /// <param name="symbol">The symbol.</param>
    /// <returns>Its full name.</returns>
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

        // An explicit implementation's name is qualified by its interface, as System.IDisposable.Dispose; the
        // file declares it by its plain name, the part after the last dot.
        var plain = symbol.Name[(symbol.Name.LastIndexOf('.') + 1)..];

        return symbol.ContainingType is { } owner ? $"{Full(owner)}.{plain}" : plain;
    }

    /// <summary>A type's namespace, or nothing for the global namespace.</summary>
    /// <param name="symbol">The type.</param>
    /// <returns>Its namespace, or <c>null</c> for the global namespace.</returns>
    public static string? Namespace(ISymbol symbol)
    {
        ArgumentNullException.ThrowIfNull(symbol);

        return symbol.ContainingNamespace is { IsGlobalNamespace: false } name ? name.ToDisplayString() : null;
    }

    /// <summary>Whether a symbol is one a use is a fact of: a type or a type's member, not a variable, a parameter or a namespace.</summary>
    /// <param name="symbol">The symbol.</param>
    /// <returns>Whether a use of it is a fact.</returns>
    public static bool IsSymbol(ISymbol symbol) =>
        Normal(symbol) is INamedTypeSymbol { TypeKind: not TypeKind.Error } or IMethodSymbol { MethodKind: not MethodKind.LocalFunction and not MethodKind.AnonymousFunction }
            or IPropertySymbol or IFieldSymbol or IEventSymbol;

    #endregion

    #region Private Methods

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

    #endregion
}
```

```csharp path=readers/dotnet/CSharp/Program.cs
// The C# reader's program: one session with the analyzer on standard input and output.

namespace Yak.Readers.CSharp;

#region USINGS

using Protocol;

#endregion

/// <summary>Starts the C# reader.</summary>
internal static class Program
{
    /// <summary>Runs one session, and exits with its code.</summary>
    private static int Main() => Session.Run(new CSharpReader());
}
```

````markdown path=readers/dotnet/CSharp/README.md
# yak-reader-csharp

yak-analyzer's reader of C#: it reads `.cs` files and the MSBuild project files beside them
(`.csproj`, `.props`), from their source alone, and hands yak-analyzer what they declare and use:
the routes they map, the calls they make, the packages they publish and depend on. It never builds
the project, runs its code or uses the network.

yak-analyzer starts it as a program of its own, which speaks the reader protocol on its standard
input and output. The package holds a framework-dependent build that runs on the .NET 10 runtime, or
a later one, on any platform:

```sh
dotnet node_modules/@dabay6/yak-reader-csharp/reader/yak-reader-csharp.dll
```

A store's hand-off file names that command in the reader's entry; yakshaver writes it.

The reader is released on its own, apart from yak-analyzer, from
[`readers/dotnet/CSharp`](https://github.com/dabay6/yak-analyzer/tree/main/readers/dotnet/CSharp) in the
yak-analyzer repository. A change to the protocol library or the readers' shared settings that
changes what this reader does is noted here, so that it is released.
````

```xml path=readers/dotnet/Directory.Build.props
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
    <ArtifactsPath>$(MSBuildThisFileDirectory)../../target/readers</ArtifactsPath>
  </PropertyGroup>
</Project>
```

```xml path=readers/dotnet/Directory.Packages.props
<Project>
  <ItemGroup>
    <PackageVersion Include="JsonSchema.Net" Version="[9.7.1]" />
    <PackageVersion Include="Microsoft.CodeAnalysis.CSharp" Version="[5.12.0]" />
    <PackageVersion Include="Microsoft.SqlServer.TransactSql.ScriptDom" Version="[180.154.0]" />
    <PackageVersion Include="xunit.v3" Version="[4.0.3]" />
  </ItemGroup>
</Project>
```

```csharp path=readers/dotnet/Protocol/Argument.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>The call a string or a reference is an argument of.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Position">Which of its arguments.</param>
/// <param name="Receiver">The call whose result it is made on, in the same method.</param>
public sealed record Argument(Target Call, Position Position, Receiver? Receiver);
```

```csharp path=readers/dotnet/Protocol/ArgumentSite.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As an argument of a call.</summary>
/// <param name="Argument">The call, and which of its arguments.</param>
public sealed record ArgumentSite(Argument Argument) : Site;
```

```csharp path=readers/dotnet/Protocol/AssignedSite.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As the value assigned to a member of this name.</summary>
/// <param name="Member">The member's name.</param>
public sealed record AssignedSite(string Member) : Site;
```

```csharp path=readers/dotnet/Protocol/AttributeSite.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As an attribute's argument.</summary>
/// <param name="Name">The attribute.</param>
/// <param name="Position">Which of its arguments.</param>
public sealed record AttributeSite(Target Name, Position Position) : Site;
```

```csharp path=readers/dotnet/Protocol/Constant.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A constant, with its value worked out where it is built from other constants.</summary>
/// <param name="Text">Its text.</param>
public sealed record Constant(string Text) : Value;
```

```csharp path=readers/dotnet/Protocol/Declaration.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A symbol a file declares.</summary>
/// <param name="Kind">What kind of symbol it is.</param>
/// <param name="Name">Its simple name.</param>
/// <param name="Namespace">For a symbol declared in no other, its namespace or, in SQL, its schema.</param>
/// <param name="Within">The full name of the symbol it is declared in.</param>
/// <param name="Arity">How many type parameters it takes.</param>
/// <param name="Line">The line it is declared on, from 1.</param>
public sealed record Declaration(SymbolKind Kind, string Name, string? Namespace, string? Within, int Arity, int Line);
```

```csharp path=readers/dotnet/Protocol/DeclaredSite.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As the value of a declared constant, a local assigned once, a property or a field, of this name.</summary>
/// <param name="Symbol">The symbol's name.</param>
public sealed record DeclaredSite(string Symbol) : Site;
```

```csharp path=readers/dotnet/Protocol/FileFacts.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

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
```

```csharp path=readers/dotnet/Protocol/Given.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A string argument of a receiver's call.</summary>
/// <param name="Position">Which argument.</param>
/// <param name="Value">Its value.</param>
public sealed record Given(Position Position, Value Value);
```

```csharp path=readers/dotnet/Protocol/IReader.cs
// A reader of one language's files, which a session with the analyzer runs (yak-graph spec READ-1).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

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
```

```csharp path=readers/dotnet/Protocol/Messages.cs
// The reader's messages, each one JSON object on one line (yak-graph spec PROTO-2 to PROTO-4).

namespace Yak.Readers.Protocol;

#region USINGS

using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;

#endregion

/// <summary>Writes a reader's messages to the analyzer, one JSON object to a line.</summary>
/// <param name="output">Where the lines go: the reader's standard output, or a test's writer.</param>
public sealed class Messages(TextWriter output)
{
    #region Static Fields and Constants

    /// <summary>How text is written: as it is, with only what JSON must escape escaped.</summary>
    private static readonly JsonWriterOptions Options = new() { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping };

    #endregion

    #region Public Methods

    /// <summary>The reader's <c>hello</c>: the protocol versions it speaks, its name and version, and its extensions.</summary>
    /// <param name="reader">The reader.</param>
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
    /// <param name="file">The file's facts.</param>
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
    /// <param name="path">The file's path from the project's root.</param>
    /// <param name="reason">Why it could not be read.</param>
    public void Unparsed(string path, string reason) =>
        Line(json =>
        {
            json.WriteString("type", "unparsed");
            json.WriteString("path", path);
            json.WriteString("reason", reason);
        });

    /// <summary>A package the project publishes.</summary>
    /// <param name="package">The package.</param>
    public void Published(Package package) => PackageLine("published", "version", package);

    /// <summary>A package the project depends on.</summary>
    /// <param name="package">The package.</param>
    public void Dependency(Package package) => PackageLine("dependency", "range", package);

    /// <summary>What the reader did not follow in a file, said once (yak-graph spec CS-2).</summary>
    /// <param name="path">The file's path from the project's root.</param>
    /// <param name="text">What the reader did not follow.</param>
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
    /// <param name="reason">Why, on one line.</param>
    public void Failed(string reason) =>
        Line(json =>
        {
            json.WriteString("type", "failed");
            json.WriteString("reason", reason);
        });

    #endregion

    #region Private Methods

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

    #endregion
}
```

```csharp path=readers/dotnet/Protocol/Package.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A package the project publishes or depends on (yak-graph spec FACT-6).</summary>
/// <param name="Ecosystem">Its ecosystem, <c>nuget</c> or <c>npm</c>.</param>
/// <param name="Name">Its name.</param>
/// <param name="Version">For a package published, the version the source states; for a dependency, the range it asks for.</param>
/// <param name="File">The file that names it, by its path from the root.</param>
/// <param name="Line">The line that names it.</param>
public sealed record Package(string Ecosystem, string Name, string? Version, string File, int Line);
```

```csharp path=readers/dotnet/Protocol/Position.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>Which argument of a call or an attribute: its position, from 0, or its name.</summary>
/// <param name="Index">The position, when the argument is given by position.</param>
/// <param name="Name">The name, when the argument is given by name.</param>
public sealed record Position(int? Index, string? Name)
{
    /// <summary>The argument at a position.</summary>
    /// <param name="index">The position, from 0.</param>
    /// <returns>The argument's position.</returns>
    public static Position At(int index) => new(index, null);

    /// <summary>The argument of a name.</summary>
    /// <param name="name">The argument's name.</param>
    /// <returns>The argument's position, by its name.</returns>
    public static Position Named(string name) => new(null, name);
}
```

```xml path=readers/dotnet/Protocol/Protocol.csproj
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <AssemblyName>Yak.Readers.Protocol</AssemblyName>
    <RootNamespace>Yak.Readers.Protocol</RootNamespace>
  </PropertyGroup>
</Project>
```

```csharp path=readers/dotnet/Protocol/Receiver.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>A call whose result another call is made on: a step of a chain.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Strings">Its string arguments.</param>
/// <param name="Outer">The call whose result this one is made on, in turn.</param>
public sealed record Receiver(Target Call, IReadOnlyList<Given> Strings, Receiver? Outer);
```

```csharp path=readers/dotnet/Protocol/Reference.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A use of a symbol.</summary>
/// <param name="Within">The full name of the symbol the use is in, or <c>null</c> outside every symbol.</param>
/// <param name="To">The symbol it names.</param>
/// <param name="Call">When the use is an argument of a call, that call.</param>
/// <param name="Line">The line it is on.</param>
public sealed record Reference(string? Within, Target To, Argument? Call, int Line);
```

```csharp path=readers/dotnet/Protocol/Relation.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>A type's relation to a type it implements or extends, or a member's to the member it implements or overrides.</summary>
/// <param name="From">The full name of the type or member, declared in this file.</param>
/// <param name="To">The type or member it implements, extends or overrides.</param>
/// <param name="Arguments">The type arguments it gives that type, in order (yak-graph spec CS-4).</param>
public sealed record Relation(string From, Target To, IReadOnlyList<Target> Arguments);
```

```csharp path=readers/dotnet/Protocol/Session.cs
// A reader's session with the analyzer: its hello, each read, and the shutdown (yak-graph spec PROTO-1 to
// PROTO-5).

namespace Yak.Readers.Protocol;

#region USINGS

using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

#endregion

/// <summary>Speaks the reader protocol with the analyzer on standard input and output.</summary>
public static class Session
{
    #region Static Fields and Constants

    /// <summary>The protocol version this library speaks (yak-graph spec PROTO-3).</summary>
    public const int Protocol = 1;

    #endregion

    #region Public Methods

    /// <summary>The version of the assembly a reader's type is in, as its project file sets it.</summary>
    /// <param name="type">A type of the reader's assembly.</param>
    /// <returns>The assembly's informational version, or <c>0.0.0</c> when it has none.</returns>
    public static string VersionOf(Type type)
    {
        ArgumentNullException.ThrowIfNull(type);

        return type.Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion ?? "0.0.0";
    }

    /// <summary>Runs a session on the process's standard input and output, and gives its exit code.</summary>
    /// <param name="reader">The reader that reads each project.</param>
    /// <returns>The exit code: 0 when the session ends well, 1 when it does not.</returns>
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
    /// <param name="reader">The reader that reads each project.</param>
    /// <param name="input">Where the analyzer's messages come from.</param>
    /// <param name="output">Where the reader's messages go.</param>
    /// <param name="errors">Where the line saying why a session ended badly goes.</param>
    /// <returns>The exit code: 0 when the session ends well, 1 when it does not.</returns>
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

    #endregion

    #region Private Methods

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

    #endregion
}
```

```csharp path=readers/dotnet/Protocol/Site.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>How a string is used (yak-graph spec FACT-1).</summary>
public abstract record Site;
```

```csharp path=readers/dotnet/Protocol/StringUse.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A string constant the code uses, and where.</summary>
/// <param name="Within">The full name of the symbol it is in, or <c>null</c> outside every symbol.</param>
/// <param name="Value">Its value.</param>
/// <param name="Site">How it is used.</param>
/// <param name="Line">The line it is on.</param>
public sealed record StringUse(string? Within, Value Value, Site Site, int Line);
```

```csharp path=readers/dotnet/Protocol/SymbolKind.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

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
```

```csharp path=readers/dotnet/Protocol/Target.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).</summary>
/// <param name="Name">The name as the code writes it, with the names before it that the code writes.</param>
/// <param name="Full">Its full name, when the reader resolved it.</param>
/// <param name="Namespaces">When it is not resolved, the namespaces its file brings in.</param>
/// <param name="Arity">How many type arguments the use gives it.</param>
public sealed record Target(string Name, string? Full, IReadOnlyList<string> Namespaces, int Arity)
{
    /// <summary>A use of a symbol the reader resolved to its full name.</summary>
    /// <param name="name">The name as the code writes it.</param>
    /// <param name="full">Its full name.</param>
    /// <param name="arity">How many type arguments the use gives it.</param>
    /// <returns>The use, resolved.</returns>
    public static Target Resolved(string name, string full, int arity = 0) => new(name, full, [], arity);

    /// <summary>A use of a symbol the reader could not resolve, with the namespaces its file brings in.</summary>
    /// <param name="name">The name as the code writes it.</param>
    /// <param name="namespaces">The namespaces its file brings in.</param>
    /// <param name="arity">How many type arguments the use gives it.</param>
    /// <returns>The use, not resolved.</returns>
    public static Target Unresolved(string name, IReadOnlyList<string> namespaces, int arity = 0) =>
        new(name, null, namespaces, arity);
}
```

```csharp path=readers/dotnet/Protocol/Template.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>Constant text and run-time parts: each piece is text, or <c>null</c> for a run-time part.</summary>
/// <param name="Pieces">The pieces, in order.</param>
public sealed record Template(IReadOnlyList<string?> Pieces) : Value;
```

```csharp path=readers/dotnet/Protocol/UnknownValue.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>Not a constant and not a template: a value from run time.</summary>
public sealed record UnknownValue : Value;
```

```csharp path=readers/dotnet/Protocol/Value.cs
// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A string's value (yak-graph spec FACT-4).</summary>
public abstract record Value
{
    /// <summary>A value known only at run time.</summary>
    public static readonly Value Unknown = new UnknownValue();
}
```

```xml path=readers/dotnet/Readers.slnx
<Solution>
  <Project Path="CSharp/CSharp.csproj" />
  <Project Path="Protocol/Protocol.csproj" />
  <Project Path="Sql/Sql.csproj" />
  <Project Path="Tests/Tests.csproj" />
</Solution>
```

```csharp path=readers/dotnet/Sql/Expressions.cs
// The names a SQL statement gives its common table expressions, which are no schema objects (yak-graph spec SQL-2).

namespace Yak.Readers.Sql;

#region USINGS

using Microsoft.SqlServer.TransactSql.ScriptDom;
using System;
using System.Collections.Generic;

#endregion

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

```csharp path=readers/dotnet/Sql/Program.cs
// The SQL reader's program: one session with the analyzer on standard input and output.

namespace Yak.Readers.Sql;

#region USINGS

using Protocol;

#endregion

/// <summary>Starts the SQL reader.</summary>
internal static class Program
{
    /// <summary>Runs one session, and exits with its code.</summary>
    private static int Main() => Session.Run(new SqlReader());
}
```

````markdown path=readers/dotnet/Sql/README.md
# yak-reader-sql

yak-analyzer's reader of T-SQL: it reads `.sql` files, from their source alone, and hands
yak-analyzer the stored procedures they declare and the tables they read. It never connects to a
database, runs a script or uses the network.

yak-analyzer starts it as a program of its own, which speaks the reader protocol on its standard
input and output. The package holds a framework-dependent build that runs on the .NET 10 runtime, or
a later one, on any platform:

```sh
dotnet node_modules/@dabay6/yak-reader-sql/reader/yak-reader-sql.dll
```

A store's hand-off file names that command in the reader's entry; yakshaver writes it.

The reader is released on its own, apart from yak-analyzer, from
[`readers/dotnet/Sql`](https://github.com/dabay6/yak-analyzer/tree/main/readers/dotnet/Sql) in the
yak-analyzer repository. A change to the protocol library or the readers' shared settings that
changes what this reader does is noted here, so that it is released.
````

```xml path=readers/dotnet/Sql/Sql.csproj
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

```csharp path=readers/dotnet/Sql/SqlReader.cs
// The SQL reader: each schema object a script creates or alters, and what each object's body names
// (yak-graph spec SQL-1 to SQL-3).

namespace Yak.Readers.Sql;

#region USINGS

using Microsoft.SqlServer.TransactSql.ScriptDom;
using Protocol;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

#endregion

/// <summary>Reads T-SQL scripts with Microsoft's parser (yak-graph spec SQL-1).</summary>
internal sealed class SqlReader : IReader
{
    #region Static Fields and Constants

    /// <summary>The schema SQL Server puts an object in when a script names none.</summary>
    internal const string DefaultSchema = "dbo";

    #endregion

    #region Public Properties

    /// <inheritdoc />
    public string Name => "sql";

    /// <inheritdoc />
    public string Version { get; } = Session.VersionOf(typeof(SqlReader));

    /// <inheritdoc />
    public IReadOnlyList<string> Extensions { get; } = [".sql"];

    #endregion

    #region Public Methods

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
                    // Declared always gives a schema object's declaration its schema, dbo when the script names none.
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

    #endregion

    #region Internal Methods

    /// <summary>
    /// A schema object's name as SQL Server compares it by default: its schema and its name, without
    /// brackets and without regard to letter case.
    /// </summary>
    internal static string Key(string schema, string name) =>
        $"{schema.ToUpperInvariant()}.{name.ToUpperInvariant()}";

    #endregion

    #region Private Methods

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

    #endregion
}
```

```csharp path=readers/dotnet/Sql/Uses.cs
// The uses one SQL statement makes: each schema object it names, and each procedure it runs by a name that is not
// constant (yak-graph spec SQL-2, SQL-3).

namespace Yak.Readers.Sql;

#region USINGS

using Microsoft.SqlServer.TransactSql.ScriptDom;
using Protocol;
using System;
using System.Collections.Generic;
using System.Linq;

#endregion

/// <summary>The uses in one statement: each object it names, and each procedure it runs by a name that is not constant.</summary>
/// <param name="within">The full name of the object the statement declares, or <c>null</c>.</param>
/// <param name="declared">Each object the project's scripts declare, by its key, with its full name.</param>
/// <param name="expressions">The names the statement gives its common table expressions, which are no schema objects.</param>
/// <param name="file">The file's facts, which the uses are added to.</param>
internal sealed class Uses(string? within, Dictionary<string, string> declared, HashSet<string> expressions, FileFacts file)
    : TSqlFragmentVisitor
{
    #region Static Fields and Constants

    /// <summary>The tables a trigger's body reads its changed rows from, which are no schema objects.</summary>
    private static readonly HashSet<string> TriggerTables = new(StringComparer.OrdinalIgnoreCase) { "inserted", "deleted" };

    #endregion

    #region Private Fields

    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string Name, int Line)> seen = [];

    #endregion

    #region Public Methods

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

    #endregion

    #region Private Methods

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

    #endregion
}
```

What names the readers' folders:

```js edit path=scripts/lib/readers.mjs
<<<<<<< find
 * file's reader entry starts with `dotnet`; a release's tag is the assembly's name, `-v` and the version.
 */
export const READERS = [
  { assembly: 'yak-reader-csharp', folder: 'readers/CSharp', package: 'npm/readers/csharp', project: 'readers/CSharp/CSharp.csproj' },
  { assembly: 'yak-reader-sql', folder: 'readers/Sql', package: 'npm/readers/sql', project: 'readers/Sql/Sql.csproj' },
].map((reader) => {
  return { ...reader, dir: join(ROOT, reader.package) };
});
=======
 * file's reader entry starts with `dotnet`; a release's tag is the assembly's name, `-v` and the version.
 */
export const READERS = [
  { assembly: 'yak-reader-csharp', folder: 'readers/dotnet/CSharp', package: 'npm/readers/csharp', project: 'readers/dotnet/CSharp/CSharp.csproj' },
  { assembly: 'yak-reader-sql', folder: 'readers/dotnet/Sql', package: 'npm/readers/sql', project: 'readers/dotnet/Sql/Sql.csproj' },
].map((reader) => {
  return { ...reader, dir: join(ROOT, reader.package) };
});
>>>>>>> replace
<<<<<<< find
 * components whose folders it touches, so a commit that changes one of these releases no reader unless it also
 * touches each reader's folder (yak-graph spec VERS-2).
 */
export const SHARED = ['readers/Protocol/', 'readers/Directory.Build.props', 'readers/Directory.Packages.props'];

/**
 * The paths a reader is built and packed from: its own folder, the shared paths and its npm package's folder.
=======
 * components whose folders it touches, so a commit that changes one of these releases no reader unless it also
 * touches each reader's folder (yak-graph spec VERS-2).
 */
export const SHARED = ['readers/dotnet/Protocol/', 'readers/dotnet/Directory.Build.props', 'readers/dotnet/Directory.Packages.props'];

/**
 * The paths a reader is built and packed from: its own folder, the shared paths and its npm package's folder.
>>>>>>> replace
```

```json edit path=release-please-config.json
<<<<<<< find
        "npm/readers"
      ]
    },
    "readers/CSharp": {
      "release-type": "simple",
      "package-name": "yak-reader-csharp",
      "component": "yak-reader-csharp",
=======
        "npm/readers"
      ]
    },
    "readers/dotnet/CSharp": {
      "release-type": "simple",
      "package-name": "yak-reader-csharp",
      "component": "yak-reader-csharp",
>>>>>>> replace
<<<<<<< find
        }
      ]
    },
    "readers/Sql": {
      "release-type": "simple",
      "package-name": "yak-reader-sql",
      "component": "yak-reader-sql",
=======
        }
      ]
    },
    "readers/dotnet/Sql": {
      "release-type": "simple",
      "package-name": "yak-reader-sql",
      "component": "yak-reader-sql",
>>>>>>> replace
```

```yaml edit path=.github/workflows/ci.yml
<<<<<<< find
        with:
          dotnet-version: 10.0.x
      - name: The readers' tests
        run: dotnet test --solution readers/Readers.slnx
        env:
          DOTNET_SYSTEM_GLOBALIZATION_INVARIANT: 'true'
      - name: Tests, on the release build that is packed
=======
        with:
          dotnet-version: 10.0.x
      - name: The readers' tests
        run: dotnet test --solution readers/dotnet/Readers.slnx
        env:
          DOTNET_SYSTEM_GLOBALIZATION_INVARIANT: 'true'
      - name: Tests, on the release build that is packed
>>>>>>> replace
```

```rust edit path=tests/support/store.rs
<<<<<<< find

    assert!(
        built.is_file(),
        "the reader {assembly} is not built; run `dotnet test --solution readers/Readers.slnx` first"
    );

    text(&built)
=======

    assert!(
        built.is_file(),
        "the reader {assembly} is not built; run `dotnet test --solution readers/dotnet/Readers.slnx` first"
    );

    text(&built)
>>>>>>> replace
<<<<<<< find
        "runtime": ".NET 10 runtime",
        "supplies": ["route", "call", "package"],
        "command": ["dotnet", reader("CSharp", "yak-reader-csharp")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

=======
        "runtime": ".NET 10 runtime",
        "supplies": ["route", "call", "package"],
        "command": ["dotnet", reader("CSharp", "yak-reader-csharp")],
        "update": "dotnet test --solution readers/dotnet/Readers.slnx"
    })
}

>>>>>>> replace
<<<<<<< find
        "runtime": ".NET 10 runtime",
        "supplies": ["procedure"],
        "command": ["dotnet", reader("Sql", "yak-reader-sql")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

=======
        "runtime": ".NET 10 runtime",
        "supplies": ["procedure"],
        "command": ["dotnet", reader("Sql", "yak-reader-sql")],
        "update": "dotnet test --solution readers/dotnet/Readers.slnx"
    })
}

>>>>>>> replace
```

````markdown edit path=CONTRIBUTING.md
<<<<<<< find
  fetches that version by itself the first time it runs here.
- Node 22.18 or later, for the launcher, its tests and the scripts in `scripts/`. They need no
  package beyond Node itself.
- The .NET 10 SDK or later, for the C# and SQL readers in `readers/`. `global.json` runs their
  tests on Microsoft.Testing.Platform, and their packages are pinned in
  `readers/Directory.Packages.props`.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and
`Cargo.lock` is committed.
=======
  fetches that version by itself the first time it runs here.
- Node 22.18 or later, for the launcher, its tests and the scripts in `scripts/`. They need no
  package beyond Node itself.
- The .NET 10 SDK or later, for the C# and SQL readers in `readers/dotnet/`. `global.json` runs
  their tests on Microsoft.Testing.Platform, and their packages are pinned in
  `readers/dotnet/Directory.Packages.props`.

`readers/` holds one folder for each runtime a reader is written for. `readers/dotnet/` holds the
.NET readers: their solution `Readers.slnx`, their shared `Directory.Build.props` and
`Directory.Packages.props`, the protocol library, each reader's project and their tests. A reader
written in another language goes in a folder of its own beside it, such as `readers/python/`, with
its own build and its own tests, so no reader's build reaches another's.

Every dependency in `Cargo.toml` is pinned to one exact version, written with `=`, and
`Cargo.lock` is committed.
>>>>>>> replace
<<<<<<< find
```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/Readers.slnx
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```
=======
```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
dotnet test --solution readers/dotnet/Readers.slnx
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```
>>>>>>> replace
<<<<<<< find
The C# and SQL readers are released on their own, apart from the analyzer and from each other, as
the npm packages `@dabay6/yak-reader-csharp` and `@dabay6/yak-reader-sql`. Each holds the reader's
framework-dependent build, which runs on the .NET runtime of any platform, started as
`dotnet <package>/reader/<assembly>.dll`. Each reader's folder, `readers/CSharp` and `readers/Sql`,
is a release component of its own: release-please gives it its own version, written into its
project file and its package under `npm/readers/`, its own notes, its own entry in the release pull
request, and its own tag, `yak-reader-csharp-v0.1.0` for one. The analyzer's release leaves out
`readers/` and `npm/readers/`, so a reader's release never moves the analyzer's version.

release-please releases a reader only for the commits that touch its folder. A commit that changes
what a reader is built from, the protocol library in `readers/Protocol`, the readers' shared
`Directory.Build.props` and `Directory.Packages.props`, or the reader's package under
`npm/readers/`, touches the reader's folder too, such as a line in its `README.md` on what the
change brings. A pull request with a commit that does not is stopped by the job that packs the
=======
The C# and SQL readers are released on their own, apart from the analyzer and from each other, as
the npm packages `@dabay6/yak-reader-csharp` and `@dabay6/yak-reader-sql`. Each holds the reader's
framework-dependent build, which runs on the .NET runtime of any platform, started as
`dotnet <package>/reader/<assembly>.dll`. Each reader's folder, `readers/dotnet/CSharp` and
`readers/dotnet/Sql`, is a release component of its own: release-please gives it its own version,
written into its project file and its package under `npm/readers/`, its own notes, its own entry in
the release pull request, and its own tag, `yak-reader-csharp-v0.1.0` for one. The analyzer's release leaves out
`readers/` and `npm/readers/`, so a reader's release never moves the analyzer's version.

release-please releases a reader only for the commits that touch its folder. A commit that changes
what a reader is built from, the protocol library in `readers/dotnet/Protocol`, the readers' shared
`Directory.Build.props` and `Directory.Packages.props`, or the reader's package under
`npm/readers/`, touches the reader's folder too, such as a line in its `README.md` on what the
change brings. A pull request with a commit that does not is stopped by the job that packs the
>>>>>>> replace
````

```json edit path=npm/readers/csharp/package.json
<<<<<<< find
    "yakshaver",
    "csharp"
  ],
  "homepage": "https://github.com/dabay6/yak-analyzer/tree/main/readers/CSharp#readme",
  "bugs": {
    "url": "https://github.com/dabay6/yak-analyzer/issues"
  },
=======
    "yakshaver",
    "csharp"
  ],
  "homepage": "https://github.com/dabay6/yak-analyzer/tree/main/readers/dotnet/CSharp#readme",
  "bugs": {
    "url": "https://github.com/dabay6/yak-analyzer/issues"
  },
>>>>>>> replace
```

```json edit path=npm/readers/sql/package.json
<<<<<<< find
    "yakshaver",
    "sql"
  ],
  "homepage": "https://github.com/dabay6/yak-analyzer/tree/main/readers/Sql#readme",
  "bugs": {
    "url": "https://github.com/dabay6/yak-analyzer/issues"
  },
=======
    "yakshaver",
    "sql"
  ],
  "homepage": "https://github.com/dabay6/yak-analyzer/tree/main/readers/dotnet/Sql#readme",
  "bugs": {
    "url": "https://github.com/dabay6/yak-analyzer/issues"
  },
>>>>>>> replace
```

Then remove the old folders:

```bash
git rm -r -q readers/Readers.slnx readers/Directory.Build.props readers/Directory.Packages.props readers/Protocol readers/CSharp readers/Sql readers/Tests
```

Expected: `readers/` holds only `dotnet/`.

- [ ] **Step 4: Run them and see them pass**

```bash
dotnet test --solution readers/dotnet/Readers.slnx
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
node scripts/pack-readers.mjs
```

Expected: 24 C# tests pass; every Rust target passes, the store and proof tests finding the readers under
`target/readers/`; 93 node tests pass; both readers pack.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
git add -A readers scripts release-please-config.json .github/workflows/ci.yml tests/support/store.rs CONTRIBUTING.md npm/readers/csharp/package.json npm/readers/sql/package.json
git commit -m "refactor(readers): move the .NET readers to readers/dotnet"
```

Expected: every gate passes; `git show --stat HEAD` lists the readers' files as renames.
