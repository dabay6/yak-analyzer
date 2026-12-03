// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>Which argument of a call or an attribute: its position, from 0, or its name.</summary>
/// <param name="Index">The position, when the argument is given by position.</param>
/// <param name="Name">The name, when the argument is given by name.</param>
public sealed record Position(int? Index, string? Name)
{
    /// <summary>The argument at a position.</summary>
    public static Position At(int index) => new(index, null);

    /// <summary>The argument of a name.</summary>
    public static Position Named(string name) => new(null, name);
}
