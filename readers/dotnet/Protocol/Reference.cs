// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A use of a symbol.</summary>
/// <param name="Within">The full name of the symbol the use is in, or <c>null</c> outside every symbol.</param>
/// <param name="To">The symbol it names.</param>
/// <param name="Call">When the use is an argument of a call, that call.</param>
/// <param name="Line">The line it is on.</param>
public sealed record Reference(string? Within, Target To, Argument? Call, int Line);
