// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As an attribute's argument.</summary>
/// <param name="Name">The attribute.</param>
/// <param name="Position">Which of its arguments.</param>
public sealed record AttributeSite(Target Name, Position Position) : Site;
