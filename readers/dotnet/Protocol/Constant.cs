// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A constant, with its value worked out where it is built from other constants.</summary>
/// <param name="Text">Its text.</param>
public sealed record Constant(string Text) : Value;
