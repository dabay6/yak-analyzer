// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A string constant the code uses, and where.</summary>
/// <param name="Within">The full name of the symbol it is in, or <c>null</c> outside every symbol.</param>
/// <param name="Value">Its value.</param>
/// <param name="Site">How it is used.</param>
/// <param name="Line">The line it is on.</param>
public sealed record StringUse(string? Within, Value Value, Site Site, int Line);
