// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A string argument of a receiver's call.</summary>
/// <param name="Position">Which argument.</param>
/// <param name="Value">Its value.</param>
public sealed record Given(Position Position, Value Value);
