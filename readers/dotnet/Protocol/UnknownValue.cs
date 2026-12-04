// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>Not a constant and not a template: a value from run time.</summary>
public sealed record UnknownValue : Value;
