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
