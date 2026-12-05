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
