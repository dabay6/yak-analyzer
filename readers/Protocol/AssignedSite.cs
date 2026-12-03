// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As the value assigned to a member of this name.</summary>
/// <param name="Member">The member's name.</param>
public sealed record AssignedSite(string Member) : Site;
