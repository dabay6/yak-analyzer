// A C# project's files read as XML text, never evaluated: its properties, global usings, project and package
// references, and what it does that the reader does not follow (yak-graph spec CS-1, CS-2, FACT-6).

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
