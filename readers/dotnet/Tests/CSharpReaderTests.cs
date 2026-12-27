// The C# reader on made-up projects (yak-graph spec CS-1 to CS-4, FACT-1 to FACT-7, TEST-6).

// cspell:ignore Mediat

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
            """{"type":"file","path":"ItemsController.cs","declarations":[{"kind":"type","name":"ItemsController","namespace":"Shop","line":6},{"kind":"member","name":"List","within":"Shop.ItemsController","line":9},{"kind":"member","name":"Get","within":"Shop.ItemsController","line":12}],"references":[{"within":"Shop.ItemsController","to":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":5},{"within":"Shop.ItemsController.List","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":8},{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":11}],"strings":[{"within":"Shop.ItemsController","value":"api/items","site":{"attribute":{"name":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":6}},"line":5},{"within":"Shop.ItemsController.List","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":9}},"line":8},{"within":"Shop.ItemsController.Get","value":"{id}","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":12}},"line":11},{"within":"Shop.ItemsController.Get","value":"ById","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":"Name","on":12}},"line":11}]}""");
    }

    /// <summary>The line of the declaration each attribute is on, so a method's overloads, one symbol, are told apart (FACT-11).</summary>
    [Fact]
    public void ReportsTheLineOfTheDeclarationEachAttributeIsOnSoOverloadsAreToldApart()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("ItemsController.cs", "using Microsoft.AspNetCore.Mvc;\n\nnamespace Shop;\n\npublic sealed class ItemsController\n{\n    [HttpGet]\n    public int Get() => 0;\n\n    [HttpGet]\n    [Route(\"{id}\")]\n    public int Get(int id) => id;\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"ItemsController.cs","declarations":[{"kind":"type","name":"ItemsController","namespace":"Shop","line":5},{"kind":"member","name":"Get","within":"Shop.ItemsController","line":8}],"references":[{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":7},{"within":"Shop.ItemsController.Get","to":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":10},{"within":"Shop.ItemsController.Get","to":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"line":11}],"strings":[{"within":"Shop.ItemsController.Get","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":8}},"line":7},{"within":"Shop.ItemsController.Get","value":"","site":{"attribute":{"name":{"name":"HttpGet","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":12}},"line":10},{"within":"Shop.ItemsController.Get","value":"{id}","site":{"attribute":{"name":{"name":"Route","namespaces":["Microsoft.AspNetCore.Mvc"]},"position":0,"on":12}},"line":11}]}""");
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
            """{"type":"file","path":"Settings.cs","declarations":[{"kind":"type","name":"Settings","namespace":"Shop","line":3},{"kind":"member","name":"First","within":"Shop.Settings","line":6},{"kind":"member","name":"Second","within":"Shop.Settings","line":6},{"kind":"member","name":"Changed","within":"Shop.Settings","line":9}],"references":[{"within":"Shop.Settings.First","to":{"name":"Column"},"line":5},{"within":"Shop.Settings.Second","to":{"name":"Column"},"line":5},{"within":"Shop.Settings.Changed","to":{"name":"Logged"},"line":8},{"within":"Shop.Settings","to":{"name":"Handler"},"line":9}],"strings":[{"within":"Shop.Settings.First","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0,"on":6}},"line":5},{"within":"Shop.Settings.Second","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0,"on":6}},"line":5},{"within":"Shop.Settings.Changed","value":"","site":{"attribute":{"name":{"name":"Logged"},"position":0,"on":9}},"line":8}]}""");
    }

    /// <summary>An attribute on a field declaration is on the line of the field's variables, not its type's (FACT-11).</summary>
    [Fact]
    public void ReportsAnAttributeOnAFieldDeclarationOnItsVariablesLine()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Settings.cs", "namespace Shop;\n\npublic sealed class Settings\n{\n    [Column(\"name\")]\n    public string\n        First;\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Settings.cs","declarations":[{"kind":"type","name":"Settings","namespace":"Shop","line":3},{"kind":"member","name":"First","within":"Shop.Settings","line":7}],"references":[{"within":"Shop.Settings.First","to":{"name":"Column"},"line":5}],"strings":[{"within":"Shop.Settings.First","value":"name","site":{"attribute":{"name":{"name":"Column"},"position":0,"on":7}},"line":5}]}""");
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
    /// The guess to the member that hides another with `new`, in a class and in an interface, and none for overloads
    /// a type and its base split by ref kind or type-parameter count (csharp-var-from-generic-call spec GTEST-2).
    /// </summary>
    [Fact]
    public void GuessesTheMemberThatHidesAnotherWithNew()
    {
        using var project = new Project(
            ("Shop.csproj", Plain),
            ("Uses.cs", "namespace Shop;\n\npublic class Store\n{\n    public int Load() => 0;\n\n    public int Take(ref int count) => count;\n\n    public int Pick<T>(int count) => count;\n\n    public T Echo<T>(T value) => value;\n}\n\npublic sealed class Fresh : Store\n{\n    public new int Load() => 1;\n\n    public int Take(int count) => count;\n\n    public int Pick(int count) => count;\n\n    public new T Echo<T>(T value) => value;\n}\n\npublic interface IOld\n{\n    int Get();\n}\n\npublic interface INew : IOld\n{\n    new int Get();\n}\n\npublic static class Uses\n{\n    public static int A(Container services) => services.Resolve<Fresh>().Load();\n\n    public static int B(Container services) => services.Resolve<INew>().Get();\n\n    public static int C(Container services, int count) => services.Resolve<Fresh>().Take(ref count);\n\n    public static int D(Container services, int count) => services.Resolve<Fresh>().Pick<int>(count);\n\n    public static int E(Container services) => services.Resolve<Fresh>().Echo(1);\n}\n"));

        Project.Expect(
            project.Read(new CSharpReader()),
            """{"type":"file","path":"Uses.cs","declarations":[{"kind":"type","name":"Store","namespace":"Shop","line":3},{"kind":"member","name":"Load","within":"Shop.Store","line":5},{"kind":"member","name":"Take","within":"Shop.Store","line":7},{"kind":"member","name":"Pick","within":"Shop.Store","line":9},{"kind":"member","name":"Echo","within":"Shop.Store","line":11},{"kind":"type","name":"Fresh","namespace":"Shop","line":14},{"kind":"member","name":"Load","within":"Shop.Fresh","line":16},{"kind":"member","name":"Take","within":"Shop.Fresh","line":18},{"kind":"member","name":"Pick","within":"Shop.Fresh","line":20},{"kind":"member","name":"Echo","within":"Shop.Fresh","line":22},{"kind":"type","name":"IOld","namespace":"Shop","line":25},{"kind":"member","name":"Get","within":"Shop.IOld","line":27},{"kind":"type","name":"INew","namespace":"Shop","line":30},{"kind":"member","name":"Get","within":"Shop.INew","line":32},{"kind":"type","name":"Uses","namespace":"Shop","line":35},{"kind":"member","name":"A","within":"Shop.Uses","line":37},{"kind":"member","name":"B","within":"Shop.Uses","line":39},{"kind":"member","name":"C","within":"Shop.Uses","line":41},{"kind":"member","name":"D","within":"Shop.Uses","line":43},{"kind":"member","name":"E","within":"Shop.Uses","line":45}],"references":[{"within":"Shop.Fresh","to":{"name":"Store","full":"Shop.Store"},"line":14},{"within":"Shop.INew","to":{"name":"IOld","full":"Shop.IOld"},"line":30},{"within":"Shop.Uses.A","to":{"name":"Container"},"line":37},{"within":"Shop.Uses.A","to":{"name":"Fresh","full":"Shop.Fresh"},"line":37},{"within":"Shop.Uses.A","to":{"name":"Load","full":"Shop.Fresh.Load"},"line":37},{"within":"Shop.Uses.B","to":{"name":"Container"},"line":39},{"within":"Shop.Uses.B","to":{"name":"INew","full":"Shop.INew"},"line":39},{"within":"Shop.Uses.B","to":{"name":"Get","full":"Shop.INew.Get"},"line":39},{"within":"Shop.Uses.C","to":{"name":"Container"},"line":41},{"within":"Shop.Uses.C","to":{"name":"Fresh","full":"Shop.Fresh"},"line":41},{"within":"Shop.Uses.D","to":{"name":"Container"},"line":43},{"within":"Shop.Uses.D","to":{"name":"Fresh","full":"Shop.Fresh"},"line":43},{"within":"Shop.Uses.E","to":{"name":"Container"},"line":45},{"within":"Shop.Uses.E","to":{"name":"Fresh","full":"Shop.Fresh"},"line":45},{"within":"Shop.Uses.E","to":{"name":"Echo","full":"Shop.Fresh.Echo"},"line":45}],"relations":[{"from":"Shop.Fresh","to":{"name":"Store","full":"Shop.Store"}},{"from":"Shop.INew","to":{"name":"IOld","full":"Shop.IOld"}}]}""");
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
