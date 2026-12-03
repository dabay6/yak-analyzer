// The facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

#endregion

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

/// <summary>A symbol a file declares.</summary>
/// <param name="Kind">What kind of symbol it is.</param>
/// <param name="Name">Its simple name.</param>
/// <param name="Namespace">For a symbol declared in no other, its namespace or, in SQL, its schema.</param>
/// <param name="Within">The full name of the symbol it is declared in.</param>
/// <param name="Arity">How many type parameters it takes.</param>
/// <param name="Line">The line it is declared on, from 1.</param>
public sealed record Declaration(SymbolKind Kind, string Name, string? Namespace, string? Within, int Arity, int Line);

/// <summary>A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).</summary>
/// <param name="Name">The name as the code writes it, with the names before it that the code writes.</param>
/// <param name="Full">Its full name, when the reader resolved it.</param>
/// <param name="Namespaces">When it is not resolved, the namespaces its file brings in.</param>
/// <param name="Arity">How many type arguments the use gives it.</param>
public sealed record Target(string Name, string? Full, IReadOnlyList<string> Namespaces, int Arity)
{
    /// <summary>A use of a symbol the reader resolved to its full name.</summary>
    public static Target Resolved(string name, string full, int arity = 0) => new(name, full, [], arity);

    /// <summary>A use of a symbol the reader could not resolve, with the namespaces its file brings in.</summary>
    public static Target Unresolved(string name, IReadOnlyList<string> namespaces, int arity = 0) =>
        new(name, null, namespaces, arity);
}

/// <summary>Which argument of a call or an attribute: its position, from 0, or its name.</summary>
/// <param name="Index">The position, when the argument is given by position.</param>
/// <param name="Name">The name, when the argument is given by name.</param>
public sealed record Position(int? Index, string? Name)
{
    /// <summary>The argument at a position.</summary>
    public static Position At(int index) => new(index, null);

    /// <summary>The argument of a name.</summary>
    public static Position Named(string name) => new(null, name);
}

/// <summary>A string's value (yak-graph spec FACT-4).</summary>
public abstract record Value
{
    /// <summary>A value known only at run time.</summary>
    public static readonly Value Unknown = new UnknownValue();
}

/// <summary>A constant, with its value worked out where it is built from other constants.</summary>
/// <param name="Text">Its text.</param>
public sealed record Constant(string Text) : Value;

/// <summary>Constant text and run-time parts: each piece is text, or <c>null</c> for a run-time part.</summary>
/// <param name="Pieces">The pieces, in order.</param>
public sealed record Template(IReadOnlyList<string?> Pieces) : Value;

/// <summary>Not a constant and not a template: a value from run time.</summary>
public sealed record UnknownValue : Value;

/// <summary>The call a string or a reference is an argument of.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Position">Which of its arguments.</param>
/// <param name="Receiver">The call whose result it is made on, in the same method.</param>
public sealed record Argument(Target Call, Position Position, Receiver? Receiver);

/// <summary>A call whose result another call is made on: a step of a chain.</summary>
/// <param name="Call">The method or function called.</param>
/// <param name="Strings">Its string arguments.</param>
/// <param name="Outer">The call whose result this one is made on, in turn.</param>
public sealed record Receiver(Target Call, IReadOnlyList<Given> Strings, Receiver? Outer);

/// <summary>A string argument of a receiver's call.</summary>
/// <param name="Position">Which argument.</param>
/// <param name="Value">Its value.</param>
public sealed record Given(Position Position, Value Value);

/// <summary>A use of a symbol.</summary>
/// <param name="Within">The full name of the symbol the use is in, or <c>null</c> outside every symbol.</param>
/// <param name="To">The symbol it names.</param>
/// <param name="Call">When the use is an argument of a call, that call.</param>
/// <param name="Line">The line it is on.</param>
public sealed record Reference(string? Within, Target To, Argument? Call, int Line);

/// <summary>How a string is used (yak-graph spec FACT-1).</summary>
public abstract record Site;

/// <summary>As an argument of a call.</summary>
/// <param name="Argument">The call, and which of its arguments.</param>
public sealed record ArgumentSite(Argument Argument) : Site;

/// <summary>As an attribute's argument.</summary>
/// <param name="Name">The attribute.</param>
/// <param name="Position">Which of its arguments.</param>
public sealed record AttributeSite(Target Name, Position Position) : Site;

/// <summary>As the value assigned to a member of this name.</summary>
/// <param name="Member">The member's name.</param>
public sealed record AssignedSite(string Member) : Site;

/// <summary>As the value of a declared constant, a local assigned once, a property or a field, of this name.</summary>
/// <param name="Symbol">The symbol's name.</param>
public sealed record DeclaredSite(string Symbol) : Site;

/// <summary>A string constant the code uses, and where.</summary>
/// <param name="Within">The full name of the symbol it is in, or <c>null</c> outside every symbol.</param>
/// <param name="Value">Its value.</param>
/// <param name="Site">How it is used.</param>
/// <param name="Line">The line it is on.</param>
public sealed record StringUse(string? Within, Value Value, Site Site, int Line);

/// <summary>A type's relation to a type it implements or extends, or a member's to the member it implements or overrides.</summary>
/// <param name="From">The full name of the type or member, declared in this file.</param>
/// <param name="To">The type or member it implements, extends or overrides.</param>
/// <param name="Arguments">The type arguments it gives that type, in order (yak-graph spec CS-4).</param>
public sealed record Relation(string From, Target To, IReadOnlyList<Target> Arguments);

/// <summary>What one file holds.</summary>
/// <param name="Path">The file's path from the project's root, with <c>/</c> between folders.</param>
public sealed class FileFacts(string Path)
{
    /// <summary>The file's path from the project's root, with <c>/</c> between folders.</summary>
    public string Path { get; } = Path;

    /// <summary>Each symbol the file declares.</summary>
    public List<Declaration> Declarations { get; } = [];

    /// <summary>Each use of a symbol.</summary>
    public List<Reference> References { get; } = [];

    /// <summary>Each string constant the code uses, with where it is used.</summary>
    public List<StringUse> Strings { get; } = [];

    /// <summary>What the file's types implement or extend, and what its members implement or override.</summary>
    public List<Relation> Relations { get; } = [];
}

/// <summary>A package the project publishes or depends on (yak-graph spec FACT-6).</summary>
/// <param name="Ecosystem">Its ecosystem, <c>nuget</c> or <c>npm</c>.</param>
/// <param name="Name">Its name.</param>
/// <param name="Version">For a package published, the version the source states; for a dependency, the range it asks for.</param>
/// <param name="File">The file that names it, by its path from the root.</param>
/// <param name="Line">The line that names it.</param>
public sealed record Package(string Ecosystem, string Name, string? Version, string File, int Line);
