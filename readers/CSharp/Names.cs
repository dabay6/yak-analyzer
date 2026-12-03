// How the C# reader's facts name a symbol: its full name, its namespace, and whether a use of it is a fact
// (yak-graph spec FACT-3).

namespace Yak.Readers.CSharp;

#region USINGS

using Microsoft.CodeAnalysis;
using System;

#endregion

/// <summary>How the facts name a symbol.</summary>
internal static class Names
{
    #region Public Methods

    /// <summary>
    /// A symbol's full name: its namespace, or the full name of the type it is declared in, then its simple
    /// name, joined by <c>.</c>; a constructor is its type, a property's accessor its property, and an explicit
    /// implementation its plain name, as declared.
    /// </summary>
    /// <param name="symbol">The symbol.</param>
    /// <returns>Its full name.</returns>
    public static string Full(ISymbol symbol)
    {
        ArgumentNullException.ThrowIfNull(symbol);

        symbol = Normal(symbol);

        if (symbol is INamedTypeSymbol type)
        {
            return type.ContainingType is { } containing ? $"{Full(containing)}.{type.Name}"
                : Namespace(type) is { } name ? $"{name}.{type.Name}"
                : type.Name;
        }

        // An explicit implementation's name is qualified by its interface, as System.IDisposable.Dispose; the
        // file declares it by its plain name, the part after the last dot.
        var plain = symbol.Name[(symbol.Name.LastIndexOf('.') + 1)..];

        return symbol.ContainingType is { } owner ? $"{Full(owner)}.{plain}" : plain;
    }

    /// <summary>A type's namespace, or nothing for the global namespace.</summary>
    /// <param name="symbol">The type.</param>
    /// <returns>Its namespace, or <c>null</c> for the global namespace.</returns>
    public static string? Namespace(ISymbol symbol)
    {
        ArgumentNullException.ThrowIfNull(symbol);

        return symbol.ContainingNamespace is { IsGlobalNamespace: false } name ? name.ToDisplayString() : null;
    }

    /// <summary>Whether a symbol is one a use is a fact of: a type or a type's member, not a variable, a parameter or a namespace.</summary>
    /// <param name="symbol">The symbol.</param>
    /// <returns>Whether a use of it is a fact.</returns>
    public static bool IsSymbol(ISymbol symbol) =>
        Normal(symbol) is INamedTypeSymbol { TypeKind: not TypeKind.Error } or IMethodSymbol { MethodKind: not MethodKind.LocalFunction and not MethodKind.AnonymousFunction }
            or IPropertySymbol or IFieldSymbol or IEventSymbol;

    #endregion

    #region Private Methods

    /// <summary>The symbol a use names, as the facts name it: a generic's definition, a constructor's type, an accessor's property, an extension method as declared.</summary>
    private static ISymbol Normal(ISymbol symbol) =>
        symbol switch
        {
            IAliasSymbol alias => Normal(alias.Target),
            IMethodSymbol { MethodKind: MethodKind.Constructor or MethodKind.StaticConstructor } constructor => constructor.ContainingType.OriginalDefinition,
            IMethodSymbol { AssociatedSymbol: { } associated } => associated.OriginalDefinition,
            IMethodSymbol { ReducedFrom: { } reduced } => reduced.OriginalDefinition,
            _ => symbol.OriginalDefinition,
        };

    #endregion
}
