// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As the value of a declared constant, a local assigned once, a property or a field, of this name.</summary>
/// <param name="Symbol">The symbol's name.</param>
public sealed record DeclaredSite(string Symbol) : Site;
