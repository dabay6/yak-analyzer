// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, FACT-11, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>As an attribute's argument.</summary>
/// <param name="Name">The attribute.</param>
/// <param name="Position">Which of its arguments.</param>
/// <param name="On">The line of the declaration the attribute is on, which tells a method's overloads apart.</param>
public sealed record AttributeSite(Target Name, Position Position, int? On = null) : Site;
