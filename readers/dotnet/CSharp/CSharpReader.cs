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
