// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A kind of symbol, at each language's level of detail (yak-graph spec FACT-2).</summary>
public enum SymbolKind
{
    /// <summary>A type: a class, struct, interface, record, enum or delegate.</summary>
    Type,

    /// <summary>A type's method, property, field, event or constant.</summary>
    Member,

    /// <summary>A SQL procedure.</summary>
    Procedure,

    /// <summary>Another SQL schema object: a function, view, table, type or synonym.</summary>
    Object,
}
