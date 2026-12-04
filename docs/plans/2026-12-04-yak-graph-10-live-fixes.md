# yak-graph plan 10: what the live check found: implementation plan

**Goal:** the impact of a procedure's file in the motivating repositories reaches the front end's route
constant, every step named, by settling the seven faults the first run of the live check found (the
spec's amendment of 2026-12-04).

**Architecture:** the C# reader follows project references transitively, relates a member to the
interface member it implements when the compiler cannot because a type in the signature is unresolved,
and reports a call's value argument as a reference to its type; the analyzer's linking joins a route to
the prefixes of every route rule of its project and matches a qualified rule name by its last parts;
impact steps onto a place's own package only; the built-in reader finds an `extends` target through a
package's `exports`, gives each member of an exported object a symbol of its own, and works a call
argument's value out through imports. This is plan 10, its own pull request stacked on plan 9's; nothing
of the stack merges until the live check passes (task 6).

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** EXT-1, CS-5, CS-6, FACT-8, FACT-9, FACT-10, RULE-3a, RULE-9, RULE-10, IMP-7, IMP-8, TEST-7

## Global constraints

- Nothing of this item's stacked branches merges until TEST-5 passes on the motivating repositories (the
  owner's decision of 2026-12-04, recorded with the amendment).
- A reader never runs the project's code, never writes inside a checkout, never uses the network and
  starts no program (READ-5); the C# reader's new facts come from the source and its project files only.
- The analyzer's interface version stays 1 (VERS-1); the JSON form of `impact`'s answer is still a draft,
  so a place that was an exported object and is now its member changes no interface.
- The motivating repositories are private: no file of this repository names them, their projects or
  their code; every test uses made-up projects of the same shape (TEST-7). The live check's answer, the
  hand-off file's shape and the times go on the work item's record, never in a commit (TEST-5).
- A rule's data names every framework and convention; the analyzer names none (RULE-1).

## The decisions this plan makes

1. **Six tasks, by where the code is.** The C# reader (task 1), the linking of rules (task 2), impact's
   step onto a package (task 3), the `extends` target (task 4), and the built-in reader's members and
   values (task 5), then the live check (task 6). `tests/store.rs` and `tests/proof.rs` are in task 5, the
   last task with code, since one file is one task's: their tests for tasks 2 to 4 pass from task 5 on,
   and each of those tasks has its own unit or integration tests.
2. **CS-6 is asked per interface member.** The fallback runs for an interface member only when the
   compiler finds no implementation of it and its signature holds an unresolved type. Parameter modifiers
   compare as ref kinds (`ref`, `out`, `in`, `ref readonly`), `params` left out as the compiler leaves it
   out; nullability annotations are left out; a method's own type parameters compare by position. An
   explicit implementation matches only members of the interface its specifier names. No check that the
   member is public or an instance member, which the amendment does not ask: a false match is the risk it
   accepts.
3. **FACT-8 covers invocations.** A value argument of a method call gives the reference, as FACT-1's
   reference with a call does today; the arguments of `new X(...)` do not, and an argument that is itself
   `new X(...)` already gives its type with the call. Only the value's own type is reported, not its type
   arguments, so a `List<Order>` argument gives nothing. An unresolved type is followed through a
   parameter, a local, a `foreach` variable, a `var` local's `new`, a `with` operand and parentheses; a
   field or property of an unresolved type gives nothing, since another file's namespaces cannot be put
   in. The references are kept apart from the reader's per-line set, which would otherwise drop the one
   with the call when the parameter's type is written on the same line.
4. **CS-5 adds references nearest first,** each project once, and a cycle stops at the project being
   built, as before.
5. **RULE-9:** each rule still takes its first matching call or attribute for a string use, and the ends
   the rules make for one use are made distinct; a prefix source is the rule data's value, compared whole
   (name with its arity, member, argument, join). So two rules that map one call with two methods still
   give two ends.
6. **RULE-10's dot-bounded suffix applies to every qualified name,** a part of a namespace included
   (`Data.CommandType.StoredProcedure`), as the amendment's risks accept.
7. **IMP-7 finds a place's package among the package files the facts know:** those that publish a
   package or depend on one, and the publications. A file's ecosystem is its extension's (`.cs`,
   `.csproj` and `.props` are C#; every other file is npm's, PACK-1); the deepest of that ecosystem's
   package folders holding the file is its package, with none when that package publishes nothing. A
   package that neither publishes nor depends on anything is not known, and a file in one falls to the
   package around it: an extra package listed, never a link missed. Knowing every package file would need
   a new fact in the protocol, which no answer the check found needs. The step's text becomes "the
   package the step before is part of"; its JSON kind, `published`, does not change.
8. **EXT-1 takes the conditions in their written order,** as an import's resolution does, and the first
   target that is listed and not data. With `exports`, the target is the one it gives; the subpath as a
   file, with `.json` added, is tried only when the package has no `exports`. A subpath `exports` does not
   serve is CFG-4's missing target. `references` still name tsconfig files only.
9. **FACT-9 splits an exported binding declared `const X = {…}`** (with `as const` or `satisfies`), exported
   by its declaration or by `export { X }`: plain-name and string keys, shorthand and method members; not
   `export default {…}`, computed keys, spreads, numeric keys, getters or setters. A member is a symbol of
   kind member, inside its object, so its full name is the file's path and `Uri.billing.run`, and
   `--symbol Uri.billing.run` finds it through the existing suffix match. A member references the file's
   `*`, as an export does. A read by path is a chain of static `.name` reads, through parentheses and `!`,
   resolved to the deepest member declared; a computed key, a destructuring or a value passed on stops it
   at that object. Reads through `import()` or `require()` stay at the export.
10. **IMP-8 is facts, not a new step:** each object references each of its direct members, so a reference
    to an object depends on every member under it through the references impact already follows.
11. **FACT-10 works values out at every string site** (a call's argument, a decorator's, a template's
    parts), through imports, re-exports and renames, up to 32 imports deep; a value counts only when every
    file declaring the export gives the same one. Left as they were: a declared value that is only an
    import read, a `+` of two unknowns, a group call's receiver across files, and an alias of an imported
    inner object (`const B = Uri.billing; B.run`).
12. **RULE-3a walks up through member and export parents only,** so a C# type is never taken for an
    export; and a `types` source's owner must be a type, so a TypeScript member's object is not taken for
    one.

13. **A route constant is reached only through an export source.** A call end's place is the function
    holding the call, and the constant depends on nothing in the chain, so the front end's constant is
    among the affected only when the HTTP call rule names its export (RULE-3, RULE-3a). TEST-7's proof
    names it, as the motivating hand-off file does.

## Review focus

- **Reading time.** On the motivating repositories, with Release readers, the C# reader's reading went
  from 12.8 to 18.7 seconds, from the transitive references (CS-5) and the argument references (FACT-8);
  the whole answer takes about 29 seconds. SPEED-1 sets no bar; the owner weighs it at task 6.
- **The front end's call names.** A pack's `get` and `post` call names also catch a map's, a cache's and a
  test mock's calls: on the motivating front end about 400 places a person checks by hand. That is the
  pack's rule to narrow (the amendment's call), not this plan's.
- **CS-6 and RULE-10 can match where the compiler would not:** two members written alike, two full names
  with the same last parts. The tests pin the negative cases the amendment names.
- **FACT-9's symbols grow with every exported object:** translations and icon maps too. Lookups of a member
  are linear in its object's members.
- **`dotnet format`** finds two whitespace lines in `readers/CSharp/CSharpProject.cs`, which this plan does
  not touch and no gate checks.

### Task 1: The C# reader follows references through projects and relates what the compiler cannot

**Implements:** CS-5, CS-6, FACT-8, TEST-7

**Test:** `dotnet test --solution readers/Readers.slnx`

**Files:**
- Modify: `readers/CSharp/CSharpReader.cs`, `readers/CSharp/FileReader.cs`, `readers/Tests/CSharpReaderTests.cs`

**Interfaces:**
- Consumes: the reader's compilations per project file, `FileReader`'s references and type relations.
- Produces: a compilation's references to every project reachable through `ProjectReference` (CS-5); a
  member's relation to an interface member it matches as CS-6 says; a reference from a call's value
  argument to its type, with the call's name and position (FACT-8). The protocol's shape is unchanged.

- [ ] **Step 1: Write the failing tests**

A type of a project reached through another, a member related across two projects with an unresolved
result type (a generic interface, an explicit implementation, and a member of another name that must not
match), and a value given to a call, of a type in the project and of an unresolved type, beside a
framework-typed argument and a type parameter that give none.

```csharp edit path=readers/Tests/CSharpReaderTests.cs
<<<<<<< find
#region USINGS

using CSharp;
using Xunit;

#endregion
=======
#region USINGS

using CSharp;
using System.Linq;
using Xunit;

#endregion
>>>>>>> replace
<<<<<<< find
            """{"type":"file","path":"src/Shared/Routes.cs","declarations":[{"kind":"type","name":"Routes","namespace":"Shop.Shared","line":3},{"kind":"member","name":"Items","within":"Shop.Shared.Routes","line":5},{"kind":"member","name":"ById","within":"Shop.Shared.Routes","line":7}],"references":[{"within":"Shop.Shared.Routes.ById","to":{"name":"Items","full":"Shop.Shared.Routes.Items"},"line":7}],"strings":[{"within":"Shop.Shared.Routes.Items","value":"api/items","site":{"declared":"Items"},"line":5},{"within":"Shop.Shared.Routes.ById","value":"api/items/{id}","site":{"declared":"ById"},"line":7}]}""");
    }

    /// <summary>A file that does not parse, named with the reason, and the rest read (FACT-5).</summary>
    [Fact]
    public void NamesAFileThatDoesNotParseAndReadsTheRest()
=======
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
>>>>>>> replace
<<<<<<< find

        Assert.Equal(before, project.Snapshot());
    }
}
=======

        Assert.Equal(before, project.Snapshot());
    }

    /// <summary>A project file of a project that publishes no package and references the projects given.</summary>
    private static string Referencing(params string[] paths) =>
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <IsPackable>false</IsPackable>\n  </PropertyGroup>\n  <ItemGroup>\n"
            + string.Concat(paths.Select(path => $"    <ProjectReference Include=\"{path}\" />\n"))
            + "  </ItemGroup>\n</Project>\n";
}
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
dotnet test --solution readers/Readers.slnx
```

Expected: the four new tests fail: the type is unresolved, the relations and the references are missing.

- [ ] **Step 3: Write the code**

```csharp edit path=readers/CSharp/CSharpReader.cs
<<<<<<< find
// The C# reader: one compilation per C# project, built from its source files alone, and each file's facts
// (yak-graph spec CS-1 to CS-4).

namespace Yak.Readers.CSharp;

=======
// The C# reader: one compilation per C# project, built from its source files alone, and each file's facts
// (yak-graph spec CS-1 to CS-5).

namespace Yak.Readers.CSharp;

>>>>>>> replace
<<<<<<< find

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
=======

            var references = new List<MetadataReference>(Runtime.Value);

            // A project reference adds the referenced project's declarations, and those of each project it
            // references in turn, each once, as MSBuild does by default (yak-graph spec CS-2, CS-5).
            foreach (var other in Referenced(project).Where(other => !building.Contains(other)))
            {
                references.Add(Of(other).ToMetadataReference());
            }

            var usings = string.Concat(project.Usings.Select(written => written.Code + "\n"));
>>>>>>> replace
<<<<<<< find

            return compilation;
        }
    }

    #endregion
=======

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
>>>>>>> replace
```

```csharp edit path=readers/CSharp/FileReader.cs
<<<<<<< find
// One C# file's facts, read from its syntax and its compilation's semantic model (yak-graph spec FACT-1 to
// FACT-4, FACT-7, CS-3, CS-4).

namespace Yak.Readers.CSharp;

=======
// One C# file's facts, read from its syntax and its compilation's semantic model (yak-graph spec FACT-1 to
// FACT-4, FACT-7, FACT-8, CS-3, CS-4, CS-6).

namespace Yak.Readers.CSharp;

>>>>>>> replace
<<<<<<< find
    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line)> seen = [];

    /// <summary>The relations already noted.</summary>
    private readonly HashSet<(string From, string? Full, string Name)> related = [];

=======
    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line)> seen = [];

    /// <summary>The values given to calls already noted, so a value given twice on one line to one call's argument is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line, string Call, Position Position)> given = [];

    /// <summary>The relations already noted.</summary>
    private readonly HashSet<(string From, string? Full, string Name)> related = [];

>>>>>>> replace
<<<<<<< find
            file.Strings.Add(new StringUse(Within(node), value, site, Line(node)));
        }

        base.VisitArgument(node);
    }

=======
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

>>>>>>> replace
<<<<<<< find
            Protocol.SymbolKind.Type, symbol.Name, outer is null ? Names.Namespace(symbol) : null, outer, symbol.Arity, Line(identifier)));
    }

    /// <summary>The members a member implements or overrides: an interface's, or a base type's.</summary>
    private static IEnumerable<ISymbol> Implemented(ISymbol symbol)
    {
        var overridden = symbol switch
        {
=======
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
>>>>>>> replace
<<<<<<< find
        }
    }

    /// <summary>A relation, noted once.</summary>
    private void Relate(string from, Target to, List<Target> arguments)
    {
=======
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
>>>>>>> replace
```

- [ ] **Step 4: Run them and see them pass**

```bash
dotnet test --solution readers/Readers.slnx
```

Expected: every test passes, 24 of 24.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
git add readers
git commit -m "feat(readers): follow project references through projects and relate unresolved signatures"
```

Expected: every gate passes; the commit touches `readers/CSharp`, as the readers' release guard asks.

### Task 2: A route takes every rule's prefixes, and a qualified name matches by its last parts

**Implements:** RULE-9, RULE-10, TEST-7

**Test:** `cargo test --release --locked --bins -- linking::`

**Files:**
- Modify: `src/linking.rs`, `src/linking/routes.rs`, `src/linking/routes/tests.rs`, `src/linking/tests.rs`,
  `src/linking/names.rs`, `src/linking/names/tests.rs`

**Interfaces:**
- Consumes: the project's HTTP route rules (RULE-7), the index of facts.
- Produces: `routes::ends(index, rules: &[&Route])`, called once per project with every route rule; `names`
  and `declares` matching a qualified name as RULE-10 says.

- [ ] **Step 1: Write the failing tests**

A group type in one pack joined to the routes another pack's calls map, a group call and a mapping two
packs both name joined once, a type-qualified marker and a dispatch handler matched by their last parts,
and names that share only a prefix, which must not match.

```rust edit path=src/linking/tests.rs
<<<<<<< find
//! The links the core makes between ends, and what it says of an end that matched nothing (yak-graph
//! spec LINK-2, LINK-3, LINK-5, LINK-6, RULE-7, TEST-3).

use serde_json::json;

=======
//! The links the core makes between ends, and what it says of an end that matched nothing (yak-graph
//! spec LINK-2, LINK-3, LINK-5, LINK-6, RULE-7, RULE-9, TEST-3, TEST-7).

use serde_json::json;

>>>>>>> replace
<<<<<<< find
    argument, constant, declared, file, place, procedure, project, rule, string, top_type, unresolved,
};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Facts, File, SymbolKind, Value};
use crate::hand_off::rules::{Method, Rule};
use crate::hand_off::store::Supply;

/// The rule of an API that maps GET and DELETE routes.
=======
    argument, constant, declared, file, place, procedure, project, rule, string, top_type, unresolved,
};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Argument, Facts, File, Given, Receiver, Relation, Site, SymbolKind, Value};
use crate::hand_off::rules::{Method, Position, Rule};
use crate::hand_off::store::Supply;

/// The rule of an API that maps GET and DELETE routes.
>>>>>>> replace
<<<<<<< find
    );
}

/// The rule of a data layer that runs a procedure by the name passed to `ExecuteProcedure`.
fn data_rules() -> Vec<Rule> {
    vec![rule(&json!({
=======
    );
}

/// The rule written, as the pack of the name given states it.
fn stated(pack: &str, written: &serde_json::Value) -> Rule {
    Rule {
        pack: pack.to_owned(),
        ..rule(written)
    }
}

/// An API whose orders group type supplies the prefix `orders` to the routes mapped in its namespace,
/// and whose one endpoint maps `place` with `MapPost`, on the value a group call `MapGroup("v1")`
/// returns when `grouped` is set.
fn orders(grouped: bool) -> Facts {
    let receiver = grouped.then(|| {
        Box::new(Receiver {
            call: unresolved("MapGroup", &[]),
            strings: vec![Given {
                position: Position::Index(0),
                value: constant("v1"),
            }],
            outer: None,
        })
    });

    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Orders", "OrdersGroup", 3),
                    declared(SymbolKind::Member, "Acme.Api.Orders.OrdersGroup", "Prefix", 5),
                ],
                relations: vec![Relation {
                    from: "Acme.Api.Orders.OrdersGroup".to_owned(),
                    to: unresolved("IEndpointGroup", &["Acme.Web"]),
                    arguments: Vec::new(),
                }],
                strings: vec![string(
                    "Acme.Api.Orders.OrdersGroup.Prefix",
                    constant("orders"),
                    Site::Declared("Prefix".to_owned()),
                    5,
                )],
                ..file("Orders/OrdersGroup.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Orders", "PlaceOrder", 4),
                    declared(SymbolKind::Member, "Acme.Api.Orders.PlaceOrder", "Map", 6),
                ],
                strings: vec![string(
                    "Acme.Api.Orders.PlaceOrder.Map",
                    constant("place"),
                    Site::Argument(Argument {
                        call: unresolved("MapPost", &[]),
                        position: Position::Index(0),
                        receiver,
                    }),
                    8,
                )],
                ..file("Orders/PlaceOrder.cs")
            },
        ],
        ..Facts::default()
    }
}

/// The route the orders endpoint maps, with its path as written.
fn placed(written: &str) -> End {
    End {
        place: place(
            "acme/api",
            "Orders/PlaceOrder.cs",
            Some("Acme.Api.Orders.PlaceOrder.Map"),
            8,
        ),
        kind: EndKind::Route {
            method: method("POST"),
            path: path(written),
        },
    }
}

#[test]
fn joins_a_group_type_one_pack_names_to_the_routes_another_packs_calls_map() {
    let rules = [
        stated(
            "generic",
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapPost", "method": "POST", "argument": 0 }]
            }),
        ),
        stated(
            "acme",
            &json!({
                "kind": "httpRoute",
                "groupTypes": [{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }]
            }),
        ),
    ];
    let facts = orders(false);

    assert_eq!(
        link(&[project("acme/api", &rules, &facts)]).ends,
        vec![placed("orders/place")]
    );
}

#[test]
fn joins_a_prefix_two_packs_both_name_once_and_maps_a_call_both_name_as_one_route() {
    let group_call = json!([{ "name": "MapGroup", "argument": 0 }]);
    let group_type = json!([{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }]);
    let rules = [
        stated(
            "generic",
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapPost", "method": "POST", "argument": 0 }],
                "groupCalls": group_call
            }),
        ),
        stated(
            "acme",
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapPost", "method": "POST", "argument": 0 }],
                "groupCalls": group_call,
                "groupTypes": group_type
            }),
        ),
    ];
    let facts = orders(true);

    assert_eq!(
        link(&[project("acme/api", &rules, &facts)]).ends,
        vec![placed("orders/v1/place")]
    );
}

/// The rule of a data layer that runs a procedure by the name passed to `ExecuteProcedure`.
fn data_rules() -> Vec<Rule> {
    vec![rule(&json!({
>>>>>>> replace
```

```rust edit path=src/linking/routes/tests.rs
<<<<<<< find
    };
    let project = project("acme/api", &[], facts);

    ends(&Index::new(&project), &route)
}

/// A route end of `acme/api`, with its path as written, or none.
=======
    };
    let project = project("acme/api", &[], facts);

    ends(&Index::new(&project), &[&route])
}

/// A route end of `acme/api`, with its path as written, or none.
>>>>>>> replace
```

```rust edit path=src/linking/names/tests.rs
<<<<<<< find
//! How a rule's name matches a declaration, and a use the reader resolved or could not (yak-graph spec
//! RULE-1, CS-3, TEST-3).

use super::{declares, names};
use crate::facts::SymbolKind;
use crate::linking::sample::{declared, name, resolved, top_type, unresolved};

#[test]
fn a_name_without_a_namespace_matches_the_simple_name_and_one_with_a_namespace_the_full_name() {
    let handler = top_type("Acme.Items", "ItemHandler", 4);
    let handle = declared(SymbolKind::Member, "Acme.Items.ItemHandler", "Handle", 9);

=======
//! How a rule's name matches a declaration, and a use the reader resolved or could not (yak-graph spec
//! RULE-1, RULE-10, CS-3, TEST-3, TEST-7).

use super::{declares, names};
use crate::facts::SymbolKind;
use crate::linking::sample::{declared, name, resolved, top_type, unresolved};

#[test]
fn a_name_without_a_namespace_matches_the_simple_name_and_one_with_a_namespace_the_end_of_the_full_name() {
    let handler = top_type("Acme.Items", "ItemHandler", 4);
    let handle = declared(SymbolKind::Member, "Acme.Items.ItemHandler", "Handle", 9);

>>>>>>> replace
<<<<<<< find
    assert!(!declares(&name("Handler"), &handler));
    assert!(declares(&name("Handle"), &handle));
    assert!(declares(&name("Acme.Items.ItemHandler.Handle"), &handle));
    assert!(!declares(&name("ItemHandler.Handle"), &handle));
}

#[test]
=======
    assert!(!declares(&name("Handler"), &handler));
    assert!(declares(&name("Handle"), &handle));
    assert!(declares(&name("Acme.Items.ItemHandler.Handle"), &handle));
    assert!(declares(&name("ItemHandler.Handle"), &handle));
    assert!(declares(&name("Items.ItemHandler"), &handler));
    assert!(!declares(&name("Other.ItemHandler.Handle"), &handle));
}

#[test]
>>>>>>> replace
<<<<<<< find
}

#[test]
fn a_resolved_use_matches_by_its_full_name() {
    let used = resolved("CommandType.StoredProcedure", "System.Data.CommandType.StoredProcedure");

    assert!(names(&name("StoredProcedure"), &used));
    assert!(names(&name("System.Data.CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType"), &used));
}

#[test]
=======
}

#[test]
fn a_resolved_use_matches_by_its_full_name_or_the_end_of_it_after_a_dot() {
    let used = resolved("CommandType.StoredProcedure", "System.Data.CommandType.StoredProcedure");

    assert!(names(&name("StoredProcedure"), &used));
    assert!(names(&name("System.Data.CommandType.StoredProcedure"), &used));
    assert!(names(&name("CommandType.StoredProcedure"), &used));
    assert!(names(&name("Data.CommandType.StoredProcedure"), &used));
    assert!(!names(&name("CommandType"), &used));
    assert!(!names(&name("Other.CommandType.StoredProcedure"), &used));
}

#[test]
fn a_qualified_name_never_matches_a_full_name_that_only_shares_its_text_without_a_dot() {
    let run = declared(SymbolKind::Member, "Acme", "DataRun", 3);
    let exact = declared(SymbolKind::Member, "Acme.Data", "Run", 5);

    assert!(names(&name("Acme.Data.Run"), &resolved("Data.Run", "Acme.Data.Run")));
    assert!(!names(&name("Acme.Data.Run"), &resolved("DataRun", "Acme.DataRun")));
    assert!(!names(&name("Data.Run"), &resolved("DataRun", "Acme.DataRun")));
    assert!(!names(&name("Data.Run"), &resolved("MyData.Run", "Acme.MyData.Run")));
    assert!(declares(&name("Acme.Data.Run"), &exact));
    assert!(!declares(&name("Acme.Data.Run"), &run));
    assert!(!declares(&name("Data.Run"), &run));
}

#[test]
fn a_dispatch_handler_type_named_with_a_qualifier_matches_the_type_it_resolves_to() {
    let mut handler = resolved("IRequestHandler", "Acme.Mediator.IRequestHandler");

    handler.arity = 2;

    assert!(names(&name("Mediator.IRequestHandler"), &handler));
    assert!(names(&name("Mediator.IRequestHandler`2"), &handler));
    assert!(!names(&name("Other.IRequestHandler"), &handler));
    assert!(!names(&name("AcmeMediator.IRequestHandler"), &handler));
}

#[test]
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
cargo test --release --locked --bins -- linking::
```

Expected: it fails: `routes::ends` takes one rule, and the qualified names do not match.

- [ ] **Step 3: Write the code**

```rust edit path=src/linking.rs
<<<<<<< find
//! The graph's links: the rules a project's packs state make link ends of its facts, and the ends are
//! matched into links, inside one project or across projects (yak-graph spec RULE-1 to RULE-7, LINK-1
//! to LINK-6).
//!
//! A reference a reader reports is a link of its own, inside its project, and stays in the facts
=======
//! The graph's links: the rules a project's packs state make link ends of its facts, and the ends are
//! matched into links, inside one project or across projects (yak-graph spec RULE-1 to RULE-10, LINK-1
//! to LINK-6).
//!
//! A reference a reader reports is a link of its own, inside its project, and stays in the facts
>>>>>>> replace
<<<<<<< find
use procedures::ObjectName;

use crate::facts::{Declaration, Ecosystem, Facts, File, SymbolKind};
use crate::hand_off::rules::{Kind, Method, Rule};
use crate::hand_off::store::Supply;

/// One project as the graph links it.
=======
use procedures::ObjectName;

use crate::facts::{Declaration, Ecosystem, Facts, File, SymbolKind};
use crate::hand_off::rules::{Kind, Method, Route, Rule};
use crate::hand_off::store::Supply;

/// One project as the graph links it.
>>>>>>> replace
<<<<<<< find

    for index in &indexes {
        // A rule applies to the facts of the projects it is listed under, and to no others (yak-graph
        // spec RULE-7).
        for rule in index.project.rules {
            match &rule.kind {
                Kind::Route(route) => ends.extend(routes::ends(index, route)),
                Kind::Call(call) => ends.extend(calls::ends(index, call)),
                Kind::Procedure(procedure) => ends.extend(procedures::ends(index, procedure)),
                Kind::Dispatch(dispatch) => links.extend(dispatch::links(index, dispatch)),
=======

    for index in &indexes {
        // A rule applies to the facts of the projects it is listed under, and to no others (yak-graph
        // spec RULE-7); a route takes the prefixes of every route rule of its project (yak-graph spec
        // RULE-9).
        let route_rules: Vec<&Route> = index
            .project
            .rules
            .iter()
            .filter_map(|rule| match &rule.kind {
                Kind::Route(route) => Some(route),
                _ => None,
            })
            .collect();

        ends.extend(routes::ends(index, &route_rules));

        for rule in index.project.rules {
            match &rule.kind {
                // Made above, of every route rule at once.
                Kind::Route(_) => {}
                Kind::Call(call) => ends.extend(calls::ends(index, call)),
                Kind::Procedure(procedure) => ends.extend(procedures::ends(index, procedure)),
                Kind::Dispatch(dispatch) => links.extend(dispatch::links(index, dispatch)),
>>>>>>> replace
```

```rust edit path=src/linking/routes.rs
<<<<<<< find
//! The route ends an HTTP route rule makes: each string the rule says is a route template, with the
//! prefixes of the groups it is mapped under, outermost first: a group type's, then each group call's
//! along the receiver chain from the outermost call in, or an attribute's on the type before one on the
//! method (yak-graph spec RULE-2).
//!
//! A route whose template or one of whose prefixes is not a constant, whose group type's prefix cannot
//! be read, or whose group call does not give the argument the rule names, is an end with no path,
=======
//! The route ends the HTTP route rules of a project make: each string a rule says is a route template,
//! with the prefixes of the groups it is mapped under, outermost first: a group type's, then each group
//! call's along the receiver chain from the outermost call in, or an attribute's on the type before one
//! on the method (yak-graph spec RULE-2).
//!
//! A route takes the prefixes of every route rule that applies to its project, not only those of the
//! rule that maps it: a source two rules both name (the same kind, name, member or argument, and
//! joins) is one source, and a call or attribute two rules both name maps one route, so nothing is
//! joined twice (yak-graph spec RULE-9).
//!
//! A route whose template or one of whose prefixes is not a constant, whose group type's prefix cannot
//! be read, or whose group call does not give the argument the rule names, is an end with no path,
>>>>>>> replace
<<<<<<< find
use super::paths::joined;
use super::{End, EndKind, Index};
use crate::facts::{Receiver, Site, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Route};

/// A type that supplies a prefix to the routes it groups.
struct Group<'a> {
=======
use super::paths::joined;
use super::{End, EndKind, Index};
use crate::facts::{Receiver, Site, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Mapped, Route};

/// A type that supplies a prefix to the routes it groups.
struct Group<'a> {
>>>>>>> replace
<<<<<<< find
    prefix: Option<&'a Value>,
}

/// The route ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Route) -> Vec<End> {
    let groups = groups(index, &rule.group_types);
    let mut ends = Vec::new();

    for file in index.files() {
=======
    prefix: Option<&'a Value>,
}

/// The route ends the route rules that apply to the project make of its facts, each route with the
/// prefixes of every one of the rules.
pub fn ends(index: &Index<'_>, rules: &[&Route]) -> Vec<End> {
    let group_types = distinct(rules.iter().flat_map(|rule| &rule.group_types));
    let group_attributes = distinct(rules.iter().flat_map(|rule| &rule.group_attributes));
    let group_calls = distinct(rules.iter().flat_map(|rule| &rule.group_calls));
    let groups = groups(index, &group_types);
    let mut ends = Vec::new();

    for file in index.files() {
>>>>>>> replace
<<<<<<< find
            let on_method = within
                .and_then(|symbol| index.declaration(symbol))
                .is_some_and(|declaration| declaration.kind != SymbolKind::Type);
            let (mapped, inner) = match &string.site {
                Site::Argument(argument) => (
                    rule.calls
                        .iter()
                        .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position),
                    called(&rule.group_calls, argument.receiver.as_deref()),
                ),
                // An attribute on a method maps a route; one on a type only supplies a prefix.
                Site::Attribute { name, position } if on_method => (
                    rule.attributes
                        .iter()
                        .find(|mapped| names(&mapped.name, name) && mapped.argument == *position),
                    Some(
                        owner
                            .as_deref()
                            .map_or_else(Vec::new, |owner| attributed(index, &rule.group_attributes, owner)),
                    ),
                ),
                _ => continue,
            };
            let Some(mapped) = mapped else {
                continue;
            };
            let outer = owner
                .as_deref()
                .map_or_else(|| Some(Vec::new()), |owner| grouped(index, &groups, owner));
=======
            let on_method = within
                .and_then(|symbol| index.declaration(symbol))
                .is_some_and(|declaration| declaration.kind != SymbolKind::Type);
            // Each rule maps the string by the first of its calls or attributes that names it; the same
            // call or attribute in two rules maps it once.
            let (mapped, inner): (Vec<&Mapped>, _) = match &string.site {
                Site::Argument(argument) => (
                    distinct(rules.iter().filter_map(|rule| {
                        rule.calls
                            .iter()
                            .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position)
                    })),
                    called(&group_calls, argument.receiver.as_deref()),
                ),
                // An attribute on a method maps a route; one on a type only supplies a prefix.
                Site::Attribute { name, position } if on_method => (
                    distinct(rules.iter().filter_map(|rule| {
                        rule.attributes
                            .iter()
                            .find(|mapped| names(&mapped.name, name) && mapped.argument == *position)
                    })),
                    Some(
                        owner
                            .as_deref()
                            .map_or_else(Vec::new, |owner| attributed(index, &group_attributes, owner)),
                    ),
                ),
                _ => continue,
            };

            if mapped.is_empty() {
                continue;
            }

            let outer = owner
                .as_deref()
                .map_or_else(|| Some(Vec::new()), |owner| grouped(index, &groups, owner));
>>>>>>> replace
<<<<<<< find
                .zip(inner)
                .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

            ends.push(End {
                place: index.place(&file.path, within, string.line),
                kind: EndKind::Route {
                    method: mapped.method.clone(),
                    path,
                },
            });
        }
    }

    ends
}

/// The types that supply a prefix: each type that implements or extends a group type rule's type, with
/// the value of its member the rule names, outermost first.
fn groups<'a>(index: &Index<'a>, group_types: &'a [GroupType]) -> Vec<Group<'a>> {
    let mut groups = Vec::new();

    for group_type in group_types {
        for file in index.files() {
            for relation in &file.relations {
                let is_type = index
=======
                .zip(inner)
                .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

            ends.extend(mapped.iter().map(|mapped| End {
                place: index.place(&file.path, within, string.line),
                kind: EndKind::Route {
                    method: mapped.method.clone(),
                    path: path.clone(),
                },
            }));
        }
    }

    ends
}

/// Each item once, in the order first given: a source or a mapping two rules both name is one.
fn distinct<'a, T: PartialEq>(items: impl IntoIterator<Item = &'a T>) -> Vec<&'a T> {
    let mut once: Vec<&T> = Vec::new();

    for item in items {
        if !once.contains(&item) {
            once.push(item);
        }
    }

    once
}

/// The types that supply a prefix: each type that implements or extends a group type rule's type, with
/// the value of its member the rule names, outermost first.
fn groups<'a>(index: &Index<'a>, group_types: &[&'a GroupType]) -> Vec<Group<'a>> {
    let mut groups = Vec::new();

    for &group_type in group_types {
        for file in index.files() {
            for relation in &file.relations {
                let is_type = index
>>>>>>> replace
<<<<<<< find

/// The prefixes the group calls along a receiver chain supply, outermost first; nothing when one of
/// them does not give the argument the rule names.
fn called<'a>(group_calls: &[rules::Argument], receiver: Option<&'a Receiver>) -> Option<Vec<&'a Value>> {
    let mut prefixes = Vec::new();
    let mut step = receiver;

=======

/// The prefixes the group calls along a receiver chain supply, outermost first; nothing when one of
/// them does not give the argument the rule names.
fn called<'a>(group_calls: &[&rules::Argument], receiver: Option<&'a Receiver>) -> Option<Vec<&'a Value>> {
    let mut prefixes = Vec::new();
    let mut step = receiver;

>>>>>>> replace
<<<<<<< find
}

/// The prefixes the attributes on a type supply to the routes of its methods.
fn attributed<'a>(index: &Index<'a>, group_attributes: &[rules::Argument], owner: &str) -> Vec<&'a Value> {
    index
        .files()
        .iter()
=======
}

/// The prefixes the attributes on a type supply to the routes of its methods.
fn attributed<'a>(index: &Index<'a>, group_attributes: &[&rules::Argument], owner: &str) -> Vec<&'a Value> {
    index
        .files()
        .iter()
>>>>>>> replace
```

```rust edit path=src/linking/names.rs
<<<<<<< find
//! How a name in a rule matches a symbol: one a file declares, or one a use names, resolved or not
//! (yak-graph spec RULE-1).
//!
//! A name with no namespace matches a symbol's simple name, and one with a namespace its full name; a
//! name with an arity matches only a symbol with that many type parameters or arguments. A use the
//! reader could not resolve matches a name with a namespace when it is written as the name, or is the
//! name once one of the namespaces its file brings in is put before it (yak-graph spec CS-3).
=======
//! How a name in a rule matches a symbol: one a file declares, or one a use names, resolved or not
//! (yak-graph spec RULE-1, RULE-10).
//!
//! A name with no namespace matches a symbol's simple name, and one with a qualifier a full name that is
//! the name or ends with a dot and the name, so `CommandType.StoredProcedure` matches
//! `System.Data.CommandType.StoredProcedure` and `Acme.Data.Run` does not match `Acme.DataRun`; a
//! name with an arity matches only a symbol with that many type parameters or arguments. A use the
//! reader could not resolve matches a name with a namespace when it is written as the name, or is the
//! name once one of the namespaces its file brings in is put before it (yak-graph spec CS-3).
>>>>>>> replace
<<<<<<< find
    arity_fits(name, declaration.arity)
        && match &name.qualifier {
            None => declaration.name == name.simple,
            Some(_) => declaration.full_name() == written(name),
        }
}

=======
    arity_fits(name, declaration.arity)
        && match &name.qualifier {
            None => declaration.name == name.simple,
            Some(_) => ends_with(&declaration.full_name(), &written(name)),
        }
}

>>>>>>> replace
<<<<<<< find

    match (&name.qualifier, &target.full) {
        (None, full) => last_part(full.as_deref().unwrap_or(target.name.as_str())) == name.simple,
        (Some(_), Some(full)) => *full == written(name),
        (Some(_), None) => {
            let wanted = written(name);

=======

    match (&name.qualifier, &target.full) {
        (None, full) => last_part(full.as_deref().unwrap_or(target.name.as_str())) == name.simple,
        (Some(_), Some(full)) => ends_with(full, &written(name)),
        (Some(_), None) => {
            let wanted = written(name);

>>>>>>> replace
<<<<<<< find
    }
}

/// Whether a symbol's arity is the one the rule's name gives, when it gives one.
fn arity_fits(name: &Name, arity: u32) -> bool {
    name.arity.is_none_or(|wanted| wanted == arity)
=======
    }
}

/// Whether a full name is the name wanted, or ends with a dot and the name wanted.
fn ends_with(full: &str, wanted: &str) -> bool {
    full.strip_suffix(wanted)
        .is_some_and(|before| before.is_empty() || before.ends_with('.'))
}

/// Whether a symbol's arity is the one the rule's name gives, when it gives one.
fn arity_fits(name: &Name, arity: u32) -> bool {
    name.arity.is_none_or(|wanted| wanted == arity)
>>>>>>> replace
```

- [ ] **Step 4: Run them and see them pass**

```bash
cargo test --release --locked --bins -- linking::
```

Expected: every test passes.

- [ ] **Step 5: Run the gates, format and commit**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
git add src/linking.rs src/linking
git commit -m "fix(graph): join a route to every rule's prefixes and match a name by its last parts"
```

Expected: every gate passes; the commit is made.

### Task 3: A change steps onto its own package only

**Implements:** IMP-7, TEST-7

**Test:** `cargo test --release --locked --bins -- impact::`

**Files:**
- Modify: `src/impact.rs`, `src/impact/walk.rs`, `src/impact/tests.rs`, `src/impact_command/text.rs`,
  `src/impact_command/document.rs`

**Interfaces:**
- Consumes: the facts' publications and package files (FACT-6).
- Produces: `Dependents`' step onto the one package a place is part of; the step's text "the package the
  step before is part of".

- [ ] **Step 1: Write the failing tests**

An npm workspace where a change in one package reaches its own `package.json` and not the other's, and a
private package's file that reaches none; a C# repository where a change in one project reaches its
project file, not another's, and a nested project that is not packed reaches none.

```rust edit path=src/impact/tests.rs
<<<<<<< find
//! What a change affects, through references, implementations and links, each place once at its
//! shortest chain, and what only an ambiguous link reaches (yak-graph spec IMP-1, IMP-3, IMP-4).

use super::{Affected, Answer, How, Question, Step, answer};
use crate::facts::{Ecosystem, Facts, File, Reference, Relation, SymbolKind, Target};
use crate::linking::sample::{declared, export, file, place, procedure, project, resolved, top_type};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State};

=======
//! What a change affects, through references, implementations and links, each place once at its
//! shortest chain, what only an ambiguous link reaches, and the one package a place is part of (yak-graph
//! spec IMP-1, IMP-3, IMP-4, IMP-7, TEST-7).

use super::{Affected, Answer, How, Question, Step, answer};
use crate::facts::{Dependency, Ecosystem, Facts, File, Reference, Relation, SymbolKind, Target};
use crate::linking::sample::{declared, export, file, place, procedure, project, resolved, top_type};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State};

>>>>>>> replace
<<<<<<< find
    );
}

#[test]
fn a_link_to_an_export_reaches_from_its_own_file_and_not_from_another_file_exporting_its_name() {
    let web = Facts {
=======
    );
}

/// The publication end of a package of the ecosystem and name given, which the file given publishes.
fn publication(project: &str, file: &str, ecosystem: Ecosystem, name: &str) -> End {
    End {
        place: place(project, file, None, 2),
        kind: EndKind::Publication {
            ecosystem,
            name: name.to_owned(),
            version: Some("1.0.0".to_owned()),
        },
    }
}

/// A package of the ecosystem and name given that the file given depends on.
fn dependency(file: &str, ecosystem: Ecosystem, name: &str) -> Dependency {
    Dependency {
        ecosystem,
        name: name.to_owned(),
        range: Some("1.0.0".to_owned()),
        file: file.to_owned(),
        line: 4,
    }
}

/// The places of the packages a change to the file given reaches, in the order of their places.
fn packages_reached(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str) -> Vec<Place> {
    ask(projects, graph, project, path, None)
        .affected
        .into_iter()
        .filter(|affected| {
            matches!(
                affected.chain.last(),
                Some(Step {
                    how: How::Published,
                    ..
                })
            )
        })
        .map(|affected| affected.place)
        .collect()
}

#[test]
fn a_change_reaches_only_the_package_of_the_workspace_folder_that_holds_its_file() {
    // A workspace whose root publishes a tool, with two published packages and a private one, which
    // the reader knows of by its dependency.
    let shop = Facts {
        files: vec![
            file("packages/a/src/a.ts"),
            file("packages/b/src/b.ts"),
            file("packages/c/src/c.ts"),
            file("tools/run.ts"),
        ],
        dependencies: vec![dependency("packages/c/package.json", Ecosystem::Npm, "@x/a")],
        ..Facts::default()
    };
    let projects = [project("acme/shop", &[], &shop)];
    let graph = Graph {
        ends: vec![
            publication("acme/shop", "package.json", Ecosystem::Npm, "@x/tools"),
            publication("acme/shop", "packages/a/package.json", Ecosystem::Npm, "@x/a"),
            publication("acme/shop", "packages/b/package.json", Ecosystem::Npm, "@x/b"),
        ],
        links: Vec::new(),
        unmatched: Vec::new(),
    };

    assert_eq!(
        packages_reached(&projects, &graph, "acme/shop", "packages/a/src/a.ts"),
        vec![place("acme/shop", "packages/a/package.json", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/shop", "tools/run.ts"),
        vec![place("acme/shop", "package.json", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/shop", "packages/c/src/c.ts"),
        Vec::new()
    );
}

#[test]
fn a_change_reaches_only_the_package_of_the_csharp_project_whose_folder_holds_its_file() {
    // Two C# projects that publish, and a test project under one of them, which publishes nothing and
    // is known by its package reference.
    let services = Facts {
        files: vec![
            file("Orders/Place.cs"),
            file("Orders/Tests/PlaceTests.cs"),
            file("Billing/Charge.cs"),
        ],
        dependencies: vec![dependency(
            "Orders/Tests/Tests.csproj",
            Ecosystem::NuGet,
            "Acme.Testing",
        )],
        ..Facts::default()
    };
    let projects = [project("acme/services", &[], &services)];
    let graph = Graph {
        ends: vec![
            publication("acme/services", "Orders/Orders.csproj", Ecosystem::NuGet, "Acme.Orders"),
            publication(
                "acme/services",
                "Billing/Billing.csproj",
                Ecosystem::NuGet,
                "Acme.Billing",
            ),
        ],
        links: Vec::new(),
        unmatched: Vec::new(),
    };

    assert_eq!(
        packages_reached(&projects, &graph, "acme/services", "Orders/Place.cs"),
        vec![place("acme/services", "Orders/Orders.csproj", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/services", "Orders/Tests/PlaceTests.cs"),
        Vec::new()
    );
}

#[test]
fn a_link_to_an_export_reaches_from_its_own_file_and_not_from_another_file_exporting_its_name() {
    let web = Facts {
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
cargo test --release --locked --bins -- impact::
```

Expected: the new tests fail: every package of the project is reached.

- [ ] **Step 3: Write the code**

```rust edit path=src/impact/walk.rs
<<<<<<< find
//! chain to reach a place is one of the shortest; each step takes its places in the order of the chains
//! that reach them, so of those it is the one whose places sort first.

use std::collections::BTreeMap;

use super::{How, Step, Symbols, at, order};
use crate::facts::SymbolKind;
use crate::linking::{EndKind, Graph, Place, Project, State};

/// Each place, with the places that depend on it directly and how.
pub struct Dependents {
    /// The places that depend on each place, and how.
    on: BTreeMap<Place, Vec<(Place, How)>>,
    /// The places of the packages each project publishes, by the project's id.
    published: BTreeMap<String, Vec<Place>>,
}

impl Dependents {
=======
//! chain to reach a place is one of the shortest; each step takes its places in the order of the chains
//! that reach them, so of those it is the one whose places sort first.

use std::collections::{BTreeMap, BTreeSet};

use super::{How, Step, Symbols, at, order};
use crate::facts::{Ecosystem, SymbolKind};
use crate::linking::{EndKind, Graph, Place, Project, State};

/// Each place, with the places that depend on it directly and how.
pub struct Dependents {
    /// The places that depend on each place, and how.
    on: BTreeMap<Place, Vec<(Place, How)>>,
    /// The places of the packages each project publishes, by the project's id, then by the file that
    /// publishes them.
    published: BTreeMap<String, BTreeMap<String, Vec<Place>>>,
    /// The package files each project's facts show, publishing or not, each with its ecosystem, by the
    /// project's id: a file that publishes or depends on a package.
    manifests: BTreeMap<String, BTreeSet<(Ecosystem, String)>>,
}

impl Dependents {
>>>>>>> replace
<<<<<<< find
        let mut dependents = Self {
            on: BTreeMap::new(),
            published: BTreeMap::new(),
        };
        // Each member that implements or overrides an interface or base member, with that member's place
        // and full name.
=======
        let mut dependents = Self {
            on: BTreeMap::new(),
            published: BTreeMap::new(),
            manifests: BTreeMap::new(),
        };
        // Each member that implements or overrides an interface or base member, with that member's place
        // and full name.
>>>>>>> replace
<<<<<<< find
            }
        }

        for end in &graph.ends {
            if matches!(end.kind, EndKind::Publication { .. }) {
                dependents
                    .published
                    .entry(end.place.project.clone())
                    .or_default()
                    .push(at(symbols, &end.place));
            }
        }

        dependents
    }

    /// The chain that reaches each place from the changed places: the shortest, and of those the one
=======
            }
        }

        dependents.packages(projects, symbols, graph);
        dependents
    }

    /// Reads each project's package files, publishing or not, from its facts, and the places of the
    /// packages each publishes, from the graph's publications.
    fn packages(&mut self, projects: &[Project<'_>], symbols: &BTreeMap<&str, Symbols<'_>>, graph: &Graph) {
        for project in projects {
            let facts = project.facts;

            self.manifests.entry(project.id.to_owned()).or_default().extend(
                facts
                    .published
                    .iter()
                    .map(|published| (published.ecosystem, published.file.clone()))
                    .chain(
                        facts
                            .dependencies
                            .iter()
                            .map(|dependency| (dependency.ecosystem, dependency.file.clone())),
                    ),
            );
        }

        for end in &graph.ends {
            if let EndKind::Publication { ecosystem, .. } = end.kind {
                self.published
                    .entry(end.place.project.clone())
                    .or_default()
                    .entry(end.place.file.clone())
                    .or_default()
                    .push(at(symbols, &end.place));
                self.manifests
                    .entry(end.place.project.clone())
                    .or_default()
                    .insert((ecosystem, end.place.file.clone()));
            }
        }
    }

    /// The chain that reaches each place from the changed places: the shortest, and of those the one
>>>>>>> replace
<<<<<<< find
    }

    /// The places that depend on a place directly, with how, in the order of their places, then of how:
    /// through its references, implementations and links, and the packages its project publishes, of
    /// which every place of the project is a part.
    fn of(&self, place: &Place) -> Vec<(Place, How)> {
        let packages = self
            .published
            .get(&place.project)
            .into_iter()
            .flatten()
            .filter(|package| *package != place)
            .map(|package| (package.clone(), How::Published));
        let mut found: Vec<(Place, How)> = self
=======
    }

    /// The places that depend on a place directly, with how, in the order of their places, then of how:
    /// through its references, implementations and links, and the packages that the one package it is
    /// part of publishes (yak-graph spec IMP-7).
    fn of(&self, place: &Place) -> Vec<(Place, How)> {
        let packages = self
            .packages_of(place)
            .into_iter()
            .filter(|package| *package != place)
            .map(|package| (package.clone(), How::Published));
        let mut found: Vec<(Place, How)> = self
>>>>>>> replace
<<<<<<< find
        found
    }

    /// Records that a place depends on another, and how; never on itself.
    fn add(&mut self, to: Place, from: Place, how: How) {
        if to != from {
=======
        found
    }

    /// The places of the packages that the one package a place is part of publishes: the package file
    /// of its file's ecosystem whose folder is the deepest that holds the file, as `package.json` for npm
    /// (the reading spec's PACK-1) and a `.csproj` for C# (yak-graph spec CS-2); none when that package
    /// publishes nothing, and never another package of the project (yak-graph spec IMP-7).
    fn packages_of(&self, place: &Place) -> Vec<&Place> {
        let ecosystem = ecosystem_of(&place.file);
        let holding: Vec<&str> = self
            .manifests
            .get(&place.project)
            .into_iter()
            .flatten()
            .filter(|(of, file)| *of == ecosystem && holds(folder(file), &place.file))
            .map(|(_, file)| file.as_str())
            .collect();
        let deepest = holding.iter().map(|file| folder(file).len()).max();
        let published = self.published.get(&place.project);

        holding
            .into_iter()
            .filter(|file| Some(folder(file).len()) == deepest)
            .filter_map(|file| published?.get(file))
            .flatten()
            .collect()
    }

    /// Records that a place depends on another, and how; never on itself.
    fn add(&mut self, to: Place, from: Place, how: How) {
        if to != from {
>>>>>>> replace
<<<<<<< find
fn keys(chain: &[Step]) -> impl Iterator<Item = ((&str, &str, u32, Option<&str>), &How)> {
    chain.iter().map(|step| (order(&step.place), &step.how))
}
=======
fn keys(chain: &[Step]) -> impl Iterator<Item = ((&str, &str, u32, Option<&str>), &How)> {
    chain.iter().map(|step| (order(&step.place), &step.how))
}

/// The ecosystem whose package a file is part of: `NuGet`'s for C#'s files, npm's for every other.
fn ecosystem_of(file: &str) -> Ecosystem {
    let extension = file
        .rsplit_once('/')
        .map_or(file, |(_, name)| name)
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());

    match extension.as_deref() {
        Some("cs" | "csproj" | "props") => Ecosystem::NuGet,
        _ => Ecosystem::Npm,
    }
}

/// The folder a file is in, from the project's root: the empty path for the root itself.
fn folder(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Whether a folder holds a file, at any depth.
fn holds(folder: &str, file: &str) -> bool {
    folder.is_empty() || file.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}
>>>>>>> replace
```

```rust edit path=src/impact.rs
<<<<<<< find
        /// Whether it is the one match, or one of several.
        state: State,
    },
    /// It is the place of the package that the project of the place before publishes.
    Published,
}

=======
        /// Whether it is the one match, or one of several.
        state: State,
    },
    /// It is the place of the package that the one package the place before is part of publishes
    /// (yak-graph spec IMP-7).
    Published,
}

>>>>>>> replace
```

```rust edit path=src/impact_command/text.rs
<<<<<<< find
            if *ambiguous { ", one of several matches" } else { "" }
        ),
        How::Link { kind, state } => format!("{} to the step before, {}", link(kind), linked(state)),
        How::Published => "the package the step before's project publishes".to_owned(),
    }
}

=======
            if *ambiguous { ", one of several matches" } else { "" }
        ),
        How::Link { kind, state } => format!("{} to the step before, {}", link(kind), linked(state)),
        How::Published => "the package the step before is part of".to_owned(),
    }
}

>>>>>>> replace
```

```rust edit path=src/impact_command/document.rs
<<<<<<< find
}

/// How a step's place was reached: `changed`, `reference`, `implements`, `through` an interface or base
/// member, a `link` of a kind and state, or `published` as the package a project publishes.
fn how(how: &How) -> Value {
    match how {
        How::Changed => json!({ "kind": "changed" }),
=======
}

/// How a step's place was reached: `changed`, `reference`, `implements`, `through` an interface or base
/// member, a `link` of a kind and state, or `published` as the package the step before is part of.
fn how(how: &How) -> Value {
    match how {
        How::Changed => json!({ "kind": "changed" }),
>>>>>>> replace
```

- [ ] **Step 4: Run them and see them pass**

```bash
cargo test --release --locked --bins -- impact::
```

Expected: every test passes.

- [ ] **Step 5: Run the gates, format and commit**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
git add src/impact.rs src/impact src/impact_command
git commit -m "fix(graph): step from a change onto its own package only"
```

Expected: every gate passes; the commit is made.

### Task 4: An `extends` target is found through a package's `exports`

**Implements:** EXT-1, TEST-7

**Test:** `cargo test --release --locked --test tsconfig`

**Files:**
- Modify: `src/tsconfig.rs`, `tests/tsconfig.test.rs`

**Interfaces:**
- Consumes: the workspace's packages and their `exports` (the reading spec's PACK-1), the import
  resolution's handling of `exports`, the file list.
- Produces: `extends` targets found through `exports`, or as a file with `.json` added when there are none,
  and read as a tsconfig whatever their name when listed and not data.

- [ ] **Step 1: Write the failing tests**

A pnpm workspace whose app's config extends `@acme/cfg/lib`, which `exports` serves as `./src/lib.json`
and which extends `./base.json`, a pattern under a `types` condition and a subpath it does not serve; and
a package with no `exports` whose `base.json` is found with `.json` added and keeps its kind in the list.

```rust edit path=tests/tsconfig.test.rs
<<<<<<< find
        );
    }
}
=======
        );
    }
}

#[test]
fn reads_a_config_a_workspace_package_serves_through_its_exports() {
    let project = Project::new("tsconfig-exports");

    project
        .write("package.json", r#"{ "name": "root", "private": true }"#)
        .write("pnpm-workspace.yaml", "packages:\n  - apps/*\n  - packages/*\n")
        .write(
            "packages/cfg/package.json",
            r#"{ "name": "@acme/cfg", "exports": { "./lib": "./src/lib.json", "./*": { "types": "./src/*.json" } } }"#,
        )
        .write("packages/cfg/src/lib.json", r#"{ "extends": "./base.json" }"#)
        .write(
            "packages/cfg/src/base.json",
            r#"{ "compilerOptions": { "paths": { "@shared/*": ["./shared/*"] } } }"#,
        )
        .write("packages/cfg/src/shared/util.ts", "export const util = 1;\n")
        .write("apps/web/package.json", r#"{ "name": "web" }"#)
        .write(
            "apps/web/tsconfig.json",
            r#"{ "extends": "@acme/cfg/lib", "include": ["src"] }"#,
        )
        .write("apps/web/src/main.ts", "import '@shared/util';\n")
        .commit();

    // The subpath is found through the package's `exports`, and the file it extends in turn is read as a
    // tsconfig though its name is not one's (spec EXT-1).
    let document = project.graph();

    assert_eq!(
        led(&document, "apps/web/src/main.ts", "@shared/util"),
        files("paths", &["packages/cfg/src/shared/util.ts"])
    );
    assert_eq!(notices(&document), ["no-hand-off-file"]);

    // A pattern key, through a condition other than `default`.
    project.write(
        "apps/web/tsconfig.json",
        r#"{ "extends": "@acme/cfg/base", "include": ["src"] }"#,
    );

    let document = project.graph();

    assert_eq!(
        led(&document, "apps/web/src/main.ts", "@shared/util"),
        files("paths", &["packages/cfg/src/shared/util.ts"])
    );

    // A subpath the `exports` does not name is a missing target, as before.
    project.write(
        "apps/web/tsconfig.json",
        r#"{ "extends": "@acme/cfg/other/deep", "include": ["src"] }"#,
    );

    assert!(
        stopped(&project.run(|_| {}))
            .starts_with("yak-analyzer: the tsconfig apps/web/tsconfig.json extends `@acme/cfg/other/deep`"),
    );
}

#[test]
fn reads_a_config_of_a_workspace_package_without_exports_with_json_added() {
    let project = Project::new("tsconfig-package-json");

    project
        .write(
            "package.json",
            r#"{ "name": "root", "private": true, "workspaces": ["apps/*", "packages/*"] }"#,
        )
        .write("packages/cfg/package.json", r#"{ "name": "@acme/cfg" }"#)
        .write(
            "packages/cfg/base.json",
            r#"{ "compilerOptions": { "paths": { "@shared/*": ["./shared/*"] } } }"#,
        )
        .write("packages/cfg/shared/util.ts", "export const util = 1;\n")
        .write(
            "apps/web/tsconfig.json",
            r#"{ "extends": "@acme/cfg/base", "include": ["src"] }"#,
        )
        .write("apps/web/src/main.ts", "import '@shared/util';\n")
        .commit();

    // With no `exports`, the subpath is a file of the package's folder, with `.json` added (spec EXT-1).
    let document = project.graph();

    assert_eq!(
        led(&document, "apps/web/src/main.ts", "@shared/util"),
        files("paths", &["packages/cfg/shared/util.ts"])
    );
    assert_eq!(notices(&document), ["no-hand-off-file"]);

    // The file keeps its kind in the list (spec LIST-6).
    let kind = document["files"]
        .as_array()
        .expect("a list of files")
        .iter()
        .find(|file| file["path"] == json!("packages/cfg/base.json"))
        .map(|file| file["kind"].clone());

    assert_eq!(kind, Some(json!("other")));
}
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
cargo test --release --locked --test tsconfig
```

Expected: the new tests fail: the target is looked for as `packages/cfg/lib`, which is not there.

- [ ] **Step 3: Write the code**

```rust edit path=src/tsconfig.rs
<<<<<<< find
//! tsconfig files: each one read, as JSON that may hold comments; which ones a file the analyzer reads
//! depends on; the one that governs a file, with its `paths` and `baseUrl`; and the `outDir` and
//! `rootDir` that MAP-1 maps build output back with (spec CFG-1 to CFG-4, RES-9, MAP-1, MAP-3, LIST-4,
//! LIST-8, LIST-9).
//!
//! `oxc_resolver` finds the config that governs a file, through `references` and `extends`, from a file
//! system of the analyzer's own. That file system answers only for the configs the analyzer read, each
=======
//! tsconfig files: each one read, as JSON that may hold comments; which ones a file the analyzer reads
//! depends on; the one that governs a file, with its `paths` and `baseUrl`; and the `outDir` and
//! `rootDir` that MAP-1 maps build output back with (spec CFG-1 to CFG-4, RES-9, MAP-1, MAP-3, LIST-4,
//! LIST-8, LIST-9; yak-graph spec EXT-1).
//!
//! `oxc_resolver` finds the config that governs a file, through `references` and `extends`, from a file
//! system of the analyzer's own. That file system answers only for the configs the analyzer read, each
>>>>>>> replace
<<<<<<< find
use crate::git::{self, Above};
use crate::notice::Notice;
use crate::packages::{Packages, misshapen};
use crate::scripts;
use crate::stop::{Fault, Stop};
use crate::tree::Tree;
=======
use crate::git::{self, Above};
use crate::notice::Notice;
use crate::packages::{Packages, misshapen};
use crate::resolve;
use crate::scripts;
use crate::stop::{Fault, Stop};
use crate::tree::Tree;
>>>>>>> replace
<<<<<<< find
    pub named_files: Vec<(String, String)>,
}

/// Reads every tsconfig in the list that is not data, and the configs above the root they extend. A
/// config that a file the analyzer reads depends on stops the run when it cannot be read, or when it
/// extends a file that should be read and is not there; any other is left out with a notice (spec
/// CFG-1, CFG-3, CFG-4). `packages` is there when the `package.json` files' fields hold their forms,
/// for an `extends` that names a workspace package. At the base, a config that would stop the run is
/// skipped with a notice instead, and governs nothing (dead-code spec COMMIT-4).
#[expect(
=======
    pub named_files: Vec<(String, String)>,
}

/// Reads every tsconfig in the list that is not data, and the configs they extend: above the root, or in
/// the list whatever their names (yak-graph spec EXT-1). A config that a file the analyzer reads depends
/// on stops the run when it cannot be read, or when it extends a file that should be read and is not
/// there; any other is left out with a notice (spec CFG-1, CFG-3, CFG-4). `packages` is there when the `package.json` files' fields hold their forms,
/// for an `extends` that names a workspace package. At the base, a config that would stop the run is
/// skipped with a notice instead, and governs nothing (dead-code spec COMMIT-4).
#[expect(
>>>>>>> replace
<<<<<<< find
        .filter(|file| file.kind == Kind::Tsconfig && !data.contains(&file.path))
        .map(|file| file.path.as_str())
        .collect();
    let mut parsed: BTreeMap<String, Result<Map<String, Value>, String>> = listed
        .iter()
        .map(|path| ((*path).to_owned(), parse(tree, path)))
=======
        .filter(|file| file.kind == Kind::Tsconfig && !data.contains(&file.path))
        .map(|file| file.path.as_str())
        .collect();
    // A file an `extends` names is read as a tsconfig whatever its name, when it is listed and not data;
    // its kind in the list does not change (spec EXT-1).
    let readable: BTreeSet<&str> = files
        .iter()
        .filter(|file| !data.contains(&file.path))
        .map(|file| file.path.as_str())
        .collect();
    let mut parsed: BTreeMap<String, Result<Map<String, Value>, String>> = listed
        .iter()
        .map(|path| ((*path).to_owned(), parse(tree, path)))
>>>>>>> replace
<<<<<<< find
    let finder = Finder {
        tree,
        listed: &listed,
        data,
        packages,
    };

    // The targets of each config read, with the text it wrote for each. A config above the root that one
    // extends is read when it is first named.
    let mut targets: BTreeMap<String, Targets> = BTreeMap::new();
    let mut waiting: Vec<String> = parsed.keys().cloned().collect();

=======
    let finder = Finder {
        tree,
        listed: &listed,
        readable: &readable,
        data,
        packages,
    };

    // The targets of each config read, with the text it wrote for each.
    let mut targets: BTreeMap<String, Targets> = BTreeMap::new();
    let mut waiting: Vec<String> = parsed.keys().cloned().collect();

>>>>>>> replace
<<<<<<< find
        for text in extends {
            let target = finder.extended(&path, &text)?;

            if let Target::Read(above) = &target
                && !parsed.contains_key(above)
            {
                parsed.insert(above.clone(), parse(tree, above));
                waiting.push(above.clone());
            }

            found.push((text, target));
=======
        for text in extends {
            let target = finder.extended(&path, &text)?;

            // A config above the root, or one whose name is not a tsconfig's, is read when it is first
            // named.
            if let Target::Read(named) = &target
                && !parsed.contains_key(named)
            {
                parsed.insert(named.clone(), parse(tree, named));
                waiting.push(named.clone());
            }

            found.push((text, target));
>>>>>>> replace
<<<<<<< find
/// Finds the targets of `extends` and `references`.
struct Finder<'a> {
    tree: &'a Tree,
    listed: &'a BTreeSet<&'a str>,
    data: &'a BTreeSet<String>,
    packages: Option<&'a Packages>,
}

impl Finder<'_> {
    /// What a config's `extends` names (spec CFG-3). A relative target is read when it is in the list,
    /// or, above the root, when it is a file of the work tree that git does not ignore; one that git
    /// ignores, or that is data, is left out, and one that is not there should be. A target in a
    /// workspace package is read; one in a package outside the project is left out.
    fn extended(&self, config: &str, text: &str) -> Result<Target, Stop> {
        if !(text.starts_with("./") || text.starts_with("../")) {
            return Ok(self.in_package(text));
=======
/// Finds the targets of `extends` and `references`.
struct Finder<'a> {
    tree: &'a Tree,
    /// The tsconfigs of the list that are not data.
    listed: &'a BTreeSet<&'a str>,
    /// Every file of the list that is not data, which an `extends` may name (spec EXT-1).
    readable: &'a BTreeSet<&'a str>,
    data: &'a BTreeSet<String>,
    packages: Option<&'a Packages>,
}

impl Finder<'_> {
    /// What a config's `extends` names (spec CFG-3, EXT-1). A relative target is read when it is in the
    /// list, whatever its name, or, above the root, when it is a file of the work tree that git does not
    /// ignore; one that git ignores, or that is data, is left out, and one that is not there should be. A
    /// target in a workspace package is read; one in a package outside the project is left out.
    fn extended(&self, config: &str, text: &str) -> Result<Target, Stop> {
        if !(text.starts_with("./") || text.starts_with("../")) {
            return Ok(self.in_package(text));
>>>>>>> replace
<<<<<<< find
            return Ok(Target::Missing(tried[0].clone()));
        }

        if let Some(found) = tried.iter().find(|candidate| self.listed.contains(candidate.as_str())) {
            return Ok(Target::Read(found.clone()));
        }

=======
            return Ok(Target::Missing(tried[0].clone()));
        }

        if let Some(found) = tried
            .iter()
            .find(|candidate| self.readable.contains(candidate.as_str()))
        {
            return Ok(Target::Read(found.clone()));
        }

>>>>>>> replace
<<<<<<< find
    }

    /// What an `extends` that is not a relative path names: a config in a workspace package, by the
    /// package's name and a path inside it, `tsconfig.json` where it names none (spec CFG-3).
    fn in_package(&self, text: &str) -> Target {
        let outside = Target::Without("which is not in the project");
        let segments = if text.starts_with('@') { 2 } else { 1 };
=======
    }

    /// What an `extends` that is not a relative path names: a config in a workspace package, by the
    /// package's name and a path inside it, `tsconfig.json` where it names none (spec CFG-3). The path is
    /// found through the package's `exports` as an import of it is, every condition taken; with no
    /// `exports`, it is a file of the package's folder, as written or with `.json` added (spec EXT-1).
    fn in_package(&self, text: &str) -> Target {
        let outside = Target::Without("which is not in the project");
        let segments = if text.starts_with('@') { 2 } else { 1 };
>>>>>>> replace
<<<<<<< find
        } else {
            normalized(folder, inside)
        };

        [path.clone(), format!("{path}.json")]
            .into_iter()
            .find(|candidate| self.listed.contains(candidate.as_str()))
            .map_or(Target::Missing(path), Target::Read)
    }

=======
        } else {
            normalized(folder, inside)
        };
        let candidates = match &package.exports {
            Some(exports) => exported(folder, exports, inside),
            None => vec![path.clone(), format!("{path}.json")],
        };

        candidates
            .into_iter()
            .find(|candidate| !is_above(candidate) && self.readable.contains(candidate.as_str()))
            .map_or(Target::Missing(path), Target::Read)
    }

>>>>>>> replace
<<<<<<< find
    named
}

/// The targets that are read, by path, but those skipped at the base.
fn read_targets(targets: Vec<(String, Target)>, skipped: &BTreeSet<String>) -> Vec<String> {
    targets
=======
    named
}

/// The files a package's `exports` serves for a subpath, from the root, as an import of the package
/// finds them: the key the subpath matches, each `*` filled in, every condition and every entry of a
/// list followed, in order (spec RES-6, EXT-1).
fn exported(folder: &str, exports: &Value, inside: &str) -> Vec<String> {
    let wanted = if inside.is_empty() {
        ".".to_owned()
    } else {
        format!("./{inside}")
    };
    let value = match exports
        .as_object()
        .filter(|keys| keys.keys().any(|key| key.starts_with('.')))
    {
        Some(map) => resolve::matched(map, &wanted),
        None => inside.is_empty().then_some((exports, None)),
    };
    let mut found = Vec::new();

    if let Some((value, star)) = value {
        served(folder, value, star, &mut found);
    }

    found
}

/// Each file a target of `exports` names, in order, into `found`.
fn served(folder: &str, value: &Value, star: Option<&str>, found: &mut Vec<String>) {
    match value {
        Value::String(target) => {
            if let Some(inside) = target.strip_prefix("./") {
                let inside = star.map_or_else(|| inside.to_owned(), |star| inside.replace('*', star));

                found.push(normalized(folder, &inside));
            }
        }
        Value::Array(list) => list.iter().for_each(|each| served(folder, each, star, found)),
        Value::Object(conditions) => conditions.values().for_each(|each| served(folder, each, star, found)),
        _ => {}
    }
}

/// The targets that are read, by path, but those skipped at the base.
fn read_targets(targets: Vec<(String, Target)>, skipped: &BTreeSet<String>) -> Vec<String> {
    targets
>>>>>>> replace
```

- [ ] **Step 4: Run them and see them pass**

```bash
cargo test --release --locked --test tsconfig
```

Expected: every test passes.

- [ ] **Step 5: Run the gates, format and commit**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
git add src/tsconfig.rs tests/tsconfig.test.rs
git commit -m "fix(read): find an extends target through its package's exports"
```

Expected: every gate passes; the commit is made.

### Task 5: An exported object's members, and a constant's value at a call

**Implements:** FACT-9, FACT-10, RULE-3a, IMP-8, TEST-7

**Test:** `cargo test --release --locked --bins -- imports:: strings:: readers::built_in linking::calls && cargo test --release --locked --test store --test proof`

**Files:**
- Modify: `src/imports.rs`, `src/imports/tests.rs`, `src/strings.rs`, `src/strings/tests.rs`,
  `src/readers/built_in.rs`, `src/readers/built_in/tests.rs`, `src/linking/calls.rs`,
  `src/linking/calls/tests.rs`, `src/pages.rs`, `tests/store.rs`, `tests/proof.rs`

**Interfaces:**
- Consumes: tasks 1 to 4; the built-in reader's imports, strings and facts.
- Produces: a symbol of kind member for each member of an exported object, references by member path,
  an object's references to its direct members (IMP-8), string uses whose value is worked out through
  imports (FACT-10), and an export source that takes its members' uses (RULE-3a); TEST-1's store with the
  shapes the check found.

- [ ] **Step 1: Write the failing tests**

Members split out of an exported object and read by path, values marked and worked out through a renamed
re-export and a template, an export source taking a member's value and not another export's; in the store,
the two packages of task 3, a front end whose call passes an exported member, whose impact reaches only
the places reading it or its objects; and TEST-1's three projects with the shapes the check found.

```rust edit path=src/imports/tests.rs
<<<<<<< find
//! Each place a script's code names an import's binding or one of its own exports, and the exports whose
//! declaration holds it (yak-graph spec FACT-1).

use super::{Named, Refer, read};
use crate::facts::{Argument, Target};
use crate::hand_off::rules::Position;
use crate::pages;

/// The places a script names things, read as the graph reads it.
=======
//! Each place a script's code names an import's binding or one of its own exports, and the exports whose
//! declaration holds it (yak-graph spec FACT-1).

use super::{Member, Named, Refer, read};
use crate::facts::{Argument, Target};
use crate::hand_off::rules::Position;
use crate::pages;

/// The places a script names things, read as the graph reads it.
>>>>>>> replace
<<<<<<< find
            name: name.map(str::to_owned),
        },
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        call: None,
    }
}

/// A place that names one of the script's own exports.
fn own(name: &str, line: usize, within: &[&str]) -> Refer {
    Refer {
        to: Named::Own(name.to_owned()),
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        call: None,
    }
}

/// A place as given, as the argument at the position given of a call of the name given.
fn argument(refer: Refer, call: &str, position: u32) -> Refer {
=======
            name: name.map(str::to_owned),
        },
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        call: None,
        members: Vec::new(),
    }
}

/// A place that names one of the script's own exports.
fn own(name: &str, line: usize, within: &[&str]) -> Refer {
    Refer {
        to: Named::Own(name.to_owned()),
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        call: None,
        members: Vec::new(),
    }
}

/// A place as given, with the members read off it by name.
fn reading(refer: Refer, members: &[&str]) -> Refer {
    Refer {
        members: members.iter().map(|name| (*name).to_owned()).collect(),
        ..refer
    }
}

/// A member of an exported object, by its path from the export, on its line.
fn member(name: &str, line: usize) -> Member {
    Member {
        name: name.to_owned(),
        line,
    }
}

/// A place as given, as the argument at the position given of a call of the name given.
fn argument(refer: Refer, call: &str, position: u32) -> Refer {
>>>>>>> replace
<<<<<<< find
            argument(import(2, Some("write"), 6, &["three"]), "GetItem", 1),
            argument(import(0, Some("GetItem"), 4, &["one"]), "bus.execute", 1),
            argument(import(0, Some("GetItem"), 5, &["two"]), "send", 0),
            import(0, Some("GetItem"), 5, &["two"]),
            import(0, Some("GetItem"), 6, &["three"]),
            import(0, Some("bus"), 4, &["one"]),
            argument(import(1, Some("ListItems"), 6, &["three"]), "GetItem", 0),
        ]
    );
}

=======
            argument(import(2, Some("write"), 6, &["three"]), "GetItem", 1),
            argument(import(0, Some("GetItem"), 4, &["one"]), "bus.execute", 1),
            argument(import(0, Some("GetItem"), 5, &["two"]), "send", 0),
            import(0, Some("GetItem"), 5, &["two"]),
            import(0, Some("GetItem"), 6, &["three"]),
            reading(import(0, Some("bus"), 4, &["one"]), &["execute"]),
            argument(import(1, Some("ListItems"), 6, &["three"]), "GetItem", 0),
        ]
    );
}

>>>>>>> replace
<<<<<<< find
    assert_eq!(
        pages::mdx(document).0.refers,
        vec![import(0, Some("Chart"), 4, &[]), import(1, None, 2, &[])]
    );
}
=======
    assert_eq!(
        pages::mdx(document).0.refers,
        vec![import(0, Some("Chart"), 4, &[]), import(1, None, 2, &[])]
    );
}

#[test]
fn records_each_member_of_an_exported_object_and_the_members_a_place_reads_off_a_binding() {
    let script = "import { Uri } from './uri';
import * as api from './uri';
export const Local = {
  a: { b: 'x' },
  'c-d': 'y',
  [key]: { e: 'z' },
  ...rest,
};
export function one() { return post(Uri.billing.run, Local.a.b); }
export function two() { const { billing } = Uri; return api.Uri.billing[key] + Uri!.other.x; }
";
    let read = read("src/api.ts", script, None, true).expect("the script parses");

    // A member whose key is computed, and a spread, are not split out (yak-graph spec FACT-9).
    assert_eq!(
        read.members,
        vec![member("Local.a", 4), member("Local.a.b", 4), member("Local.c-d", 5)]
    );
    assert_eq!(
        read.refers,
        vec![
            argument(reading(own("Local", 9, &["one"]), &["a", "b"]), "post", 1),
            argument(
                reading(import(0, Some("Uri"), 9, &["one"]), &["billing", "run"]),
                "post",
                0
            ),
            import(0, Some("Uri"), 10, &["two"]),
            reading(import(0, Some("Uri"), 10, &["two"]), &["other", "x"]),
            reading(import(1, Some("Uri"), 10, &["two"]), &["billing"]),
        ]
    );
}

#[test]
fn holds_a_place_in_a_member_by_the_innermost_member_of_an_exported_object() {
    let script = "import { base } from './base';
export const Uri = {
  billing: { run: `${base}/run`, other: 'x' },
};
";

    assert_eq!(
        refers("src/uri.ts", script),
        vec![import(0, Some("base"), 3, &["Uri.billing.run"])]
    );
}
>>>>>>> replace
```

```rust edit path=src/strings/tests.rs
<<<<<<< find
//! The strings a script uses, where, and with what value (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).

use std::fmt::Write;

use super::Text;
use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports;

/// The strings of a script, read as the graph reads it.
=======
//! The strings a script uses, where, and with what value (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).

use std::fmt::Write;

use super::{Imported, Part, Text, Worked};
use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports;

/// The strings of a script, read as the graph reads it.
>>>>>>> replace
<<<<<<< find
    Text {
        value,
        site,
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
    }
}

/// A constant.
fn constant(text: &str) -> Value {
=======
    Text {
        value,
        site,
        line,
        within: within.iter().map(|name| (*name).to_owned()).collect(),
        imported: None,
    }
}

/// A read of an import's export, and of the members read off it.
fn read(import: usize, name: &str, members: &[&str]) -> Imported {
    Imported {
        import,
        name: name.to_owned(),
        members: members.iter().map(|member| (*member).to_owned()).collect(),
    }
}

/// A constant.
fn constant(text: &str) -> Value {
>>>>>>> replace
<<<<<<< find
                8,
                &["load"]
            ),
            text(constant("api/items?all"), argument("fetch", 0), 9, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 10, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 11, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 12, &["load"]),
        ]
    );
}

=======
                8,
                &["load"]
            ),
            text(constant("api/items?all"), argument("fetch", 0), 9, &["load"]),
            text(Value::Unknown, argument("fetch", 0), 10, &["load"]),
            // The import's binding is marked, for the reader to work out (yak-graph spec FACT-10).
            Text {
                imported: Some(Worked::Unknown(Some(read(0, "remote", &[])))),
                ..text(Value::Unknown, argument("fetch", 0), 11, &["load"])
            },
            text(Value::Unknown, argument("fetch", 0), 12, &["load"]),
        ]
    );
}

>>>>>>> replace
<<<<<<< find
        vec![
            text(
                constant("items/{0}"),
                Site::Declared("items.byId".to_owned()),
                2,
                &["Uri"]
            ),
            text(constant("/items"), Site::Declared("items.list".to_owned()), 2, &["Uri"]),
            text(constant("/orders"), Site::Declared("ORDERS".to_owned()), 5, &["ORDERS"]),
            text(constant("kept"), Site::Declared("once".to_owned()), 6, &[]),
            text(constant("api/v1"), Site::Declared("base".to_owned()), 8, &["Client"]),
        ]
    );
=======
        vec![
            text(
                constant("items/{0}"),
                Site::Declared("items.byId".to_owned()),
                2,
                &["Uri.items.byId"]
            ),
            text(
                constant("/items"),
                Site::Declared("items.list".to_owned()),
                2,
                &["Uri.items.list"]
            ),
            text(constant("/orders"), Site::Declared("ORDERS".to_owned()), 5, &["ORDERS"]),
            text(constant("kept"), Site::Declared("once".to_owned()), 6, &[]),
            text(constant("api/v1"), Site::Declared("base".to_owned()), 8, &["Client"]),
        ]
    );
>>>>>>> replace
<<<<<<< find
                &["routes"]
            ),
        ]
    );
}
=======
                &["routes"]
            ),
        ]
    );
}

#[test]
fn marks_each_part_that_reads_an_import_with_the_read() {
    let script = "import { Uri, count } from './uri';
import * as api from './uri';
const run = Uri.billing.run;
export const load = () => {
  post(run);
  post(`${api.Base}/items/${id}`);
  post(api.Uri.other.x + '?all');
  post(count + 1);
  post(api);
};
";

    assert_eq!(
        strings("src/load.ts", script)
            .into_iter()
            .map(|found| (found.line, found.value, found.imported))
            .collect::<Vec<_>>(),
        vec![
            (
                5,
                Value::Unknown,
                Some(Worked::Unknown(Some(read(0, "Uri", &["billing", "run"]))))
            ),
            (
                6,
                template(&[None, Some("/items/"), None]),
                Some(Worked::Template(vec![
                    Part::Hole(Some(read(1, "Base", &[]))),
                    Part::Literal("/items/".to_owned()),
                    Part::Hole(None),
                ]))
            ),
            (
                7,
                template(&[None, Some("?all")]),
                Some(Worked::Template(vec![
                    Part::Hole(Some(read(1, "Uri", &["other", "x"]))),
                    Part::Literal("?all".to_owned()),
                ]))
            ),
            // A sum with no text in it, and a namespace passed whole, are known only at run time.
            (8, Value::Unknown, None),
            (9, Value::Unknown, None),
        ]
    );
}

#[test]
fn settles_each_read_with_the_value_found_for_it_and_leaves_the_rest_to_run_time() {
    let worked = Worked::Template(vec![
        Part::Hole(Some(read(0, "Base", &[]))),
        Part::Literal("/".to_owned()),
        Part::Hole(Some(read(0, "Uri", &["run"]))),
    ]);

    assert_eq!(
        worked.settled(&mut |imported| (imported.name == "Base").then(|| constant("api"))),
        template(&[Some("api/"), None])
    );
    assert_eq!(
        worked.settled(&mut |imported| Some(match imported.name.as_str() {
            "Base" => constant("api"),
            _ => template(&[Some("run/"), None]),
        })),
        template(&[Some("api/run/"), None])
    );
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).settled(&mut |_| Some(constant("x"))),
        constant("x")
    );
    assert_eq!(
        Worked::Unknown(Some(read(0, "Uri", &[]))).moved(2),
        Worked::Unknown(Some(read(2, "Uri", &[])))
    );
}
>>>>>>> replace
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find

use super::BuiltIn;
use crate::facts::{
    Argument, Dependency, Ecosystem, Entry, Facts, Published, Reference, Site, StringUse, Target, Unparsed, Value,
};
use crate::files::{File, Kind, Listing};
use crate::hand_off::rules::Position;
=======

use super::BuiltIn;
use crate::facts::{
    Argument, Dependency, Ecosystem, Entry, Facts, Piece, Published, Reference, Site, StringUse, Target, Unparsed,
    Value,
};
use crate::files::{File, Kind, Listing};
use crate::hand_off::rules::Position;
>>>>>>> replace
<<<<<<< find
                    "src/routes.ts.*@1".to_owned(),
                    "src/routes.ts.Uri@1".to_owned(),
                    "src/routes.ts.BASE@2".to_owned(),
                ]
            ),
        ]
=======
                    "src/routes.ts.*@1".to_owned(),
                    "src/routes.ts.Uri@1".to_owned(),
                    "src/routes.ts.BASE@2".to_owned(),
                    // Each member of an exported object is a symbol of its own (yak-graph spec FACT-9).
                    "src/routes.ts.Uri.items@1".to_owned(),
                    "src/routes.ts.Uri.items.byId@1".to_owned(),
                ]
            ),
        ]
>>>>>>> replace
<<<<<<< find
        vec![
            reference("src/api.ts.load", resolved("*", "src/api.ts.*"), 5),
            reference("src/api.ts.other", resolved("*", "src/api.ts.*"), 7),
            passed(
                reference("src/api.ts.load", resolved("Uri", "src/routes.ts.Uri"), 5),
                "get",
                0
            ),
=======
        vec![
            reference("src/api.ts.load", resolved("*", "src/api.ts.*"), 5),
            reference("src/api.ts.other", resolved("*", "src/api.ts.*"), 7),
            // A read of an exported object's member by its path names that member (yak-graph spec FACT-9).
            passed(
                reference(
                    "src/api.ts.load",
                    resolved("Uri.items.byId", "src/routes.ts.Uri.items.byId"),
                    5
                ),
                "get",
                0
            ),
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        api.strings,
        vec![
            used("src/api.ts.load", Value::Unknown, get(0), 5),
            used("src/api.ts.load", Value::Constant("/local".to_owned()), get(1), 5),
            used("src/api.ts.load", Value::Unknown, get(2), 5),
            used("src/api.ts.load", Value::Unknown, get(3), 5),
=======
    assert_eq!(
        api.strings,
        vec![
            // The member a call is given is worked out from the file it is imported from (yak-graph spec
            // FACT-10).
            used("src/api.ts.load", Value::Constant("items/{0}".to_owned()), get(0), 5),
            used("src/api.ts.load", Value::Constant("/local".to_owned()), get(1), 5),
            used("src/api.ts.load", Value::Unknown, get(2), 5),
            used("src/api.ts.load", Value::Unknown, get(3), 5),
>>>>>>> replace
<<<<<<< find
        routes.strings,
        vec![
            used(
                "src/routes.ts.Uri",
                Value::Constant("items/{0}".to_owned()),
                Site::Declared("items.byId".to_owned()),
                1
=======
        routes.strings,
        vec![
            used(
                "src/routes.ts.Uri.items.byId",
                Value::Constant("items/{0}".to_owned()),
                Site::Declared("items.byId".to_owned()),
                1
>>>>>>> replace
<<<<<<< find
        )
    );
}
=======
        )
    );
}

/// The facts of a front end whose route constants are members of an exported object, re-exported under
/// another name, and read by a call, a namespace, a destructuring and a computed key (yak-graph spec
/// FACT-9, FACT-10, IMP-8).
fn members_front_end(name: &str) -> Facts {
    let outcome = read(
        name,
        &[
            (
                "src/uri.ts",
                Kind::Script,
                "import { Base } from './base';
export const Uri = {
  billing: { run: `${Base}/run/report` },
                   other: { x: 'x/y' },
};
",
            ),
            (
                "src/base.ts",
                Kind::Script,
                "export const Base = 'billing';
",
            ),
            (
                "src/index.ts",
                Kind::Script,
                "export { Uri as Routes } from './uri';
",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Routes } from './index';
import * as all from './uri';
export const pay = () =>                  instance.post(Routes.billing.run, {});
export const peek = () => all.Uri.other.x;
export                  const pick = () => { const { billing } = all.Uri; return billing; };
export const keyed = (key)                  => send(all.Uri.billing[key]);
",
            ),
        ],
    );

    match outcome {
        Outcome::Read(facts) => facts,
        Outcome::Skipped(why) => panic!("the project is read: {why}"),
    }
}

/// The facts of a file that was read.
fn file_of<'f>(facts: &'f Facts, path: &str) -> &'f crate::facts::File {
    facts
        .files
        .iter()
        .find(|file| file.path == path)
        .expect("the file was read")
}

#[test]
fn makes_each_member_of_an_exported_object_a_symbol_its_object_depends_on_and_its_readers_reference() {
    let facts = members_front_end("built-in-members");
    let uri = file_of(&facts, "src/uri.ts");
    let pay = file_of(&facts, "src/pay.ts");

    assert_eq!(
        uri.declarations
            .iter()
            .map(|each| format!("{}@{}", each.full_name(), each.line))
            .collect::<Vec<_>>(),
        [
            "src/uri.ts.*@1",
            "src/uri.ts.Uri@2",
            "src/uri.ts.Uri.billing@3",
            "src/uri.ts.Uri.billing.run@3",
            "src/uri.ts.Uri.other@4",
            "src/uri.ts.Uri.other.x@4",
        ]
    );

    // The object depends on each member it holds (yak-graph spec IMP-8).
    for (within, member, line) in [
        ("src/uri.ts.Uri", "Uri.billing", 3),
        ("src/uri.ts.Uri.billing", "Uri.billing.run", 3),
        ("src/uri.ts.Uri", "Uri.other", 4),
        ("src/uri.ts.Uri.other", "Uri.other.x", 4),
    ] {
        assert!(
            uri.references.contains(&reference(
                within,
                resolved(member, &format!("src/uri.ts.{member}")),
                line
            )),
            "{member}: {:?}",
            uri.references
        );
    }

    // A read by the full path, through a renamed re-export or a namespace, names the member; a read of an
    // inner object, destructured or read with a computed key, names that object (yak-graph spec FACT-9).
    let named: Vec<(&str, &str)> = pay
        .references
        .iter()
        .filter_map(|each| Some((each.within.as_deref()?, each.to.full.as_deref()?)))
        .filter(|(_, full)| full.starts_with("src/uri.ts."))
        .collect();

    assert_eq!(
        named,
        [
            ("src/pay.ts.pay", "src/uri.ts.Uri.billing.run"),
            ("src/pay.ts.peek", "src/uri.ts.Uri.other.x"),
            ("src/pay.ts.pick", "src/uri.ts.Uri"),
            ("src/pay.ts.keyed", "src/uri.ts.Uri.billing"),
        ]
    );
}

#[test]
fn works_out_a_members_value_and_a_calls_argument_that_reads_it_through_imports() {
    let facts = members_front_end("built-in-member-values");
    let uri = file_of(&facts, "src/uri.ts");
    let pay = file_of(&facts, "src/pay.ts");
    let values = |within: &str| -> Vec<&Value> {
        pay.strings
            .iter()
            .filter(|used| used.within.as_deref() == Some(within))
            .map(|used| &used.value)
            .collect()
    };

    // A member's string is its own, its template's import worked out (yak-graph spec FACT-9, FACT-10).
    assert!(
        uri.strings
            .iter()
            .any(|used| used.within.as_deref() == Some("src/uri.ts.Uri.billing.run")
                && used.value == Value::Constant("billing/run/report".to_owned())),
        "{:?}",
        uri.strings
    );

    // The path the call is given is the member's value, worked out through the re-export; the reference
    // stays beside it. A member read with a computed key has no value to work out (yak-graph spec FACT-10).
    assert_eq!(
        values("src/pay.ts.pay"),
        [&Value::Constant("billing/run/report".to_owned())]
    );
    assert_eq!(values("src/pay.ts.keyed"), [&Value::Unknown]);
}

#[test]
fn leaves_a_value_to_run_time_where_the_files_an_import_leads_to_give_it_none() {
    let outcome = read(
        "built-in-no-value",
        &[
            (
                "src/uri.ts",
                Kind::Script,
                "export const Uri = { run: compute() };\nexport let Moved = 'a';\nMoved = 'b';\n",
            ),
            (
                "src/pay.ts",
                Kind::Script,
                "import { Uri, Moved } from './uri';\nimport { Gone } from 'unlisted';\nexport const pay = () => \
                 [post(Uri.run), post(Moved), post(Gone), post(`${Uri.missing}/x`)];\n",
            ),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let pay = facts
        .files
        .iter()
        .find(|file| file.path == "src/pay.ts")
        .expect("the file was read");

    assert_eq!(
        pay.strings.iter().map(|used| &used.value).collect::<Vec<_>>(),
        [
            &Value::Unknown,
            &Value::Unknown,
            &Value::Unknown,
            &Value::Template(vec![Piece::Hole, Piece::Literal("/x".to_owned())]),
        ]
    );
}
>>>>>>> replace
```

```rust edit path=src/linking/calls/tests.rs
<<<<<<< find
            call("src/client.ts", "loadItem", 6, get(), None),
            call("src/client.ts", "loadItem", 7, get(), None),
        ]
    );
}
=======
            call("src/client.ts", "loadItem", 6, get(), None),
            call("src/client.ts", "loadItem", 7, get(), None),
        ]
    );
}

#[test]
fn takes_the_string_values_of_every_member_under_an_export_and_of_no_other_object() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                export("Uri", 1),
                declared(SymbolKind::Member, "Uri", "billing", 2),
                declared(SymbolKind::Member, "Uri.billing", "run", 2),
                export("Labels", 4),
                declared(SymbolKind::Member, "Labels", "save", 5),
            ],
            strings: vec![
                value("Uri.billing.run", "billing.run", constant("billing/run/report"), 2),
                value("Uri", "count", constant("/count"), 3),
                value("Labels.save", "save", constant("Save"), 5),
            ],
            ..file("src/api/uri.ts")
        }],
        ..Facts::default()
    };

    // The member's string is the export's at any depth; another export's member is not (yak-graph spec
    // RULE-3a).
    assert_eq!(
        read(&facts, &json!({ "kind": "httpCall", "exports": [{ "name": "Uri" }] })),
        vec![
            call(
                "src/api/uri.ts",
                "Uri.billing.run",
                2,
                Method::Any,
                Some("billing/run/report")
            ),
            call("src/api/uri.ts", "Uri", 3, Method::Any, Some("/count")),
        ]
    );
}
>>>>>>> replace
```

```rust edit path=tests/store.rs
<<<<<<< find
//! Runs `impact` and `links` on stores of made-up projects, each a git repository of its own, read by the
//! built-in reader and by the C# and SQL readers this repository builds (yak-graph spec CMD-1 to CMD-4,
//! IMP-1 to IMP-5, SCOPE-1 to SCOPE-3, HO-4, AMD-2).

#[expect(
    dead_code,
=======
//! Runs `impact` and `links` on stores of made-up projects, each a git repository of its own, read by the
//! built-in reader and by the C# and SQL readers this repository builds (yak-graph spec CMD-1 to CMD-4,
//! IMP-1 to IMP-5, IMP-7, SCOPE-1 to SCOPE-3, HO-4, AMD-2, TEST-7).

#[expect(
    dead_code,
>>>>>>> replace
<<<<<<< find
    assert!(line["timings"]["print"].is_u64(), "{line}");
    assert!(line["timings"]["total"].is_u64(), "{line}");
}
=======
    assert!(line["timings"]["print"].is_u64(), "{line}");
    assert!(line["timings"]["total"].is_u64(), "{line}");
}

/// The files of an answer's places in the project given that a package publishes: each place reached
/// last as the package the step before is part of.
fn packages_reached(document: &Value, project: &str) -> Vec<String> {
    document["affected"]
        .as_array()
        .expect("a list")
        .iter()
        .filter(|affected| {
            affected["place"]["project"] == project
                && affected["chain"]
                    .as_array()
                    .and_then(|chain| chain.last())
                    .is_some_and(|step| step["how"] == json!({ "kind": "published" }))
        })
        .map(|affected| affected["place"]["file"].as_str().expect("a file").to_owned())
        .collect()
}

#[test]
fn a_change_in_one_workspace_package_reaches_its_package_and_not_the_other_one() {
    let shop = Project::new("store-workspace-packages");

    shop.write(
        "package.json",
        "{ \"name\": \"shop\", \"private\": true, \"version\": \"0.0.0\" }\n",
    )
    .write("pnpm-workspace.yaml", "packages:\n  - \"packages/*\"\n")
    .write(
        "packages/a/package.json",
        "{ \"name\": \"@x/a\", \"version\": \"1.0.0\", \"main\": \"src/a.ts\" }\n",
    )
    .write("packages/a/src/a.ts", "export const a = 1;\n")
    .write(
        "packages/b/package.json",
        "{ \"name\": \"@x/b\", \"version\": \"1.0.0\", \"main\": \"src/b.ts\" }\n",
    )
    .write("packages/b/src/b.ts", "export const b = 2;\n")
    .commit();

    let hand_off = store(&shop.home, &[member("acme/shop", &shop, &json!([]))], &[]);
    let document = printed(&run(
        &shop,
        "impact",
        &hand_off,
        &["--project", "acme/shop", "--path", "packages/a/src/a.ts", "--json"],
    ));

    assert_eq!(
        packages_reached(&document, "acme/shop"),
        ["packages/a/package.json"],
        "{document}"
    );
}

#[test]
fn a_change_in_one_csharp_project_reaches_its_package_and_not_another_projects() {
    let services = Project::new("store-csharp-packages");
    let csproj = |id: &str| {
        format!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
             <TargetFramework>net10.0</TargetFramework>\n    <PackageId>{id}</PackageId>\n  \
             </PropertyGroup>\n</Project>\n"
        )
    };

    services
        .write("Orders/Orders.csproj", &csproj("Acme.Orders"))
        .write(
            "Orders/Place.cs",
            "namespace Acme.Orders;\n\npublic class Place\n{\n    public int Run() => 1;\n}\n",
        )
        .write("Billing/Billing.csproj", &csproj("Acme.Billing"))
        .write(
            "Billing/Charge.cs",
            "namespace Acme.Billing;\n\npublic class Charge\n{\n    public int Run() => 2;\n}\n",
        )
        .commit();

    let hand_off = store(
        &services.home,
        &[member("acme/services", &services, &json!([]))],
        &[csharp()],
    );
    let document = printed(&run(
        &services,
        "impact",
        &hand_off,
        &["--project", "acme/services", "--path", "Orders/Place.cs", "--json"],
    ));

    assert_eq!(
        packages_reached(&document, "acme/services"),
        ["Orders/Orders.csproj"],
        "{document}"
    );
}

/// A store of one front end in a pnpm workspace, `acme/web`, whose app's tsconfig extends a shared config
/// a workspace package serves through its `exports`, and whose route constants are members of an exported
/// object, read by files that call, read and destructure them (yak-graph spec TEST-7).
fn members(name: &str) -> (Project, String) {
    let web = Project::new(name);

    web.write("package.json", r#"{ "name": "root", "private": true }"#)
        .write("pnpm-workspace.yaml", "packages:\n  - apps/*\n  - packages/*\n")
        .write(
            "packages/cfg/package.json",
            r#"{ "name": "@acme/cfg", "private": true, "exports": { "./lib": "./src/lib.json" } }"#,
        )
        .write("packages/cfg/src/lib.json", r#"{ "extends": "./base.json" }"#)
        .write(
            "packages/cfg/src/base.json",
            r#"{ "compilerOptions": { "strict": true } }"#,
        )
        .write("apps/web/package.json", r#"{ "name": "web", "private": true }"#)
        .write(
            "apps/web/tsconfig.json",
            r#"{ "extends": "@acme/cfg/lib", "include": ["src"] }"#,
        )
        .write(
            "apps/web/src/uri.ts",
            "export const Uri = {\n  billing: { run: 'billing/run/report' },\n  other: { x: 'x/y' },\n};\n",
        )
        .write(
            "apps/web/src/pay.ts",
            "import { Uri } from './uri';\n\nexport const pay = (instance) => instance.post(Uri.billing.run, {});\n",
        )
        .write(
            "apps/web/src/page.ts",
            "import { pay } from './pay';\n\nexport const page = (client) => pay(client);\n",
        )
        .write(
            "apps/web/src/other.ts",
            "import { Uri } from './uri';\n\nexport const other = () => fetch(Uri.other.x);\n",
        )
        .write(
            "apps/web/src/pick.ts",
            "import { Uri } from './uri';\n\nexport const pick = () => {\n  const { billing } = Uri;\n\n  \
             return billing;\n};\n",
        )
        .commit();

    let rules = json!([{
        "pack": "generic",
        "kind": "httpCall",
        "calls": [{ "name": "post", "method": "POST", "argument": 0 }]
    }]);
    let hand_off = store(&web.home, &[member("acme/web", &web, &rules)], &[]);

    (web, hand_off)
}

#[test]
fn a_call_given_an_exported_objects_member_is_a_call_end_of_its_value() {
    let (web, hand_off) = members("store-member-call");
    let document = printed(&run(&web, "links", &hand_off, &[]));
    let ends: Vec<&Value> = document["ends"]
        .as_array()
        .expect("a list of ends")
        .iter()
        .filter(|end| end["kind"] == "call")
        .collect();

    // The call passes `Uri.billing.run`, whose value the reader works out through the import, and the
    // app's TypeScript is read through the shared config the workspace package serves (yak-graph spec
    // FACT-9, FACT-10, EXT-1).
    assert_eq!(
        ends,
        [&json!({
            "place": {
                "project": "acme/web",
                "file": "apps/web/src/pay.ts",
                "symbol": "apps/web/src/pay.ts.pay",
                "line": 3
            },
            "kind": "call",
            "method": "POST",
            "path": "billing/run/report"
        })],
        "{document}"
    );
}

#[test]
fn a_change_to_an_exported_objects_member_reaches_only_the_places_that_read_it_or_its_objects() {
    let (web, hand_off) = members("store-member-impact");
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/web",
            "--path",
            "apps/web/src/uri.ts",
            "--symbol",
            "Uri.billing.run",
            "--json",
        ],
    ));
    let symbols = |list: &Value| -> Vec<String> {
        places(list)
            .into_iter()
            .filter_map(|(_, _, symbol)| symbol.as_str().map(str::to_owned))
            .collect()
    };

    // Nothing of the project is skipped: its tsconfig's `extends` is found (yak-graph spec EXT-1).
    assert_eq!(document["projects"][0]["skips"], json!([]), "{document}");
    assert_eq!(symbols(&document["changed"]), ["apps/web/src/uri.ts.Uri.billing.run"]);

    // The call that passes the member and its user, and the objects that hold the member with the
    // destructuring of one of them; never the reader of the other member (yak-graph spec IMP-8).
    let affected = symbols(&document["affected"]);

    for reached in [
        "apps/web/src/uri.ts.Uri",
        "apps/web/src/uri.ts.Uri.billing",
        "apps/web/src/pay.ts.pay",
        "apps/web/src/page.ts.page",
        "apps/web/src/pick.ts.pick",
    ] {
        assert!(affected.iter().any(|symbol| symbol == reached), "{reached}: {document}");
    }

    assert!(
        !affected
            .iter()
            .any(|symbol| symbol.starts_with("apps/web/src/other.ts")),
        "{document}"
    );
}
>>>>>>> replace
```

```rust edit path=tests/proof.rs
<<<<<<< find
            ("Acme.Api.Items.ItemRepository.Get".to_owned(), exact("procedure")),
            ("Acme.Api.Items.GetItemHandler.Handle".to_owned(), through.clone()),
            ("Acme.Api.Items.GetItemEndpoint.Map".to_owned(), exact("dispatch")),
            ("src/routes.ts.Routes".to_owned(), exact("http")),
            (last.to_owned(), json!({ "kind": "reference" })),
        ]
    };

    // The procedure's runner, its handler through the repository's interface, the endpoint that sends
    // the handler's query, the front end's route constant, and the two files that use it (TEST-1).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/item-page.ts")),
        chain("src/item-page.ts.itemPage")
=======
            ("Acme.Api.Items.ItemRepository.Get".to_owned(), exact("procedure")),
            ("Acme.Api.Items.GetItemHandler.Handle".to_owned(), through.clone()),
            ("Acme.Api.Items.GetItemEndpoint.Map".to_owned(), exact("dispatch")),
            ("src/routes.ts.Routes.items.byId".to_owned(), exact("http")),
            (last.to_owned(), json!({ "kind": "reference" })),
        ]
    };

    // The procedure's runner, its handler through the repository's interface, the endpoint that sends
    // the handler's query, the front end's route constant, a member of an exported object, and the two
    // files that use it (TEST-1, FACT-9).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/item-page.ts")),
        chain("src/item-page.ts.itemPage")
>>>>>>> replace
<<<<<<< find
    }
}

#[test]
fn a_second_api_declaring_the_same_route_makes_the_front_ends_call_ambiguous() {
    let proof = Proof::new("proof-ambiguous");
=======
    }
}

/// A C# project file that references the C# project given, in the same repository.
fn csproj_referencing(project: &str) -> String {
    format!(
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
         <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n  <ItemGroup>\n    \
         <ProjectReference Include=\"..\\{project}\\{project}.csproj\" />\n  </ItemGroup>\n</Project>\n"
    )
}

/// The billing store's three projects as the check on the motivating repositories found them (yak-graph
/// spec TEST-7), and its hand-off file: a front end in a pnpm workspace, an API of three C# projects in
/// one repository whose rules two packs state, and a database. Returns the front end, which the store's
/// commands run in.
fn billing(name: &str) -> (Project, String) {
    let web = Project::new(&format!("{name}-web"));
    let api = Project::new(&format!("{name}-api"));
    let db = Project::new(&format!("{name}-db"));

    // The app's tsconfig extends a shared config a workspace package serves through its `exports`, and
    // its route constants are members of an exported object, passed to a call by their path (EXT-1,
    // FACT-9, FACT-10).
    web.write("package.json", r#"{ "name": "billing-web", "private": true }"#)
        .write("pnpm-workspace.yaml", "packages:\n  - apps/*\n  - packages/*\n")
        .write(
            "packages/config/package.json",
            r#"{ "name": "@acme/config", "private": true, "exports": { "./base": "./src/base.json" } }"#,
        )
        .write(
            "packages/config/src/base.json",
            r#"{ "compilerOptions": { "strict": true } }"#,
        )
        .write("apps/web/package.json", r#"{ "name": "web", "private": true }"#)
        .write(
            "apps/web/tsconfig.json",
            r#"{ "extends": "@acme/config/base", "include": ["src"] }"#,
        )
        .write(
            "apps/web/src/uri.ts",
            "export const Uri = {\n  billing: { charge: 'billing/run/charge' },\n};\n",
        )
        .write(
            "apps/web/src/billing.ts",
            "import { Uri } from './uri';\n\nexport const charge = (client, amount: number) => \
             client.post(Uri.billing.charge, { amount });\n",
        )
        .commit();

    // The application's handler calls an interface whose result type comes from a repository outside the
    // store; the infrastructure implements it and runs the procedure; the API references only the
    // infrastructure, and its endpoint sends a parameter, changed with `with`, under a group type whose
    // prefix is a constant of another file (CS-5, CS-6, FACT-8, RULE-10).
    api.write("Application/Application.csproj", CSPROJ)
        .write(
            "Application/ILedger.cs",
            "using System.Threading.Tasks;\nusing Outside.Results;\n\nnamespace Acme.Billing.Application;\n\n\
             public interface ILedger\n{\n    Task<Outcome> Charge(int amount);\n}\n",
        )
        .write(
            "Application/Charge.cs",
            "namespace Acme.Billing.Application;\n\npublic record Charge(int Amount, int UserId);\n",
        )
        .write(
            "Application/ChargeHandler.cs",
            "using System.Threading;\nusing System.Threading.Tasks;\nusing Outside.Results;\n\n\
             namespace Acme.Billing.Application;\n\npublic class ChargeHandler(ILedger ledger) : \
             ICommandHandler<Charge, Outcome>\n{\n    public Task<Outcome> HandleAsync(Charge command, \
             CancellationToken ct) => ledger.Charge(command.Amount);\n}\n",
        )
        .write(
            "Infrastructure/Infrastructure.csproj",
            &csproj_referencing("Application"),
        )
        .write(
            "Infrastructure/Ledger.cs",
            "using System.Data;\nusing System.Threading.Tasks;\nusing Acme.Billing.Application;\nusing \
             Outside.Results;\n\nnamespace Acme.Billing.Infrastructure;\n\npublic class Ledger(IDbConnection \
             connection) : ILedger\n{\n    public Task<Outcome> Charge(int amount) => \
             connection.QuerySingleAsync<Outcome>(new CommandDefinition(\"[billing].[Charge]\", new { amount \
             }, commandType: CommandType.StoredProcedure));\n}\n",
        )
        .write("Api/Api.csproj", &csproj_referencing("Infrastructure"))
        .write(
            "Api/Tags.cs",
            "namespace Acme.Billing.Api;\n\npublic static class Tags\n{\n    public const string Billing = \
             \"billing\";\n}\n",
        )
        .write(
            "Api/Run/BillingEndpoints.cs",
            "namespace Acme.Billing.Api.Run;\n\npublic class BillingEndpoints : IEndpointGroup\n{\n    public \
             string GroupPrefix => Tags.Billing;\n}\n",
        )
        .write(
            "Api/Run/ChargeEndpoint.cs",
            "using System.Threading;\nusing System.Threading.Tasks;\nusing Outside.Results;\n\nnamespace \
             Acme.Billing.Api.Run;\n\npublic class ChargeEndpoint\n{\n    public void \
             Map(IEndpointRouteBuilder builder) => builder.MapPost(\"/run/charge\", HandleAsync);\n\n    \
             private static Task<Outcome> HandleAsync(Application.Charge item, IMediator mediator, \
             CancellationToken ct) => mediator.SendCommandAsync(item with { UserId = 1 }, ct);\n}\n",
        )
        .commit();

    db.write(
        "Procedures/Charge.sql",
        "CREATE PROCEDURE [billing].[Charge]\n    @Amount INT\nAS\nBEGIN\n    SELECT @Amount AS Amount;\nEND\n",
    )
    .commit();

    // A generic pack states the framework's calls, and the organization's pack its group type and its
    // mediator (RULE-7, RULE-9). The front end's rule names the call and the object of route constants
    // both, so the call is an end of its own and the member it passes is one too (RULE-3, RULE-3a).
    let web_rules = json!([{
        "pack": "generic",
        "kind": "httpCall",
        "exports": [{ "name": "Uri" }],
        "calls": [{ "name": "post", "method": "POST", "argument": 0 }]
    }]);
    let api_rules = json!([
        {
            "pack": "generic",
            "kind": "httpRoute",
            "calls": [{ "name": "MapPost", "method": "POST", "argument": 0 }]
        },
        { "pack": "generic", "kind": "procedure", "calls": [{ "name": "CommandDefinition", "argument": 0 }] },
        {
            "pack": "acme",
            "kind": "httpRoute",
            "groupTypes": [{ "implements": "IEndpointGroup", "member": "GroupPrefix", "joins": "namespace" }]
        },
        {
            "pack": "acme",
            "kind": "dispatch",
            "handler": "ICommandHandler`2",
            "message": 0,
            "sends": ["SendCommandAsync"],
            "handles": ["HandleAsync"]
        }
    ]);
    let hand_off = store(
        &web.home,
        &[
            member("acme/billing-web", &web, &web_rules),
            member("acme/billing-api", &api, &api_rules),
            member("acme/billing-db", &db, &json!([])),
        ],
        &[csharp(), sql()],
    );

    (web, hand_off)
}

#[test]
fn the_procedures_impact_reaches_the_route_constant_in_the_shapes_the_check_found_every_link_exact() {
    let (web, hand_off) = billing("proof-billing");
    let answer = printed(&run(
        &web,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/billing-db",
            "--path",
            "Procedures/Charge.sql",
            "--json",
        ],
    ));
    let through = json!({ "kind": "through", "member": "Acme.Billing.Application.ILedger.Charge", "ambiguous": false });

    // The procedure's runner; the handler, through an interface implemented in another C# project with a
    // result type from outside the store; the endpoint that sends the handler's message as a parameter;
    // the endpoint's map, which names it; and the front end's call, whose route joins the other pack's
    // group type's prefix (TEST-1, TEST-7).
    assert_eq!(
        steps(affected_at(&answer, "acme/billing-web", "apps/web/src/billing.ts")),
        [
            ("billing.Charge".to_owned(), json!({ "kind": "changed" })),
            (
                "Acme.Billing.Infrastructure.Ledger.Charge".to_owned(),
                exact("procedure")
            ),
            ("Acme.Billing.Application.ChargeHandler.HandleAsync".to_owned(), through),
            (
                "Acme.Billing.Api.Run.ChargeEndpoint.HandleAsync".to_owned(),
                exact("dispatch")
            ),
            (
                "Acme.Billing.Api.Run.ChargeEndpoint.Map".to_owned(),
                json!({ "kind": "reference" })
            ),
            ("apps/web/src/billing.ts.charge".to_owned(), exact("http")),
        ],
        "{answer}"
    );

    // The route constant the call passes is reached too, by its own link: a member of the export the
    // rule names (FACT-9, RULE-3a).
    assert!(
        places(&answer["affected"]).contains(&(
            "acme/billing-web".to_owned(),
            "apps/web/src/uri.ts".to_owned(),
            json!("apps/web/src/uri.ts.Uri.billing.charge")
        )),
        "{answer}"
    );

    // No step of any chain crosses a link that is not exact.
    for affected in answer["affected"].as_array().expect("a list") {
        for (_, how) in steps(affected) {
            assert!(how["kind"] != "link" || how["state"]["state"] == "exact", "{affected}");
        }
    }
}

#[test]
fn a_second_api_declaring_the_same_route_makes_the_front_ends_call_ambiguous() {
    let proof = Proof::new("proof-ambiguous");
>>>>>>> replace
<<<<<<< find
    let hand_off = proof.hand_off(&[member("acme/admin", &admin, &api_rules())], csharp());
    let routes: Vec<_> = links_of(&proof.links(&hand_off))
        .into_iter()
        .filter(|(from, _, kind, _)| from == "acme/web src/routes.ts.Routes" && kind == "http")
        .collect();
    let ambiguous = |to: &str| {
        (
            "acme/web src/routes.ts.Routes".to_owned(),
            to.to_owned(),
            "http".to_owned(),
            "ambiguous".to_owned(),
=======
    let hand_off = proof.hand_off(&[member("acme/admin", &admin, &api_rules())], csharp());
    let routes: Vec<_> = links_of(&proof.links(&hand_off))
        .into_iter()
        .filter(|(from, _, kind, _)| from.starts_with("acme/web src/routes.ts.Routes.") && kind == "http")
        .collect();
    let ambiguous = |to: &str| {
        (
            "acme/web src/routes.ts.Routes.items.byId".to_owned(),
            to.to_owned(),
            "http".to_owned(),
            "ambiguous".to_owned(),
>>>>>>> replace
<<<<<<< find
            ambiguous("acme/admin Acme.Admin.ItemEndpoints.Map"),
            ambiguous("acme/api Acme.Api.Items.GetItemEndpoint.Map"),
            (
                "acme/web src/routes.ts.Routes".to_owned(),
                "acme/api Acme.Api.Stock.StockController.List".to_owned(),
                "http".to_owned(),
                "exact".to_owned(),
=======
            ambiguous("acme/admin Acme.Admin.ItemEndpoints.Map"),
            ambiguous("acme/api Acme.Api.Items.GetItemEndpoint.Map"),
            (
                "acme/web src/routes.ts.Routes.stock.list".to_owned(),
                "acme/api Acme.Api.Stock.StockController.List".to_owned(),
                "http".to_owned(),
                "exact".to_owned(),
>>>>>>> replace
<<<<<<< find
    // `[HttpGet]` under `[Route("api/stock")]` is `GET api/stock`, which the front end's constant matches
    // (RULE-8).
    assert!(links_of(&proof.links(&hand_off)).contains(&(
        "acme/web src/routes.ts.Routes".to_owned(),
        "acme/api Acme.Api.Stock.StockController.List".to_owned(),
        "http".to_owned(),
        "exact".to_owned(),
=======
    // `[HttpGet]` under `[Route("api/stock")]` is `GET api/stock`, which the front end's constant matches
    // (RULE-8).
    assert!(links_of(&proof.links(&hand_off)).contains(&(
        "acme/web src/routes.ts.Routes.stock.list".to_owned(),
        "acme/api Acme.Api.Stock.StockController.List".to_owned(),
        "http".to_owned(),
        "exact".to_owned(),
>>>>>>> replace
<<<<<<< find
            .as_array()
            .expect("a list of unmatched ends")
            .iter()
            .filter(|unmatched| unmatched["end"]["place"]["symbol"] == "src/routes.ts.Routes")
            .map(|unmatched| unmatched["unknown"].clone())
            .collect();

=======
            .as_array()
            .expect("a list of unmatched ends")
            .iter()
            .filter(|unmatched| {
                unmatched["end"]["place"]["symbol"]
                    .as_str()
                    .is_some_and(|symbol| symbol.starts_with("src/routes.ts.Routes."))
            })
            .map(|unmatched| unmatched["unknown"].clone())
            .collect();

>>>>>>> replace
<<<<<<< find
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // 500 places, the affected ones first, and how many of each were left out: the 519 affected places
    // fill it, so the two that may be affected are left out (IMP-6).
    assert_eq!(answer["cut"], json!({ "affected": 19, "possible": 2 }));
    assert_eq!(answer["affected"].as_array().map(Vec::len), Some(500));
    assert_eq!(answer["possible"], json!([]));
}
=======
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // 500 places, the affected ones first, and how many of each were left out: the 521 affected places,
    // with the route constant's objects that hold its member (IMP-8), fill it, so the two that may be
    // affected are left out (IMP-6).
    assert_eq!(answer["cut"], json!({ "affected": 21, "possible": 2 }));
    assert_eq!(answer["affected"].as_array().map(Vec::len), Some(500));
    assert_eq!(answer["possible"], json!([]));
}
>>>>>>> replace
```

- [ ] **Step 2: Run them and see them fail**

```bash
cargo test --release --locked --bins -- imports:: strings:: readers::built_in linking::calls
```

Expected: it fails: `Read` has no `members`, and `Text` no `imported`.

- [ ] **Step 3: Write the code**

```rust edit path=src/imports.rs
<<<<<<< find
use oxc_ast::ast::{
    Argument, BindingIdentifier, BindingPattern, CallExpression, Declaration, ExportAllDeclaration,
    ExportDefaultDeclarationKind, ExportFromDeclaration, Expression, ImportDeclaration, ImportDeclarationSpecifier,
    ImportExpression, JSXMemberExpressionObject, ModuleExportName, ObjectPattern, Program, Statement, StringLiteral,
    TSImportEqualsDeclaration, TSImportType, TSImportTypeQualifier, TSModuleReference, TSTypeName, UnaryOperator,
    VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_parser::config::RuntimeParserConfig;
use oxc_semantic::{NodeId, Semantic, SemanticBuilder, SymbolId};
use oxc_span::{GetSpan, SourceType, Span};

use crate::duplication::Lens;
=======
use oxc_ast::ast::{
    Argument, BindingIdentifier, BindingPattern, CallExpression, Declaration, ExportAllDeclaration,
    ExportDefaultDeclarationKind, ExportFromDeclaration, Expression, ImportDeclaration, ImportDeclarationSpecifier,
    ImportExpression, JSXMemberExpressionObject, ModuleExportName, ObjectExpression, ObjectPattern, ObjectPropertyKind,
    Program, PropertyKey, PropertyKind, Statement, StringLiteral, TSImportEqualsDeclaration, TSImportType,
    TSImportTypeQualifier, TSModuleReference, TSTypeName, UnaryOperator, VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_parser::config::RuntimeParserConfig;
use oxc_semantic::{AstNodes, NodeId, Semantic, SemanticBuilder, SymbolId};
use oxc_span::{GetSpan, SourceType, Span};

use crate::duplication::Lens;
>>>>>>> replace
<<<<<<< find
    pub refers: Vec<Refer>,
    /// The strings its code uses, and where, where its facts are read (yak-graph spec FACT-1, FACT-4).
    pub strings: Vec<Text>,
}

/// One place a script's code names an import's binding, or one of the script's own exports (yak-graph
=======
    pub refers: Vec<Refer>,
    /// The strings its code uses, and where, where its facts are read (yak-graph spec FACT-1, FACT-4).
    pub strings: Vec<Text>,
    /// The members of its exported object literals, at any depth, each once, where its facts are read
    /// (yak-graph spec FACT-9).
    pub members: Vec<Member>,
}

/// A member of an exported object literal, a symbol of its own (yak-graph spec FACT-9).
#[derive(Debug, PartialEq, Eq)]
pub struct Member {
    /// Its path from the export, the export's name first, as `Uri.billing.run`.
    pub name: String,
    /// The line its key is on, counted from one.
    pub line: usize,
}

/// One place a script's code names an import's binding, or one of the script's own exports (yak-graph
>>>>>>> replace
<<<<<<< find
    pub to: Named,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The script's own exports whose declaration holds it; none when it lies outside every one.
    pub within: Vec<String>,
    /// When it is an argument of a call, that call.
    pub call: Option<Call>,
}

/// What a place in a script's code names.
=======
    pub to: Named,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The script's own exports whose declaration holds it, each as the innermost member of an exported
    /// object that holds it where one does; none when it lies outside every one (yak-graph spec FACT-9).
    pub within: Vec<String>,
    /// When it is an argument of a call, that call.
    pub call: Option<Call>,
    /// The members read off it by name, one after another, as `billing` and `run` in `Uri.billing.run`;
    /// for a namespace, those after the export read off it (yak-graph spec FACT-9).
    pub members: Vec<String>,
}

/// What a place in a script's code names.
>>>>>>> replace
<<<<<<< find

impl Holders {
    /// The names of the exports whose declaration holds the offset given, each once, in the order of the
    /// exports.
    pub fn of(&self, offset: u32) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();

=======

impl Holders {
    /// The names of the exports whose declaration holds the offset given, each once, in the order of the
    /// exports; where a member of an exported object holds it, the innermost such member in place of its
    /// export (yak-graph spec FACT-9).
    pub fn of(&self, offset: u32) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();

>>>>>>> replace
<<<<<<< find
        }

        names
    }
}

=======
        }

        names
            .iter()
            .filter(|name| {
                !names.iter().any(|other| {
                    other
                        .strip_prefix(name.as_str())
                        .is_some_and(|rest| rest.starts_with('.'))
                })
            })
            .cloned()
            .collect()
    }
}

>>>>>>> replace
<<<<<<< find
                    line,
                    within: Vec::new(),
                    call: None,
                }),
        );
    }
=======
                    line,
                    within: Vec::new(),
                    call: None,
                    members: Vec::new(),
                }),
        );
    }
>>>>>>> replace
<<<<<<< find
        loads: Vec::new(),
        holders: Vec::new(),
        named: Vec::new(),
    };

    finder.visit_program(&parsed.program);
=======
        loads: Vec::new(),
        holders: Vec::new(),
        named: Vec::new(),
        members: Vec::new(),
    };

    finder.visit_program(&parsed.program);
>>>>>>> replace
<<<<<<< find
    finder.used();

    let holders = Holders(std::mem::take(&mut finder.holders));
    let (refers, strings) = if facts {
        let refers = std::mem::take(&mut finder.named)
            .into_iter()
            .map(|(to, offset, call)| Refer {
                to,
                line: lines.at(offset),
                within: holders.of(offset),
                call,
            })
            .collect();

        (refers, strings::find(&parsed.program, &semantic, &lines, &holders))
    } else {
        (Vec::new(), Vec::new())
    };

    // The functions are found and scored in the same parse (complexity spec FN-3), and the statements
=======
    finder.used();

    let holders = Holders(std::mem::take(&mut finder.holders));
    let (refers, strings, members) = if facts {
        let refers = std::mem::take(&mut finder.named)
            .into_iter()
            .map(|(to, offset, call, members)| Refer {
                to,
                line: lines.at(offset),
                within: holders.of(offset),
                call,
                members,
            })
            .collect();
        let imported = finder
            .bound
            .iter()
            .map(|(symbol, import, name)| (*symbol, (*import, finder.imports[*import].names[*name].name.clone())))
            .collect();

        (
            refers,
            strings::find(&parsed.program, &semantic, &lines, &holders, &imported),
            std::mem::take(&mut finder.members),
        )
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };

    // The functions are found and scored in the same parse (complexity spec FN-3), and the statements
>>>>>>> replace
<<<<<<< find
        lists,
        refers,
        strings,
    })
}

=======
        lists,
        refers,
        strings,
        members,
    })
}

>>>>>>> replace
<<<<<<< find
    /// FACT-1).
    holders: Vec<(Span, String)>,
    /// Each place the code names an import's binding or an own export, by its offset, with the call it
    /// is an argument of (yak-graph spec FACT-1).
    named: Vec<(Named, u32, Option<Call>)>,
}

/// What the uses of what an `import()` or a `require()` loads read off it (spec DYN-1, DYN-2).
=======
    /// FACT-1).
    holders: Vec<(Span, String)>,
    /// Each place the code names an import's binding or an own export, by its offset, with the call it
    /// is an argument of and the members read off it by name (yak-graph spec FACT-1, FACT-9).
    named: Vec<(Named, u32, Option<Call>, Vec<String>)>,
    /// The members of the exported object literals (yak-graph spec FACT-9).
    members: Vec<Member>,
}

/// What the uses of what an `import()` or a `require()` loads read off it (spec DYN-1, DYN-2).
>>>>>>> replace
<<<<<<< find
                    Named::Own(name.clone()),
                    nodes.kind(reference.node_id()).span().start,
                    strings::argument_of(nodes, reference.node_id()),
                ));
            }
        }

        if let Some(export) = found.iter_mut().find(|export| export.name == name) {
            export.is_type &= is_type;
            export.used_in_file |= used_in_file;
=======
                    Named::Own(name.clone()),
                    nodes.kind(reference.node_id()).span().start,
                    strings::argument_of(nodes, reference.node_id()),
                    read_off(nodes, reference.node_id(), 0),
                ));
            }
        }

        // Each member of an exported object literal is a symbol of its own (yak-graph spec FACT-9).
        if let Some(symbol) = symbol
            && let AstKind::VariableDeclarator(declarator) = nodes.kind(scoping.symbol_declaration(symbol))
            && declarator.id.get_binding_identifier().is_some()
            && let Some(Expression::ObjectExpression(object)) =
                declarator.init.as_ref().map(Expression::get_inner_expression)
        {
            self.object_members(object, &name);
        }

        if let Some(export) = found.iter_mut().find(|export| export.name == name) {
            export.is_type &= is_type;
            export.used_in_file |= used_in_file;
>>>>>>> replace
<<<<<<< find
        }
    }

    /// Records what each import's bindings are used for: a named or default binding uses its export
    /// where the script refers to it, in code or in a type; a namespace's binding, and the binding of
    /// `import name = require('…')`, uses the member read off it, and every export where it is referred
=======
        }
    }

    /// Records the members of an object literal an export holds, each named by its path from the export, and
    /// the code of each as its holder; an object a member holds is followed in turn. A member whose key is
    /// computed, or is not a name or a string, is not one (yak-graph spec FACT-9).
    fn object_members(&mut self, object: &ObjectExpression<'a>, path: &str) {
        for property in &object.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                continue;
            };

            if property.computed || property.kind != PropertyKind::Init {
                continue;
            }

            let key = match &property.key {
                PropertyKey::StaticIdentifier(identifier) => identifier.name.to_string(),
                PropertyKey::StringLiteral(literal) => Self::text(literal),
                _ => continue,
            };
            let named = format!("{path}.{key}");

            if self.members.iter().all(|earlier| earlier.name != named) {
                self.members.push(Member {
                    name: named.clone(),
                    line: self.lines.at(property.span.start),
                });
            }

            self.holders.push((property.span, named.clone()));

            if let Expression::ObjectExpression(inner) = property.value.get_inner_expression() {
                self.object_members(inner, &named);
            }
        }
    }

    /// Records what each import's bindings are used for: a named or default binding uses its export
    /// where the script refers to it, in code or in a type; a namespace's binding, and the binding of
    /// `import name = require('…')`, uses the member read off it, and every export where it is referred
>>>>>>> replace
<<<<<<< find
                } else {
                    Some(imported.clone())
                };

                self.named.push((
                    Named::Import {
=======
                } else {
                    Some(imported.clone())
                };
                // A namespace's first member is the export it reads.
                let skip = usize::from(imported == EVERY && used_name.is_some());

                self.named.push((
                    Named::Import {
>>>>>>> replace
<<<<<<< find
                    },
                    nodes.kind(node).span().start,
                    strings::argument_of(nodes, node),
                ));

                if uses.iter().all(|earlier| earlier.name != used_name) {
=======
                    },
                    nodes.kind(node).span().start,
                    strings::argument_of(nodes, node),
                    read_off(nodes, node, skip),
                ));

                if uses.iter().all(|earlier| earlier.name != used_name) {
>>>>>>> replace
<<<<<<< find
                    Named::Import { import, name: None },
                    self.semantic.nodes().kind(node).span().start,
                    strings::argument_of(self.semantic.nodes(), node),
                ));
                continue;
            }
=======
                    Named::Import { import, name: None },
                    self.semantic.nodes().kind(node).span().start,
                    strings::argument_of(self.semantic.nodes(), node),
                    Vec::new(),
                ));
                continue;
            }
>>>>>>> replace
<<<<<<< find
                    },
                    offset,
                    call,
                ));

                let uses = &mut self.imports[import].uses;
=======
                    },
                    offset,
                    call,
                    Vec::new(),
                ));

                let uses = &mut self.imports[import].uses;
>>>>>>> replace
<<<<<<< find
    }
}

/// Whether an expression is the reference with the node given.
fn is_reference(expression: &Expression<'_>, reference: NodeId) -> bool {
    matches!(expression, Expression::Identifier(identifier) if identifier.node_id.get() == reference)
=======
    }
}

/// The members read off a use by name, one after another, as `billing` and `run` in `Uri.billing.run`, all
/// but the first `skip`: a member read with a computed key, or anything else done with the value, ends
/// them (yak-graph spec FACT-9).
fn read_off(nodes: &AstNodes<'_>, node: NodeId, skip: usize) -> Vec<String> {
    let mut at = nodes.kind(node).span();
    let mut names = Vec::new();

    for ancestor in nodes.ancestors(node) {
        match ancestor.kind() {
            AstKind::ParenthesizedExpression(_) | AstKind::TSNonNullExpression(_) => at = ancestor.kind().span(),
            AstKind::StaticMemberExpression(member) if member.object.span() == at => {
                names.push(member.property.name.to_string());
                at = member.span;
            }
            _ => break,
        }
    }

    names.split_off(skip.min(names.len()))
}

/// Whether an expression is the reference with the node given.
fn is_reference(expression: &Expression<'_>, reference: NodeId) -> bool {
    matches!(expression, Expression::Identifier(identifier) if identifier.node_id.get() == reference)
>>>>>>> replace
<<<<<<< find

        // An import that brings in no name loads its target for what running it does, which uses all of it.
        if declaration.specifiers.is_none() {
            self.named
                .push((Named::Import { import, name: None }, declaration.span.start, None));
        }

        for specifier in declaration.specifiers.iter().flatten() {
=======

        // An import that brings in no name loads its target for what running it does, which uses all of it.
        if declaration.specifiers.is_none() {
            self.named.push((
                Named::Import { import, name: None },
                declaration.span.start,
                None,
                Vec::new(),
            ));
        }

        for specifier in declaration.specifiers.iter().flatten() {
>>>>>>> replace
<<<<<<< find
            },
            import.span.start,
            None,
        ));

        match qualifier {
=======
            },
            import.span.start,
            None,
            Vec::new(),
        ));

        match qualifier {
>>>>>>> replace
```

```rust edit path=src/strings.rs
<<<<<<< find
//! with its value worked out from the file's own constants where it can be, as a template where it holds
//! parts known only at run time, and as unknown otherwise (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).
//!
//! A value is worked out within its file only: a name bound once in the file to a value that can be
//! worked out stands for that value, and a name imported from another file, a parameter or anything
//! else is known only at run time.

#[cfg(test)]
mod tests;
=======
//! with its value worked out from the file's own constants where it can be, as a template where it holds
//! parts known only at run time, and as unknown otherwise (yak-graph spec FACT-1, FACT-2, FACT-4, FACT-7).
//!
//! A value is worked out within its file: a name bound once in the file to a value that can be worked
//! out stands for that value, and a parameter or anything else is known only at run time. A name imported
//! from another file, or a member read off one by name, is marked with the read, so that the reader can
//! work it out from the file the import leads to (yak-graph spec FACT-10).

#[cfg(test)]
mod tests;
>>>>>>> replace
<<<<<<< find

use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports::{Holders, Lines};

/// How many names or calls deep a value or a receiver is followed before it is taken as known only at
/// run time, so that names bound to each other in a circle end.
=======

use crate::facts::{Argument, Given, Piece, Receiver, Site, Target, Value};
use crate::hand_off::rules::Position;
use crate::imports::{EVERY, Holders, Lines};

/// How many names or calls deep a value or a receiver is followed before it is taken as known only at
/// run time, so that names bound to each other in a circle end.
>>>>>>> replace
<<<<<<< find
/// One string a script uses, and where.
#[derive(Debug, PartialEq)]
pub struct Text {
    /// Its value.
    pub value: Value,
    /// How it is used.
    pub site: Site,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The file's own exports whose declaration holds it; none when it lies outside every one.
    pub within: Vec<String>,
}

/// The strings a parsed script uses, in the order of the code.
pub fn find<'a>(program: &Program<'a>, semantic: &Semantic<'a>, lines: &Lines<'_>, holders: &Holders) -> Vec<Text> {
    let mut finder = Finder {
        semantic,
        lines,
        holders,
        declared: Vec::new(),
        found: Vec::new(),
        values: RefCell::default(),
=======
/// One string a script uses, and where.
#[derive(Debug, PartialEq)]
pub struct Text {
    /// Its value as the file alone works it out, each read of an import known only at run time.
    pub value: Value,
    /// How it is used.
    pub site: Site,
    /// The line it is on, counted from one.
    pub line: usize,
    /// The file's own exports whose declaration holds it, each as the innermost member of an exported
    /// object that holds it where one does; none when it lies outside every one (yak-graph spec FACT-9).
    pub within: Vec<String>,
    /// Where a part of it reads an import, its value with each such part marked with the read (yak-graph
    /// spec FACT-10).
    pub imported: Option<Worked>,
}

/// A value as its file works it out: as the facts hold one, with each part known only at run time that
/// reads an import marked with the read (yak-graph spec FACT-10).
#[derive(Clone, Debug, PartialEq)]
pub enum Worked {
    /// A constant.
    Constant(String),
    /// Constant text and parts known only at run time.
    Template(Vec<Part>),
    /// A value known only at run time, with the read of an import it is, where it is one.
    Unknown(Option<Imported>),
}

/// A part of a template as its file works it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Constant text.
    Literal(String),
    /// A part known only at run time, with the read of an import it is, where it is one.
    Hole(Option<Imported>),
}

/// A read of an import's binding, and of the members read off it by name (yak-graph spec FACT-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    /// The import's place in the file's list of imports.
    pub import: usize,
    /// The export read: the binding's, or for a namespace's binding, the first member read off it.
    pub name: String,
    /// The members read off the export by name, one after another.
    pub members: Vec<String>,
}

impl Worked {
    /// Whether a part of it reads an import.
    fn reads(&self) -> bool {
        match self {
            Self::Constant(_) => false,
            Self::Template(parts) => parts.iter().any(|part| matches!(part, Part::Hole(Some(_)))),
            Self::Unknown(read) => read.is_some(),
        }
    }

    /// Its value, each read of an import given the value `known` finds for it, where it finds one, and
    /// known only at run time where it does not.
    pub fn settled(&self, known: &mut impl FnMut(&Imported) -> Option<Value>) -> Value {
        match self {
            Self::Constant(text) => Value::Constant(text.clone()),
            Self::Unknown(read) => read.as_ref().and_then(&mut *known).unwrap_or(Value::Unknown),
            Self::Template(parts) => {
                let mut settled = Vec::new();

                for part in parts {
                    match part {
                        Part::Literal(text) => settled.push(Part::Literal(text.clone())),
                        Part::Hole(None) => settled.push(Part::Hole(None)),
                        Part::Hole(Some(read)) => match known(read) {
                            Some(Value::Constant(text)) => settled.push(Part::Literal(text)),
                            Some(Value::Template(pieces)) => {
                                settled.extend(pieces.into_iter().map(|piece| match piece {
                                    Piece::Literal(text) => Part::Literal(text),
                                    Piece::Hole => Part::Hole(None),
                                }));
                            }
                            Some(Value::Unknown) | None => settled.push(Part::Hole(None)),
                        },
                    }
                }

                match bounded(joined(settled)) {
                    Self::Constant(text) => Value::Constant(text),
                    Self::Template(parts) => Value::Template(
                        parts
                            .into_iter()
                            .map(|part| match part {
                                Part::Literal(text) => Piece::Literal(text),
                                Part::Hole(_) => Piece::Hole,
                            })
                            .collect(),
                    ),
                    Self::Unknown(_) => Value::Unknown,
                }
            }
        }
    }

    /// Its value as the file alone works it out: each read of an import known only at run time.
    fn value(&self) -> Value {
        self.settled(&mut |_| None)
    }

    /// The same value, with each read's import moved down the list by the number given, as a Vue
    /// component's block's imports are counted in the component.
    #[must_use]
    pub fn moved(self, before: usize) -> Self {
        let moved = |read: Option<Imported>| {
            read.map(|read| Imported {
                import: read.import + before,
                ..read
            })
        };

        match self {
            Self::Constant(_) => self,
            Self::Template(parts) => Self::Template(
                parts
                    .into_iter()
                    .map(|part| match part {
                        Part::Hole(read) => Part::Hole(moved(read)),
                        literal @ Part::Literal(_) => literal,
                    })
                    .collect(),
            ),
            Self::Unknown(read) => Self::Unknown(moved(read)),
        }
    }
}

/// The strings a parsed script uses, in the order of the code. `imported` gives the binding each import
/// makes, by its symbol, with the import's place in the list and the name it brings in.
pub fn find<'a>(
    program: &Program<'a>,
    semantic: &Semantic<'a>,
    lines: &Lines<'_>,
    holders: &Holders,
    imported: &HashMap<SymbolId, (usize, String)>,
) -> Vec<Text> {
    let mut finder = Finder {
        semantic,
        lines,
        holders,
        imported,
        declared: Vec::new(),
        found: Vec::new(),
        values: RefCell::default(),
>>>>>>> replace
<<<<<<< find
    semantic: &'s Semantic<'a>,
    lines: &'s Lines<'s>,
    holders: &'s Holders,
    /// The object literals a declaration's value holds, whose members are declared rather than assigned.
    declared: Vec<Span>,
    found: Vec<Text>,
    /// Each value worked out, by its expression and the depth it was worked out at, so that an expression
    /// a file reaches many times, as a name each of many others uses, is worked out once.
    values: RefCell<HashMap<(NodeId, usize), Option<Value>>>,
}

impl<'a> Finder<'_, 'a> {
    /// Records a string at the offset given.
    fn found(&mut self, value: Value, site: Site, offset: u32) {
        self.found.push(Text {
            value,
            site,
            line: self.lines.at(offset),
            within: self.holders.of(offset),
        });
    }

=======
    semantic: &'s Semantic<'a>,
    lines: &'s Lines<'s>,
    holders: &'s Holders,
    /// The binding each import makes, by its symbol, with the import's place and the name it brings in.
    imported: &'s HashMap<SymbolId, (usize, String)>,
    /// The object literals a declaration's value holds, whose members are declared rather than assigned.
    declared: Vec<Span>,
    found: Vec<Text>,
    /// Each value worked out, by its expression and the depth it was worked out at, so that an expression
    /// a file reaches many times, as a name each of many others uses, is worked out once.
    values: RefCell<HashMap<(NodeId, usize), Option<Worked>>>,
}

impl<'a> Finder<'_, 'a> {
    /// Records a string at the offset given.
    fn found(&mut self, value: Worked, site: Site, offset: u32) {
        self.found.push(Text {
            value: value.value(),
            site,
            line: self.lines.at(offset),
            within: self.holders.of(offset),
            imported: value.reads().then_some(value),
        });
    }

>>>>>>> replace
<<<<<<< find
            if let Some(value) = self.value(expression, 0) {
                given.push(Given {
                    position: Position::Index(position),
                    value,
                });
            }
        }
=======
            if let Some(value) = self.value(expression, 0) {
                given.push(Given {
                    position: Position::Index(position),
                    value: value.value(),
                });
            }
        }
>>>>>>> replace
<<<<<<< find

    /// The value of an expression that may be a string: a constant, a template, or unknown; none for one
    /// that is never a string, as a number, a function or an object.
    fn value(&self, expression: &Expression<'a>, depth: usize) -> Option<Value> {
        let key = (expression.node_id(), depth);

        if let Some(value) = self.values.borrow().get(&key) {
=======

    /// The value of an expression that may be a string: a constant, a template, or unknown; none for one
    /// that is never a string, as a number, a function or an object.
    fn value(&self, expression: &Expression<'a>, depth: usize) -> Option<Worked> {
        let key = (expression.node_id(), depth);

        if let Some(value) = self.values.borrow().get(&key) {
>>>>>>> replace
<<<<<<< find
    }

    /// The value of an expression, worked out afresh.
    fn worked_out(&self, expression: &Expression<'a>, depth: usize) -> Option<Value> {
        if depth > DEPTH {
            return Some(Value::Unknown);
        }

        match expression.get_inner_expression() {
            Expression::StringLiteral(literal) => Some(Value::Constant(literal.value.display().to_string())),
            Expression::TemplateLiteral(template) => Some(self.template(template, depth)),
            Expression::BinaryExpression(sum) if sum.operator == BinaryOperator::Addition => self.sum(sum, depth),
            Expression::Identifier(identifier) => self.named(identifier, depth),
            Expression::StaticMemberExpression(member) => Some(self.member(member, depth).unwrap_or(Value::Unknown)),
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
=======
    }

    /// The value of an expression, worked out afresh.
    fn worked_out(&self, expression: &Expression<'a>, depth: usize) -> Option<Worked> {
        if depth > DEPTH {
            return Some(Worked::Unknown(None));
        }

        match expression.get_inner_expression() {
            Expression::StringLiteral(literal) => Some(Worked::Constant(literal.value.display().to_string())),
            Expression::TemplateLiteral(template) => Some(self.template(template, depth)),
            Expression::BinaryExpression(sum) if sum.operator == BinaryOperator::Addition => self.sum(sum, depth),
            Expression::Identifier(identifier) => self.named(identifier, depth),
            Expression::StaticMemberExpression(member) => Some(
                self.member(member, depth)
                    .unwrap_or_else(|| Worked::Unknown(self.read_of(expression))),
            ),
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
>>>>>>> replace
<<<<<<< find
            | Expression::ClassExpression(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_) => None,
            _ => Some(Value::Unknown),
        }
    }

    /// The value of a name: the value it is bound to once, where it is bound to one in the file; none for
    /// `undefined`; unknown otherwise.
    fn named(&self, identifier: &IdentifierReference<'a>, depth: usize) -> Option<Value> {
        let scoping = self.semantic.scoping();

        if scoping.get_reference(identifier.reference_id()).symbol_id().is_none() && identifier.name == "undefined" {
=======
            | Expression::ClassExpression(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_) => None,
            _ => Some(Worked::Unknown(None)),
        }
    }

    /// The value of a name: the value it is bound to once, where it is bound to one in the file; none for
    /// `undefined`; unknown otherwise, marked with the read where it is an import's binding.
    fn named(&self, identifier: &IdentifierReference<'a>, depth: usize) -> Option<Worked> {
        let scoping = self.semantic.scoping();

        if scoping.get_reference(identifier.reference_id()).symbol_id().is_none() && identifier.name == "undefined" {
>>>>>>> replace
<<<<<<< find
            .and_then(|declarator| declarator.init.as_ref())
        {
            Some(init) => self.value(init, depth + 1),
            None => Some(Value::Unknown),
        }
    }

    /// The value of a member read by its name off an object literal a name is bound to once.
    fn member(&self, member: &StaticMemberExpression<'a>, depth: usize) -> Option<Value> {
        let object = self.object_of(&member.object, depth + 1)?;

        self.value(property(object, &member.property.name)?, depth + 1)
=======
            .and_then(|declarator| declarator.init.as_ref())
        {
            Some(init) => self.value(init, depth + 1),
            None => Some(Worked::Unknown(self.read(identifier, Vec::new()))),
        }
    }

    /// The read of an import an expression is: the import's binding, or members read off it by name one
    /// after another, as `Uri.billing.run`; for a namespace's binding, the first member read off it is the
    /// export (yak-graph spec FACT-10).
    fn read_of(&self, expression: &Expression<'a>) -> Option<Imported> {
        let mut members = Vec::new();
        let mut at = expression.get_inner_expression();

        loop {
            match at {
                Expression::StaticMemberExpression(member) => {
                    members.push(member.property.name.to_string());
                    at = member.object.get_inner_expression();
                }
                Expression::Identifier(identifier) => {
                    members.reverse();

                    return self.read(identifier, members);
                }
                _ => return None,
            }
        }
    }

    /// The read of an import a name and the members read off it are, where the name is an import's
    /// binding.
    fn read(&self, identifier: &IdentifierReference<'a>, mut members: Vec<String>) -> Option<Imported> {
        let symbol = self
            .semantic
            .scoping()
            .get_reference(identifier.reference_id())
            .symbol_id()?;
        let (import, name) = self.imported.get(&symbol)?;
        let name = if name == EVERY {
            if members.is_empty() {
                return None;
            }

            members.remove(0)
        } else {
            name.clone()
        };

        Some(Imported {
            import: *import,
            name,
            members,
        })
    }

    /// The value of a member read by its name off an object literal a name is bound to once.
    fn member(&self, member: &StaticMemberExpression<'a>, depth: usize) -> Option<Worked> {
        let object = self.object_of(&member.object, depth + 1)?;

        self.value(property(object, &member.property.name)?, depth + 1)
>>>>>>> replace
<<<<<<< find

    /// A template literal's value: its text, with each part worked out where it can be and a hole where
    /// it cannot.
    fn template(&self, template: &TemplateLiteral<'a>, depth: usize) -> Value {
        let mut pieces = Vec::new();

        for (index, quasi) in template.quasis.iter().enumerate() {
=======

    /// A template literal's value: its text, with each part worked out where it can be and a hole where
    /// it cannot.
    fn template(&self, template: &TemplateLiteral<'a>, depth: usize) -> Worked {
        let mut pieces = Vec::new();

        for (index, quasi) in template.quasis.iter().enumerate() {
>>>>>>> replace
<<<<<<< find
                .cooked
                .map_or_else(|| quasi.value.raw.to_string(), |cooked| cooked.display().to_string());

            pieces.push(Piece::Literal(text));

            if let Some(expression) = template.expressions.get(index) {
                pieces.extend(self.pieces(expression, depth));
=======
                .cooked
                .map_or_else(|| quasi.value.raw.to_string(), |cooked| cooked.display().to_string());

            pieces.push(Part::Literal(text));

            if let Some(expression) = template.expressions.get(index) {
                pieces.extend(self.pieces(expression, depth));
>>>>>>> replace
<<<<<<< find

    /// The value of `+` when either side may be a string: its sides joined, each a hole where it is known
    /// only at run time; none when neither side is ever a string.
    fn sum(&self, sum: &BinaryExpression<'a>, depth: usize) -> Option<Value> {
        let left = self.value(&sum.left, depth + 1);
        let right = self.value(&sum.right, depth + 1);
        let text = |value: &Option<Value>| matches!(value, Some(Value::Constant(_) | Value::Template(_)));

        if !text(&left) && !text(&right) {
            return left.or(right).map(|_| Value::Unknown);
        }

        let mut pieces = parts(left);
=======

    /// The value of `+` when either side may be a string: its sides joined, each a hole where it is known
    /// only at run time; none when neither side is ever a string.
    fn sum(&self, sum: &BinaryExpression<'a>, depth: usize) -> Option<Worked> {
        let left = self.value(&sum.left, depth + 1);
        let right = self.value(&sum.right, depth + 1);
        let text = |value: &Option<Worked>| matches!(value, Some(Worked::Constant(_) | Worked::Template(_)));

        if !text(&left) && !text(&right) {
            return left.or(right).map(|_| Worked::Unknown(None));
        }

        let mut pieces = parts(left);
>>>>>>> replace
<<<<<<< find
    }

    /// The pieces an expression in a template stands for.
    fn pieces(&self, expression: &Expression<'a>, depth: usize) -> Vec<Piece> {
        parts(self.value(expression, depth + 1))
    }

=======
    }

    /// The pieces an expression in a template stands for.
    fn pieces(&self, expression: &Expression<'a>, depth: usize) -> Vec<Part> {
        parts(self.value(expression, depth + 1))
    }

>>>>>>> replace
<<<<<<< find
        match arguments {
            // A decorator given no argument is a use of the empty string as its first (yak-graph spec
            // FACT-7).
            None => self.found(Value::Constant(String::new()), attribute(0), decorator.span.start),
            Some(arguments) if arguments.is_empty() => {
                self.found(Value::Constant(String::new()), attribute(0), decorator.span.start);
            }
            Some(arguments) => {
                for (position, argument) in (0..).zip(arguments.iter()) {
=======
        match arguments {
            // A decorator given no argument is a use of the empty string as its first (yak-graph spec
            // FACT-7).
            None => self.found(Worked::Constant(String::new()), attribute(0), decorator.span.start),
            Some(arguments) if arguments.is_empty() => {
                self.found(Worked::Constant(String::new()), attribute(0), decorator.span.start);
            }
            Some(arguments) => {
                for (position, argument) in (0..).zip(arguments.iter()) {
>>>>>>> replace
<<<<<<< find
}

/// A value that is a constant or a template; none for one known only at run time, or never a string.
fn textual(value: Option<Value>) -> Option<Value> {
    value.filter(|value| !matches!(value, Value::Unknown))
}

/// The pieces a value stands for in a template: its text, its own pieces, or a hole.
fn parts(value: Option<Value>) -> Vec<Piece> {
    match value {
        Some(Value::Constant(text)) => vec![Piece::Literal(text)],
        Some(Value::Template(pieces)) => pieces,
        Some(Value::Unknown) | None => vec![Piece::Hole],
    }
}

/// A value made of parts, or unknown when it holds more than [`LARGEST`].
fn bounded(value: Value) -> Value {
    let size = match &value {
        Value::Constant(text) => text.len(),
        Value::Template(pieces) => pieces
            .iter()
            .map(|piece| match piece {
                Piece::Literal(text) => text.len() + 1,
                Piece::Hole => 1,
            })
            .sum(),
        Value::Unknown => 0,
    };

    if size > LARGEST { Value::Unknown } else { value }
}

/// Pieces joined into a value: their text, when no hole is among them; a template otherwise, with text
/// that is side by side joined and empty text left out.
fn joined(pieces: Vec<Piece>) -> Value {
    let mut joined: Vec<Piece> = Vec::new();

    for piece in pieces {
        match (joined.last_mut(), piece) {
            (_, Piece::Literal(text)) if text.is_empty() => {}
            (Some(Piece::Literal(before)), Piece::Literal(text)) => before.push_str(&text),
            (_, piece) => joined.push(piece),
        }
    }

    if joined.iter().any(|piece| matches!(piece, Piece::Hole)) {
        Value::Template(joined)
    } else {
        Value::Constant(
            joined
                .into_iter()
                .map(|piece| match piece {
                    Piece::Literal(text) => text,
                    Piece::Hole => String::new(),
                })
                .collect(),
        )
=======
}

/// A value that is a constant or a template; none for one known only at run time, or never a string.
fn textual(value: Option<Worked>) -> Option<Worked> {
    value.filter(|value| !matches!(value, Worked::Unknown(_)))
}

/// The pieces a value stands for in a template: its text, its own pieces, or a hole.
fn parts(value: Option<Worked>) -> Vec<Part> {
    match value {
        Some(Worked::Constant(text)) => vec![Part::Literal(text)],
        Some(Worked::Template(pieces)) => pieces,
        Some(Worked::Unknown(read)) => vec![Part::Hole(read)],
        None => vec![Part::Hole(None)],
    }
}

/// A value made of parts, or unknown when it holds more than [`LARGEST`].
fn bounded(value: Worked) -> Worked {
    let size = match &value {
        Worked::Constant(text) => text.len(),
        Worked::Template(pieces) => pieces
            .iter()
            .map(|piece| match piece {
                Part::Literal(text) => text.len() + 1,
                Part::Hole(_) => 1,
            })
            .sum(),
        Worked::Unknown(_) => 0,
    };

    if size > LARGEST { Worked::Unknown(None) } else { value }
}

/// Pieces joined into a value: their text, when no hole is among them; a template otherwise, with text
/// that is side by side joined and empty text left out.
fn joined(pieces: Vec<Part>) -> Worked {
    let mut joined: Vec<Part> = Vec::new();

    for piece in pieces {
        match (joined.last_mut(), piece) {
            (_, Part::Literal(text)) if text.is_empty() => {}
            (Some(Part::Literal(before)), Part::Literal(text)) => before.push_str(&text),
            (_, piece) => joined.push(piece),
        }
    }

    if joined.iter().any(|piece| matches!(piece, Part::Hole(_))) {
        Worked::Template(joined)
    } else {
        Worked::Constant(
            joined
                .into_iter()
                .map(|piece| match piece {
                    Part::Literal(text) => text,
                    Part::Hole(_) => String::new(),
                })
                .collect(),
        )
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find
//! to, the declaring file's export, or all of that file for a use of every export; a use of a package
//! names the package where a `package.json` above the file lists it (yak-graph spec FACT-3). A use that
//! is a call's argument carries that call, named as the code writes it, and the argument's position.

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use super::{Outcome, Reader, Request};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, Entry, Facts, File, Published, Reference, StringUse, SymbolKind,
    Target, Unparsed,
};
use crate::hand_off::HandOff;
use crate::hand_off::rules::Position;
=======
//! to, the declaring file's export, or all of that file for a use of every export; a use of a package
//! names the package where a `package.json` above the file lists it (yak-graph spec FACT-3). A use that
//! is a call's argument carries that call, named as the code writes it, and the argument's position.
//!
//! Each member of an exported object literal, at any depth, is a symbol of its own, named by its path from
//! the export, as `Uri.billing.run`, declared within the object that holds it; a use inside it is its, a
//! read of it by that path names it, and the object depends on each of its members (yak-graph spec FACT-9,
//! IMP-8). A string a call is given, or a template's part, that reads an import is worked out from the
//! file the import leads to, where that file's own code gives it a value (yak-graph spec FACT-10).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::{Outcome, Reader, Request};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, Entry, Facts, File, Published, Reference, Site, StringUse,
    SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::HandOff;
use crate::hand_off::rules::Position;
>>>>>>> replace
<<<<<<< find
use crate::packages;
use crate::reading::{self, Reading};
use crate::resolve::{self, Outcome as Led, Place};
use crate::uses::Landing;

/// The analyzer's own reader of TypeScript and JavaScript.
pub struct BuiltIn;

=======
use crate::packages;
use crate::reading::{self, Reading};
use crate::resolve::{self, Outcome as Led, Place};
use crate::strings::{Imported, Text};
use crate::uses::Landing;

/// How many imports deep a string's value is followed from file to file before it is taken as known only
/// at run time, so that files whose values read each other in a circle end (yak-graph spec FACT-10).
const DEPTH: usize = 32;

/// The strings that give a file's own symbols their values, each by its file's path and the symbol's name
/// there: an export's, as `ROUTE`, or an exported object's member's, as `Uri.billing.run` (yak-graph spec
/// FACT-10).
type Constants<'s> = BTreeMap<(&'s str, &'s str), &'s Text>;

/// The analyzer's own reader of TypeScript and JavaScript.
pub struct BuiltIn;

>>>>>>> replace
<<<<<<< find
/// The facts of a store's reading of one project.
fn facts(reading: &Reading) -> Facts {
    let landing = Landing::new(&reading.scripts, &reading.resolved);
    let files = reading
        .scripts
        .read
        .iter()
        .map(|(path, read)| file(reading, &landing, path, read))
        .collect();
    let (published, dependencies) = packaged(reading, &landing);

=======
/// The facts of a store's reading of one project.
fn facts(reading: &Reading) -> Facts {
    let landing = Landing::new(&reading.scripts, &reading.resolved);
    let constants = constants(reading);
    let files = reading
        .scripts
        .read
        .iter()
        .map(|(path, read)| file(reading, &landing, &constants, path, read))
        .collect();
    let (published, dependencies) = packaged(reading, &landing);

>>>>>>> replace
<<<<<<< find
}

/// The facts of one file that was read.
fn file<'s>(reading: &'s Reading, landing: &Landing<'s>, path: &'s str, read: &'s Read) -> File {
    let mut declarations = vec![export(path, EVERY, 1)];
    let mut references = References::default();

=======
}

/// The facts of one file that was read.
fn file<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
) -> File {
    let mut declarations = vec![export(path, EVERY, 1)];
    let mut references = References::default();

>>>>>>> replace
<<<<<<< find
        );
    }

    for refer in &read.refers {
        let targets = match &refer.to {
            Named::Own(name) => vec![resolved(path, read, name)],
            Named::Import { import, name } => targets(reading, landing, path, read, *import, name.as_deref()),
        };

        for within in holders(path, read, &refer.within) {
=======
        );
    }

    for each in &read.members {
        let Some((object, name)) = each.name.rsplit_once('.') else {
            continue;
        };
        let at = line(each.line);

        declarations.push(Declaration {
            kind: SymbolKind::Member,
            name: name.to_owned(),
            namespace: None,
            within: Some(full(path, object)),
            arity: 0,
            line: at,
        });
        // A member depends on the file's own code outside every export, as its export does; and the object
        // that holds it depends on it (yak-graph spec IMP-8).
        references.add(&full(path, &each.name), resolved(path, read, EVERY), None, at);
        references.add(&full(path, object), resolved(path, read, &each.name), None, at);
    }

    for refer in &read.refers {
        let targets = match &refer.to {
            Named::Own(name) => vec![refined(path, read, name, &refer.members)],
            Named::Import { import, name } => {
                targets(reading, landing, path, read, *import, name.as_deref(), &refer.members)
            }
        };

        for within in holders(path, read, &refer.within) {
>>>>>>> replace
<<<<<<< find
        .strings
        .iter()
        .flat_map(|text| {
            holders(path, read, &text.within).into_iter().map(|within| StringUse {
                within: Some(within),
                value: text.value.clone(),
                site: text.site.clone(),
                line: line(text.line),
            })
        })
        .collect();

=======
        .strings
        .iter()
        .flat_map(|text| {
            let value = valued(reading, landing, constants, path, read, text, 0);

            holders(path, read, &text.within)
                .into_iter()
                .map(move |within| StringUse {
                    within: Some(within),
                    value: value.clone(),
                    site: text.site.clone(),
                    line: line(text.line),
                })
        })
        .collect();

>>>>>>> replace
<<<<<<< find
    }
}

/// What a use of an import of a file names: the export it lands on in each file it is passed on to, or
/// all of a file for a use of every export; a package's export by its name, with the package where a
/// `package.json` lists it; nothing for a module built into Node; and otherwise the name as written,
/// unresolved (yak-graph spec FACT-3).
fn targets<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
=======
    }
}

/// The strings that give each file's own symbols their values: a constant declared as an export, or a
/// member of an exported object, each held by that symbol alone (yak-graph spec FACT-10).
fn constants(reading: &Reading) -> Constants<'_> {
    let mut constants = BTreeMap::new();

    for (path, read) in &reading.scripts.read {
        for text in &read.strings {
            let (Site::Declared(declared), [holder]) = (&text.site, text.within.as_slice()) else {
                continue;
            };
            let gives = holder == declared || holder.split_once('.').is_some_and(|(_, member)| member == declared);

            if gives {
                constants.entry((path.as_str(), holder.as_str())).or_insert(text);
            }
        }
    }

    constants
}

/// A string's value: as its file works it out, with each read of an import given the value the file the
/// import leads to gives it, followed no more than [`DEPTH`] imports deep (yak-graph spec FACT-10).
fn valued<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    text: &'s Text,
    depth: usize,
) -> Value {
    match &text.imported {
        Some(worked) if depth < DEPTH => {
            worked.settled(&mut |imported| known(reading, landing, constants, path, read, imported, depth))
        }
        Some(worked) => worked.settled(&mut |_| None),
        None => text.value.clone(),
    }
}

/// The value a read of an import stands for: the one value the symbol it lands on is given in each file
/// that declares it, where that value is a constant or a template; nothing otherwise, as where a file
/// that declares it gives it none.
fn known<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
    constants: &Constants<'s>,
    path: &'s str,
    read: &'s Read,
    imported: &'s Imported,
    depth: usize,
) -> Option<Value> {
    let mut values: Vec<Value> = Vec::new();

    for (_, reached) in landing.of(
        path,
        imported.import,
        read.imports.get(imported.import)?,
        Some(&imported.name),
    ) {
        for (file, export) in reached {
            let export = export?;
            // A file that only passes the name on gives it no value of its own.
            let Some((file, target)) = reading
                .scripts
                .read
                .get_key_value(&file)
                .filter(|(_, target)| target.exports.iter().any(|each| each.name == export))
            else {
                continue;
            };
            let symbol = std::iter::once(export)
                .chain(imported.members.iter().cloned())
                .collect::<Vec<_>>()
                .join(".");
            let text = constants.get(&(file.as_str(), symbol.as_str()))?;
            let value = valued(reading, landing, constants, file, target, text, depth + 1);

            if !values.contains(&value) {
                values.push(value);
            }
        }
    }

    match values.as_slice() {
        [value @ (Value::Constant(_) | Value::Template(_))] => Some(value.clone()),
        _ => None,
    }
}

/// What a use of an import of a file names: the export it lands on in each file it is passed on to, or
/// all of a file for a use of every export, the member of it read off it where it is an object whose
/// members are symbols; a package's export by its name, with the package where a `package.json` lists
/// it; nothing for a module built into Node; and otherwise the name as written, unresolved (yak-graph
/// spec FACT-3, FACT-9).
fn targets<'s>(
    reading: &'s Reading,
    landing: &Landing<'s>,
>>>>>>> replace
<<<<<<< find
    read: &'s Read,
    index: usize,
    name: Option<&'s str>,
) -> Vec<Target> {
    let written = name.unwrap_or(EVERY);

=======
    read: &'s Read,
    index: usize,
    name: Option<&'s str>,
    members: &[String],
) -> Vec<Target> {
    let written = name.unwrap_or(EVERY);

>>>>>>> replace
<<<<<<< find
                        };

                        match export {
                            Some(export) => vec![resolved(&file, target, &export)],
                            None => std::iter::once(EVERY)
                                .chain(target.exports.iter().map(|each| each.name.as_str()))
                                .map(|each| resolved(&file, target, each))
=======
                        };

                        match export {
                            Some(export) => vec![refined(&file, target, &export, members)],
                            None => std::iter::once(EVERY)
                                .chain(target.exports.iter().map(|each| each.name.as_str()))
                                .map(|each| resolved(&file, target, each))
>>>>>>> replace
<<<<<<< find
    }
}

/// A use the reader could not resolve, by the name it is written as.
fn unresolved(name: &str, package: Option<String>) -> Target {
    Target {
=======
    }
}

/// A use of a file's export with the members read off it by name: the deepest member of an exported
/// object those reads name, or else the export itself (yak-graph spec FACT-9).
fn refined(path: &str, read: &Read, name: &str, members: &[String]) -> Target {
    (1..=members.len())
        .rev()
        .map(|count| {
            std::iter::once(name)
                .chain(members[..count].iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(".")
        })
        .find(|member| read.members.iter().any(|each| each.name == *member))
        .map_or_else(
            || resolved(path, read, name),
            |member| Target {
                name: member.clone(),
                full: Some(full(path, &member)),
                namespaces: Vec::new(),
                arity: 0,
                package: None,
                subpath: None,
            },
        )
}

/// A use the reader could not resolve, by the name it is written as.
fn unresolved(name: &str, package: Option<String>) -> Target {
    Target {
>>>>>>> replace
<<<<<<< find
    }
}

/// The full names of the symbols a use is in: each export whose declaration holds it, or `*` outside
/// every one.
fn holders(path: &str, read: &Read, within: &[String]) -> Vec<String> {
    if within.is_empty() {
        vec![full(path, EVERY)]
=======
    }
}

/// The full names of the symbols a use is in: each export whose declaration holds it, or the innermost
/// member of an exported object that does, or `*` outside every one.
fn holders(path: &str, read: &Read, within: &[String]) -> Vec<String> {
    if within.is_empty() {
        vec![full(path, EVERY)]
>>>>>>> replace
<<<<<<< find
    }
}

/// The full name of a file's export: the file's path, then its name, or `*` when the file declares no
/// export of that name.
fn symbol(path: &str, read: &Read, name: &str) -> String {
    if read.exports.iter().any(|each| each.name == name) {
        full(path, name)
    } else {
        full(path, EVERY)
=======
    }
}

/// The full name of a file's export, or of a member of an exported object: the file's path, then its
/// name, or `*` when the file declares no export or member of that name.
fn symbol(path: &str, read: &Read, name: &str) -> String {
    if read.exports.iter().any(|each| each.name == name) || read.members.iter().any(|each| each.name == name) {
        full(path, name)
    } else {
        full(path, EVERY)
>>>>>>> replace
```

```rust edit path=src/linking/calls.rs
<<<<<<< find
//!
//! A path passed to a call that is not a constant, or a template that could be any path, gives a call
//! end with no path: a call made at run time, which matches nothing. A value an export, a type or a file
//! holds that is not a constant gives no end.

#[cfg(test)]
mod tests;
=======
//!
//! A path passed to a call that is not a constant, or a template that could be any path, gives a call
//! end with no path: a call made at run time, which matches nothing. A value an export, a type or a file
//! holds that is not a constant gives no end. An export's values are those of the export and of every
//! member of it, at any depth (yak-graph spec RULE-3a).

#[cfg(test)]
mod tests;
>>>>>>> replace
<<<<<<< find
use super::names::{declares, names};
use super::paths::form;
use super::{End, EndKind, Index};
use crate::facts::Site;
use crate::glob::Glob;
use crate::hand_off::rules::{Call, Method};

=======
use super::names::{declares, names};
use super::paths::form;
use super::{End, EndKind, Index};
use crate::facts::{Declaration, Site, SymbolKind};
use crate::glob::Glob;
use crate::hand_off::rules::{Call, Method};

>>>>>>> replace
<<<<<<< find
    ends
}

/// The method of a value the rule says is a path: one an export's object holds, a type's member's, or
/// a constant's in a file a glob matches.
fn held<'r>(
    index: &Index<'_>,
    rule: &'r Call,
=======
    ends
}

/// The method of a value the rule says is a path: one an export's object holds, at any depth, a type's
/// member's, or a constant's in a file a glob matches.
fn held<'r>(
    index: &Index<'_>,
    rule: &'r Call,
>>>>>>> replace
<<<<<<< find
    path: &str,
    within: Option<&str>,
) -> Option<&'r Method> {
    let holder = within.and_then(|symbol| index.declaration(symbol));
    let owner = within
        .and_then(|symbol| index.type_of(symbol))
        .and_then(|owner| index.declaration(&owner));

    rule.exports
        .iter()
        .find(|export| holder.is_some_and(|holder| declares(&export.name, holder)))
        .or_else(|| {
            rule.types
                .iter()
=======
    path: &str,
    within: Option<&str>,
) -> Option<&'r Method> {
    let holders = holders(index, within);
    // An exported object's member is held by an object, not a type.
    let owner = within
        .and_then(|symbol| index.type_of(symbol))
        .and_then(|owner| index.declaration(&owner))
        .filter(|owner| owner.kind == SymbolKind::Type);

    rule.exports
        .iter()
        .find(|export| holders.iter().any(|holder| declares(&export.name, holder)))
        .or_else(|| {
            rule.types
                .iter()
>>>>>>> replace
<<<<<<< find
                .map(|(_, method)| *method)
        })
}
=======
                .map(|(_, method)| *method)
        })
}

/// The symbol a value is held by, and, where that is a member of an exported object, each object that
/// holds it in turn, out to the export (yak-graph spec FACT-9, RULE-3a). The walk takes no more steps
/// than the project declares symbols, so facts that nest a symbol in itself end it.
fn holders<'a>(index: &Index<'a>, within: Option<&str>) -> Vec<&'a Declaration> {
    let mut holders: Vec<&Declaration> = within
        .and_then(|symbol| index.declaration(symbol))
        .into_iter()
        .collect();

    while let Some(inner) = holders.last().filter(|inner| inner.kind == SymbolKind::Member)
        && holders.len() <= index.declared.len()
        && let Some(outer) = inner
            .within
            .as_deref()
            .and_then(|symbol| index.declaration(symbol))
            .filter(|outer| matches!(outer.kind, SymbolKind::Member | SymbolKind::Export))
    {
        holders.push(outer);
    }

    holders
}
>>>>>>> replace
```

```rust edit path=src/pages.rs
<<<<<<< find
                line,
                within: Vec::new(),
                call: None,
            });
        }

=======
                line,
                within: Vec::new(),
                call: None,
                members: Vec::new(),
            });
        }

>>>>>>> replace
<<<<<<< find
                        });
                    }
                }
            }
            Some(Err(broken)) => {
                return Err(Broken {
=======
                        });
                    }
                }

                members(&mut read, found.members, above);
            }
            Some(Err(broken)) => {
                return Err(Broken {
>>>>>>> replace
<<<<<<< find
            line: used.line,
            within: Vec::new(),
            call: None,
        })
    }));

    Ok((read, skipped))
}

/// Adds a block's places that name things and its strings to the component's, with their lines and their
/// imports' places counted in the file: `before` imports and `above` lines come before the block's
/// (yak-graph spec FACT-1).
=======
            line: used.line,
            within: Vec::new(),
            call: None,
            members: Vec::new(),
        })
    }));

    Ok((read, skipped))
}

/// Adds a block's members of exported objects to the component's, each once, with their lines counted in
/// the file: `above` lines come before the block's (yak-graph spec FACT-9).
fn members(read: &mut Read, members: Vec<imports::Member>, above: usize) {
    for member in members {
        if read.members.iter().all(|earlier| earlier.name != member.name) {
            read.members.push(imports::Member {
                line: member.line + above,
                ..member
            });
        }
    }
}

/// Adds a block's places that name things and its strings to the component's, with their lines and their
/// imports' places counted in the file: `before` imports and `above` lines come before the block's
/// (yak-graph spec FACT-1).
>>>>>>> replace
<<<<<<< find
        line: refer.line + above,
        within: refer.within,
        call: refer.call,
    }));
    read.strings.extend(strings.into_iter().map(|mut string| {
        string.line += above;
        string
    }));
}
=======
        line: refer.line + above,
        within: refer.within,
        call: refer.call,
        members: refer.members,
    }));
    read.strings.extend(strings.into_iter().map(|mut string| {
        string.line += above;
        string.imported = string.imported.map(|worked| worked.moved(before));
        string
    }));
}
>>>>>>> replace
<<<<<<< find
                line: *line,
                within: Vec::new(),
                call: None,
            })
        })
        .collect()
=======
                line: *line,
                within: Vec::new(),
                call: None,
                members: Vec::new(),
            })
        })
        .collect()
>>>>>>> replace
```

- [ ] **Step 4: Run them and see them pass**

```bash
dotnet test --solution readers/Readers.slnx
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

Expected: every test passes, the store's and the proof's included.

- [ ] **Step 5: Run the gates, format and commit**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
git add src tests
git commit -m "feat(graph): give an exported object's members their own symbols and values"
```

Expected: every gate passes; the commit is made.

### Task 6: The check on the motivating repositories, again

**Implements:** TEST-7

**Check:** with this branch built (`cargo build --release --locked`, and the readers packed with `node
scripts/pack-readers.mjs`), the owner's hand-off file for the motivating repositories, kept outside every
repository and naming the packed readers, is asked `yak-analyzer impact` for the traced procedure's file
with `YAK_ANALYZER_TIMINGS=1`, on the first run after a restart and again straight after; the answer
reaches the front end's route constant, every link on the way exact and every step named, with no
`.csproj` listed that does not hold a place reached. The answer, the file's shape and both timing lines
go on the work item's record, never in a commit (TEST-5, SPEED-1).

**Interfaces:**
- Consumes: tasks 1 to 5.
- Produces: TEST-5's passing answer and SPEED-1's times on the record.
