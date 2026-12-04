// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A symbol a file declares.</summary>
/// <param name="Kind">What kind of symbol it is.</param>
/// <param name="Name">Its simple name.</param>
/// <param name="Namespace">For a symbol declared in no other, its namespace or, in SQL, its schema.</param>
/// <param name="Within">The full name of the symbol it is declared in.</param>
/// <param name="Arity">How many type parameters it takes.</param>
/// <param name="Line">The line it is declared on, from 1.</param>
public sealed record Declaration(SymbolKind Kind, string Name, string? Namespace, string? Within, int Arity, int Line);
