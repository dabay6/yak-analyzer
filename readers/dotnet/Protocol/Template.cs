// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>Constant text and run-time parts: each piece is text, or <c>null</c> for a run-time part.</summary>
/// <param name="Pieces">The pieces, in order.</param>
public sealed record Template(IReadOnlyList<string?> Pieces) : Value;
