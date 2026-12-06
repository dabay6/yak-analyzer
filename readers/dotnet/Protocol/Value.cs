// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A string's value (yak-graph spec FACT-4).</summary>
public abstract record Value
{
    /// <summary>A value known only at run time.</summary>
    public static readonly Value Unknown = new UnknownValue();
}
