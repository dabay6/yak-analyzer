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
