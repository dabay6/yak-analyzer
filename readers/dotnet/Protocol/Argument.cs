// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>The call a string or a reference is an argument of.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Position">Which of its arguments.</param>
/// <param name="Receiver">The call whose result it is made on, in the same method.</param>
public sealed record Argument(Target Call, Position Position, Receiver? Receiver);
