// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).</summary>
/// <param name="Name">The name as the code writes it, with the names before it that the code writes.</param>
/// <param name="Full">Its full name, when the reader resolved it.</param>
/// <param name="Namespaces">When it is not resolved, the namespaces its file brings in.</param>
/// <param name="Arity">How many type arguments the use gives it.</param>
public sealed record Target(string Name, string? Full, IReadOnlyList<string> Namespaces, int Arity)
{
    /// <summary>A use of a symbol the reader resolved to its full name.</summary>
    /// <param name="name">The name as the code writes it.</param>
    /// <param name="full">Its full name.</param>
    /// <param name="arity">How many type arguments the use gives it.</param>
    /// <returns>The use, resolved.</returns>
    public static Target Resolved(string name, string full, int arity = 0) => new(name, full, [], arity);

    /// <summary>A use of a symbol the reader could not resolve, with the namespaces its file brings in.</summary>
    /// <param name="name">The name as the code writes it.</param>
    /// <param name="namespaces">The namespaces its file brings in.</param>
    /// <param name="arity">How many type arguments the use gives it.</param>
    /// <returns>The use, not resolved.</returns>
    public static Target Unresolved(string name, IReadOnlyList<string> namespaces, int arity = 0) =>
        new(name, null, namespaces, arity);
}
