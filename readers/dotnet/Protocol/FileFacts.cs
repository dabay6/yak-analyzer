// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>What one file holds.</summary>
/// <param name="Path">The file's path from the project's root, with <c>/</c> between folders.</param>
public sealed class FileFacts(string Path)
{
    /// <summary>The file's path from the project's root, with <c>/</c> between folders.</summary>
    public string Path { get; } = Path;

    /// <summary>Each symbol the file declares.</summary>
    public List<Declaration> Declarations { get; } = [];

    /// <summary>Each use of a symbol.</summary>
    public List<Reference> References { get; } = [];

    /// <summary>Each string constant the code uses, with where it is used.</summary>
    public List<StringUse> Strings { get; } = [];

    /// <summary>What the file's types implement or extend, and what its members implement or override.</summary>
    public List<Relation> Relations { get; } = [];
}
