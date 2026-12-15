# yak-reader-csharp

yak-analyzer's reader of C#: it reads `.cs` files and the MSBuild project files beside them
(`.csproj`, `.props`), from their source alone, and hands yak-analyzer what they declare and use:
the routes they map, the calls they make, the packages they publish and depend on. It never builds
the project, runs its code or uses the network.

Where the compiler cannot type a value because it comes from a package the reader never loads, the
reader guesses in one case: a call to a generic method it cannot see, with one type argument that is
a type of the analyzed code, as `services.GetRequiredService<IRepository>()`, is taken to return that
type, so the members called on its result link to that type's members. The guess never replaces a
type the compiler knows, and is never made for a package's type, the runtime's, a type parameter, an
array or a tuple.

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
