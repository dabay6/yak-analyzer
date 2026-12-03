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
