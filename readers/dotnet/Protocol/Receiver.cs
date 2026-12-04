// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>A call whose result another call is made on: a step of a chain.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Strings">Its string arguments.</param>
/// <param name="Outer">The call whose result this one is made on, in turn.</param>
public sealed record Receiver(Target Call, IReadOnlyList<Given> Strings, Receiver? Outer);
