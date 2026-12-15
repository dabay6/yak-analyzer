// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

/// <summary>A type's relation to a type it implements or extends, or a member's to the member it implements or overrides.</summary>
/// <param name="From">The full name of the type or member, declared in this file.</param>
/// <param name="To">The type or member it implements, extends or overrides.</param>
/// <param name="Arguments">The type arguments it gives that type, in order (yak-graph spec CS-4).</param>
public sealed record Relation(string From, Target To, IReadOnlyList<Target> Arguments);
