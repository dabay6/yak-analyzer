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
