// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As an argument of a call.</summary>
/// <param name="Argument">The call, and which of its arguments.</param>
public sealed record ArgumentSite(Argument Argument) : Site;
