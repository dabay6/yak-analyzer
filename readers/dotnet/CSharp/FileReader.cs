// One C# file's facts, read from its syntax and its compilation's semantic model (yak-graph spec FACT-1 to
// FACT-4, FACT-7, FACT-8, CS-3, CS-4, CS-6; csharp-var-from-generic-call spec GUESS-1 to GUESS-4).

namespace Yak.Readers.CSharp;

#region USINGS

using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Protocol;
using System;
using System.Collections.Generic;
using System.Linq;

#endregion

/// <summary>Walks one C# file and adds its facts.</summary>
/// <param name="compilation">The file's project's compilation.</param>
/// <param name="model">The file's semantic model.</param>
/// <param name="namespaces">The namespaces the file brings in, for each name it uses that cannot be resolved.</param>
/// <param name="file">The file's facts.</param>
internal sealed class FileReader(CSharpCompilation compilation, SemanticModel model, IReadOnlyList<string> namespaces, FileFacts file)
    : CSharpSyntaxWalker
{
    #region Static Fields and Constants

    /// <summary>How many steps of a chain of calls, or of constants built from constants, are followed.</summary>
    private const int Deepest = 16;

    #endregion

    #region Private Fields

    /// <summary>The members the file declares, by full name, so a method's overloads are one symbol.</summary>
    private readonly HashSet<string> declared = new(StringComparer.Ordinal);

    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line)> seen = [];

    /// <summary>The values given to calls already noted, so a value given twice on one line to one call's argument is one use.</summary>
    private readonly HashSet<(string? Within, string Name, string? Full, int Line, string Call, Position Position)> given = [];

    /// <summary>The relations already noted.</summary>
    private readonly HashSet<(string From, string? Full, string Name)> related = [];

    #endregion

    #region Public Methods

    /// <inheritdoc />
    public override void VisitClassDeclaration(ClassDeclarationSyntax node)
    {
        Type(node);
        base.VisitClassDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitStructDeclaration(StructDeclarationSyntax node)
    {
        Type(node);
        base.VisitStructDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitInterfaceDeclaration(InterfaceDeclarationSyntax node)
    {
        Type(node);
        base.VisitInterfaceDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitRecordDeclaration(RecordDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        Type(node);

        // A record's positional parameters are its properties.
        foreach (var parameter in node.ParameterList?.Parameters ?? [])
        {
            if (Declared(node) is { } type)
            {
                Member(type, parameter.Identifier);
            }
        }

        base.VisitRecordDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitEnumDeclaration(EnumDeclarationSyntax node)
    {
        Type(node);
        base.VisitEnumDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitDelegateDeclaration(DelegateDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        if (model.GetDeclaredSymbol(node) is { } symbol)
        {
            Declare(symbol, node.Identifier);
        }

        base.VisitDelegateDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitMethodDeclaration(MethodDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);
        base.VisitMethodDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitPropertyDeclaration(PropertyDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);

        // A property's value, from its initializer or its body, when it is a string (yak-graph spec FACT-1).
        var value = node.Initializer?.Value ?? node.ExpressionBody?.Expression ?? Returned(node.AccessorList);

        if (value is not null && Within(node) is { } within && StringValue(value, 0) is { } text and not UnknownValue)
        {
            file.Strings.Add(new StringUse(within, text, new DeclaredSite(node.Identifier.ValueText), Line(value)));
        }

        base.VisitPropertyDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitEventDeclaration(EventDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);
        base.VisitEventDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitEnumMemberDeclaration(EnumMemberDeclarationSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);
        MemberOf(node, node.Identifier);
        base.VisitEnumMemberDeclaration(node);
    }

    /// <inheritdoc />
    public override void VisitVariableDeclarator(VariableDeclaratorSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var symbol = model.GetDeclaredSymbol(node);

        if (symbol is IFieldSymbol or IEventSymbol)
        {
            MemberOf(node, node.Identifier);
        }

        // A string a constant, a field or a local assigned once is declared with (yak-graph spec FACT-1).
        if (node.Initializer?.Value is { } value
            && (symbol is IFieldSymbol || (symbol is ILocalSymbol local && AssignedOnce(local)))
            && StringValue(value, 0) is { } text and not UnknownValue)
        {
            file.Strings.Add(new StringUse(Within(node), text, new DeclaredSite(node.Identifier.ValueText), Line(value)));
        }

        base.VisitVariableDeclarator(node);
    }

    /// <inheritdoc />
    public override void VisitIdentifierName(IdentifierNameSyntax node)
    {
        Use(node);
        base.VisitIdentifierName(node);
    }

    /// <inheritdoc />
    public override void VisitGenericName(GenericNameSyntax node)
    {
        Use(node);
        base.VisitGenericName(node);
    }

    /// <inheritdoc />
    public override void VisitArgument(ArgumentSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // A string given to a call, by position or by name (yak-graph spec FACT-1, FACT-4).
        if (node.Parent is BaseArgumentListSyntax list && Called(list.Parent) is { } call && StringValue(node.Expression, 0) is { } value)
        {
            var site = new ArgumentSite(new Argument(call, Position(node, list), Receiver(list.Parent)));

            file.Strings.Add(new StringUse(Within(node), value, site, Line(node)));
        }

        // A value given to a call, as a reference to its type, with the call (yak-graph spec FACT-8).
        if (node.Parent is ArgumentListSyntax { Parent: InvocationExpressionSyntax invocation } arguments
            && Called(invocation) is { } called && ValueType(node.Expression) is { } type)
        {
            var within = Within(node);
            var position = Position(node, arguments);
            var line = Line(node);

            if (given.Add((within, type.Name, type.Full, line, called.Name, position)))
            {
                file.References.Add(new Reference(within, type, new Argument(called, position, Receiver(invocation)), line));
            }
        }

        base.VisitArgument(node);
    }

    /// <inheritdoc />
    public override void VisitAttribute(AttributeSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var name = Target(node.Name, model.GetTypeInfo(node).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } type ? type : null);
        var withins = Withins(node);
        var on = On(node);
        var arguments = node.ArgumentList?.Arguments ?? [];
        var index = 0;

        foreach (var argument in arguments)
        {
            Position position = argument.NameEquals is { } equals ? Protocol.Position.Named(equals.Name.Identifier.ValueText)
                : argument.NameColon is { } colon ? Protocol.Position.Named(colon.Name.Identifier.ValueText)
                : Protocol.Position.At(index++);

            if (StringValue(argument.Expression, 0) is { } value)
            {
                foreach (var within in withins)
                {
                    file.Strings.Add(new StringUse(within, value, new AttributeSite(name, position, on), Line(argument)));
                }
            }
        }

        // An attribute given no positional argument gives the empty template (yak-graph spec FACT-7).
        if (index == 0)
        {
            foreach (var within in withins)
            {
                file.Strings.Add(new StringUse(within, new Constant(string.Empty), new AttributeSite(name, Protocol.Position.At(0), on), Line(node)));
            }
        }

        base.VisitAttribute(node);
    }

    /// <inheritdoc />
    public override void VisitAssignmentExpression(AssignmentExpressionSyntax node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // A string assigned to a member, in an assignment or an object initializer (yak-graph spec FACT-1).
        var member = node.Left switch
        {
            MemberAccessExpressionSyntax access => access.Name.Identifier.ValueText,
            MemberBindingExpressionSyntax binding => binding.Name.Identifier.ValueText,
            IdentifierNameSyntax name when node.Parent is InitializerExpressionSyntax || model.GetSymbolInfo(name).Symbol is IFieldSymbol or IPropertySymbol =>
                name.Identifier.ValueText,
            _ => null,
        };

        if (node.IsKind(SyntaxKind.SimpleAssignmentExpression) && member is not null && StringValue(node.Right, 0) is { } value and not UnknownValue)
        {
            file.Strings.Add(new StringUse(Within(node), value, new AssignedSite(member), Line(node.Right)));
        }

        base.VisitAssignmentExpression(node);
    }

    #endregion

    #region Private Methods

    /// <summary>A type the file declares, and what it implements or extends.</summary>
    private void Type(BaseTypeDeclarationSyntax node)
    {
        if (model.GetDeclaredSymbol(node) is not INamedTypeSymbol symbol)
        {
            return;
        }

        Declare(symbol, node.Identifier);

        var from = Names.Full(symbol);

        // A type relates to each type its base list names, with the type arguments it gives (yak-graph spec CS-4).
        foreach (var written in node.BaseList?.Types ?? [])
        {
            var type = model.GetTypeInfo(written.Type).Type as INamedTypeSymbol;
            var arguments = (Last(written.Type) as GenericNameSyntax)?.TypeArgumentList.Arguments
                .Select(argument => Target(argument, model.GetTypeInfo(argument).Type as INamedTypeSymbol))
                .ToList() ?? [];

            Relate(from, Target(written.Type, type is { TypeKind: not TypeKind.Error } ? type : null), arguments);
        }
    }

    /// <summary>A member the file declares, and the interface or base member it implements or overrides.</summary>
    private void MemberOf(SyntaxNode node, SyntaxToken identifier)
    {
        var symbol = model.GetDeclaredSymbol(node);

        if (symbol?.ContainingType is not { } type)
        {
            return;
        }

        Member(type, identifier);

        var from = Names.Full(symbol);

        foreach (var implemented in Implemented(symbol))
        {
            Relate(from, Protocol.Target.Resolved($"{implemented.ContainingType.Name}.{implemented.Name}", Names.Full(implemented.OriginalDefinition)), []);
        }
    }

    /// <summary>A member of a type, declared once for each name, so a method's overloads are one symbol.</summary>
    private void Member(INamedTypeSymbol type, SyntaxToken identifier)
    {
        var within = Names.Full(type);

        if (declared.Add($"{within}.{identifier.ValueText}"))
        {
            file.Declarations.Add(new Declaration(Protocol.SymbolKind.Member, identifier.ValueText, null, within, 0, Line(identifier)));
        }
    }

    /// <summary>A type's declaration.</summary>
    private void Declare(INamedTypeSymbol symbol, SyntaxToken identifier)
    {
        var outer = symbol.ContainingType is { } containing ? Names.Full(containing) : null;

        file.Declarations.Add(new Declaration(
            Protocol.SymbolKind.Type, symbol.Name, outer is null ? Names.Namespace(symbol) : null, outer, symbol.Arity, Line(identifier)));
    }

    /// <summary>
    /// The members a member implements or overrides: an interface's, or a base type's, as the compiler says; and
    /// the interface members it matches where the compiler found no implementation (yak-graph spec CS-6).
    /// </summary>
    private IEnumerable<ISymbol> Implemented(ISymbol symbol) => Compiled(symbol).Concat(Matched(symbol));

    /// <summary>The members a member implements or overrides, as the compiler says: an interface's, or a base type's.</summary>
    private static IEnumerable<ISymbol> Compiled(ISymbol symbol)
    {
        var overridden = Overridden(symbol);

        if (overridden is not null)
        {
            yield return overridden;
        }

        var explicitly = symbol switch
        {
            IMethodSymbol method => method.ExplicitInterfaceImplementations.Cast<ISymbol>(),
            IPropertySymbol property => property.ExplicitInterfaceImplementations,
            IEventSymbol @event => @event.ExplicitInterfaceImplementations,
            _ => [],
        };

        foreach (var member in explicitly)
        {
            yield return member;
        }

        foreach (var @interface in symbol.ContainingType.AllInterfaces)
        {
            foreach (var member in @interface.GetMembers(symbol.Name))
            {
                if (SymbolEqualityComparer.Default.Equals(symbol.ContainingType.FindImplementationForInterfaceMember(member), symbol))
                {
                    yield return member;
                }
            }
        }
    }

    /// <summary>
    /// The interface members of a member's type that the compiler found no implementation for and whose signature
    /// holds a type the reader cannot resolve, that the member matches: of its name and kind, with its signature
    /// once the interface's type arguments are put in, compared as written; for an explicit implementation, only
    /// those of the interface it names (yak-graph spec CS-6).
    /// </summary>
    private IEnumerable<ISymbol> Matched(ISymbol symbol)
    {
        var specifier = symbol.DeclaringSyntaxReferences
            .Select(reference => reference.GetSyntax() switch
            {
                MethodDeclarationSyntax method => method.ExplicitInterfaceSpecifier,
                BasePropertyDeclarationSyntax property => property.ExplicitInterfaceSpecifier,
                _ => null,
            })
            .FirstOrDefault(found => found is not null);
        var named = specifier is null ? null : Model(specifier).GetSymbolInfo(specifier.Name).Symbol;

        // An explicit implementation's name is qualified by its interface; the interface member has the plain name.
        var name = symbol.Name[(symbol.Name.LastIndexOf('.') + 1)..];

        if (Signature(symbol) is not { } signature)
        {
            yield break;
        }

        foreach (var @interface in symbol.ContainingType.AllInterfaces)
        {
            if (specifier is not null && !SymbolEqualityComparer.Default.Equals(named, @interface))
            {
                continue;
            }

            foreach (var member in @interface.GetMembers(name))
            {
                if (symbol.ContainingType.FindImplementationForInterfaceMember(member) is null
                    && Signature(member) is { } wanted && wanted.Types.Any(HoldsUnresolved) && Alike(signature, wanted))
                {
                    yield return member;
                }
            }
        }
    }

    /// <summary>
    /// A member's signature, as an interface member is matched by (yak-graph spec CS-6): its kind, its number of
    /// type parameters, each parameter's modifier, and its parameter types then its return type; nothing for a
    /// member that is not a method, a property, an indexer or an event.
    /// </summary>
    private static (string Kind, int Arity, List<RefKind> Modifiers, List<ITypeSymbol> Types)? Signature(ISymbol symbol) =>
        symbol switch
        {
            IMethodSymbol { MethodKind: MethodKind.Ordinary or MethodKind.ExplicitInterfaceImplementation } method =>
                ("method", method.Arity, [.. method.Parameters.Select(parameter => parameter.RefKind)],
                    [.. method.Parameters.Select(parameter => parameter.Type), method.ReturnType]),
            IPropertySymbol property => (property.IsIndexer ? "indexer" : "property", 0, [.. property.Parameters.Select(parameter => parameter.RefKind)],
                [.. property.Parameters.Select(parameter => parameter.Type), property.Type]),
            IEventSymbol @event => ("event", 0, [], [@event.Type]),
            _ => null,
        };

    /// <summary>Whether two signatures are alike: the same kind, type parameters, modifiers and types as written.</summary>
    private static bool Alike(
        (string Kind, int Arity, List<RefKind> Modifiers, List<ITypeSymbol> Types) member,
        (string Kind, int Arity, List<RefKind> Modifiers, List<ITypeSymbol> Types) wanted) =>
        member.Kind == wanted.Kind && member.Arity == wanted.Arity && member.Modifiers.SequenceEqual(wanted.Modifiers)
            && member.Types.Select(AsWritten).SequenceEqual(wanted.Types.Select(AsWritten), StringComparer.Ordinal);

    /// <summary>Whether a type is one the reader cannot resolve, or is built from one, as <c>Task&lt;Outcome&gt;</c>.</summary>
    private static bool HoldsUnresolved(ITypeSymbol type) =>
        type switch
        {
            { TypeKind: TypeKind.Error } => true,
            IArrayTypeSymbol array => HoldsUnresolved(array.ElementType),
            IPointerTypeSymbol pointer => HoldsUnresolved(pointer.PointedAtType),
            INamedTypeSymbol named => named.TypeArguments.Any(HoldsUnresolved),
            _ => false,
        };

    /// <summary>
    /// A type as a signature is compared by (yak-graph spec CS-6): a resolved type by its full name, an unresolved
    /// one by its written name without a namespace, each with its type arguments; a method's type parameter by its
    /// position, a type's by its name.
    /// </summary>
    private static string AsWritten(ITypeSymbol type) =>
        type switch
        {
            INamedTypeSymbol { TypeKind: TypeKind.Error } unresolved => unresolved.Name + Arguments(unresolved),
            IArrayTypeSymbol array => $"{AsWritten(array.ElementType)}[{new string(',', array.Rank - 1)}]",
            IPointerTypeSymbol pointer => $"{AsWritten(pointer.PointedAtType)}*",
            ITypeParameterSymbol { TypeParameterKind: TypeParameterKind.Method } parameter => $"!!{parameter.Ordinal}",
            ITypeParameterSymbol parameter => $"!{parameter.Name}",
            INamedTypeSymbol named => Names.Full(named) + Arguments(named),
            _ => type.ToDisplayString(),
        };

    /// <summary>A generic type's type arguments as a signature is compared by, or nothing for a type with none.</summary>
    private static string Arguments(INamedTypeSymbol type) =>
        type.TypeArguments.Length == 0 ? string.Empty : $"<{string.Join(",", type.TypeArguments.Select(AsWritten))}>";

    /// <summary>
    /// The type of a value given to a call, as a reference names it (yak-graph spec FACT-8): a type the reader's
    /// projects declare, by its full name; one not resolved, as written where the value is declared; nothing for a
    /// type's name, an object created by a type written there (its name's own use is the reference), a type
    /// parameter, or a type of the framework or a package that resolves.
    /// </summary>
    private Target? ValueType(ExpressionSyntax expression)
    {
        var value = Unwrapped(expression);

        if (value is ObjectCreationExpressionSyntax || Bound(value) is ITypeSymbol or INamespaceSymbol or IAliasSymbol)
        {
            return null;
        }

        return Model(value).GetTypeInfo(value).Type switch
        {
            { TypeKind: TypeKind.Error } => WrittenType(value, 0),
            INamedTypeSymbol { IsAnonymousType: false } named when named.Locations.Any(location => location.IsInSource) =>
                Protocol.Target.Resolved(named.Name, Names.Full(named), named.Arity),
            _ => null,
        };
    }

    /// <summary>
    /// The type written where a value of a type not resolved is declared: a parameter's or a local's declared type,
    /// a <c>var</c> local's <c>new</c> expression's type, a <c>with</c> expression's operand's, followed until a
    /// type is written, or a guessable call's guessed type (csharp-var-from-generic-call spec GUESS-4); nothing for
    /// a type parameter or a value with no written type (yak-graph spec FACT-8).
    /// </summary>
    private Target? WrittenType(ExpressionSyntax expression, int depth)
    {
        if (depth == Deepest)
        {
            return null;
        }

        switch (Unwrapped(expression))
        {
            case WithExpressionSyntax with:
                return WrittenType(with.Expression, depth + 1);
            case ObjectCreationExpressionSyntax creation:
                return UnresolvedType(creation.Type);
            case InvocationExpressionSyntax invocation:
                return Guessed(invocation) is { } guessed ? Protocol.Target.Resolved(guessed.Name, Names.Full(guessed), guessed.Arity) : null;
            case IdentifierNameSyntax name:
                var declaration = Model(name).GetSymbolInfo(name).Symbol switch
                {
                    { } symbol when symbol is IParameterSymbol or ILocalSymbol => symbol.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax(),
                    _ => null,
                };

                return declaration switch
                {
                    ParameterSyntax { Type: { } type } => UnresolvedType(type),
                    VariableDeclaratorSyntax { Parent: VariableDeclarationSyntax { Type.IsVar: true } } declarator =>
                        declarator.Initializer?.Value is { } initial ? WrittenType(initial, depth + 1) : null,
                    VariableDeclaratorSyntax { Parent: VariableDeclarationSyntax { Type: { } type } } => UnresolvedType(type),
                    ForEachStatementSyntax { Type.IsVar: false } loop => UnresolvedType(loop.Type),
                    _ => null,
                };
            default:
                return null;
        }
    }

    /// <summary>A written type the reader cannot resolve, as a use names it; nothing for a type parameter or one that resolves.</summary>
    private Target? UnresolvedType(TypeSyntax type) =>
        Model(type).GetTypeInfo(type).Type is { TypeKind: TypeKind.Error } ? Target(type, null) : null;

    /// <summary>
    /// The type a call's result is guessed to have when the compiler cannot type it
    /// (csharp-var-from-generic-call spec GUESS-1): its one type argument, when no method of the call's name that
    /// takes one type parameter is in sight, as with
    /// <c>services.GetRequiredService&lt;IRepository&gt;()</c> from a package the reader never loads, and that argument
    /// is a class, interface, struct or enum declared in the analyzed code. It is a guess: an unseen method may
    /// return something else, so a type of a package, the runtime, a type parameter, an array or a tuple is never
    /// guessed, and a type the compiler gives the call is never replaced.
    /// </summary>
    private INamedTypeSymbol? Guessed(InvocationExpressionSyntax invocation)
    {
        var name = invocation.Expression switch
        {
            GenericNameSyntax generic => generic,
            MemberAccessExpressionSyntax { Name: GenericNameSyntax generic } => generic,
            MemberBindingExpressionSyntax { Name: GenericNameSyntax generic } => generic,
            _ => null,
        };
        var info = Model(invocation).GetSymbolInfo(invocation);

        if (name?.TypeArgumentList.Arguments is not [{ } argument] || info.Symbol is not null
            || info.CandidateSymbols.Any(candidate => candidate is IMethodSymbol { Arity: 1 })
            || Model(invocation).GetTypeInfo(invocation).Type is not { TypeKind: TypeKind.Error })
        {
            return null;
        }

        return Model(argument).GetTypeInfo(argument).Type is INamedTypeSymbol
            {
                TypeKind: TypeKind.Class or TypeKind.Interface or TypeKind.Struct or TypeKind.Enum, IsTupleType: false,
            } type && type.Locations.Any(location => location.IsInSource)
            ? type
            : null;
    }

    /// <summary>
    /// The type a value is guessed to have (csharp-var-from-generic-call spec GUESS-2): a guessable call's, or a
    /// <c>var</c> local's whose initializer has one, followed through locals.
    /// </summary>
    private INamedTypeSymbol? GuessedType(ExpressionSyntax expression, int depth) =>
        depth == Deepest
            ? null
            : Unwrapped(expression) switch
            {
                InvocationExpressionSyntax invocation => Guessed(invocation),
                IdentifierNameSyntax name when Model(name).GetSymbolInfo(name).Symbol is ILocalSymbol local
                    && local.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax() is VariableDeclaratorSyntax
                    {
                        Parent: VariableDeclarationSyntax { Type.IsVar: true }, Initializer.Value: { } initial,
                    } => GuessedType(initial, depth + 1),
                _ => null,
            };

    /// <summary>
    /// The member a name names on a value whose type is guessed, as the compiler's lookup finds it on that type, an
    /// override standing for what it overrides; nothing when it finds none, or members of more than one full name
    /// (csharp-var-from-generic-call spec GUESS-3).
    /// </summary>
    private ISymbol? GuessedMember(SimpleNameSyntax node)
    {
        var receiver = node.Parent switch
        {
            MemberAccessExpressionSyntax access when access.Name == node => access.Expression,
            MemberBindingExpressionSyntax binding when binding.Name == node =>
                binding.Ancestors().OfType<ConditionalAccessExpressionSyntax>()
                    .FirstOrDefault(access => access.WhenNotNull.Span.Contains(binding.Span))?.Expression,
            _ => null,
        };

        if (receiver is null || GuessedType(receiver, 0) is not { } type)
        {
            return null;
        }

        var found = Model(node).LookupSymbols(node.SpanStart, type, node.Identifier.ValueText).Where(Names.IsSymbol).ToList();
        var overridden = new HashSet<ISymbol>(
            found.Select(Overridden).OfType<ISymbol>().Select(member => member.OriginalDefinition), SymbolEqualityComparer.Default);
        var members = found.Where(member => !overridden.Contains(member.OriginalDefinition)
            && !found.Any(other => Hides(other, member))).ToList();

        return OneByName(members);
    }

    /// <summary>
    /// Whether a member hides another with <c>new</c>: of the same kind, type-parameter count, and parameter types and
    /// ref kinds, and declared in a type that inherits the other's (csharp-var-from-generic-call spec GUESS-3).
    /// </summary>
    private static bool Hides(ISymbol member, ISymbol hidden) =>
        member.Kind == hidden.Kind
        && member.ContainingType is { } type
        && hidden.ContainingType is { } other
        && Inherits(type.OriginalDefinition, other.OriginalDefinition)
        && (member as IMethodSymbol)?.Arity == (hidden as IMethodSymbol)?.Arity
        && Parameters(member).Select(parameter => parameter.RefKind)
            .SequenceEqual(Parameters(hidden).Select(parameter => parameter.RefKind))
        && Parameters(member).Zip(Parameters(hidden)).All(pair => SameType(pair.First.Type, pair.Second.Type));

    /// <summary>
    /// Whether two parameter types are the same, a method's type parameter matching the other method's at the same
    /// position (csharp-var-from-generic-call spec GUESS-3).
    /// </summary>
    private static bool SameType(ITypeSymbol type, ITypeSymbol other) =>
        type is ITypeParameterSymbol { TypeParameterKind: TypeParameterKind.Method } parameter
        && other is ITypeParameterSymbol { TypeParameterKind: TypeParameterKind.Method } otherParameter
            ? parameter.Ordinal == otherParameter.Ordinal
            : SymbolEqualityComparer.Default.Equals(type, other);

    /// <summary>Whether a type derives from or extends another, other than itself.</summary>
    private static bool Inherits(INamedTypeSymbol type, INamedTypeSymbol other) =>
        type.AllInterfaces.Any(implemented => SymbolEqualityComparer.Default.Equals(implemented.OriginalDefinition, other))
        || (type.BaseType is { } parent
            && (SymbolEqualityComparer.Default.Equals(parent.OriginalDefinition, other) || Inherits(parent.OriginalDefinition, other)));

    /// <summary>A method's or an indexer's parameters; none for any other member.</summary>
    private static IEnumerable<IParameterSymbol> Parameters(ISymbol member) => member switch
    {
        IMethodSymbol method => method.Parameters,
        IPropertySymbol property => property.Parameters,
        _ => [],
    };

    /// <summary>The member a method, a property or an event overrides; nothing for any other.</summary>
    private static ISymbol? Overridden(ISymbol symbol) =>
        symbol switch
        {
            IMethodSymbol method => method.OverriddenMethod,
            IPropertySymbol property => property.OverriddenProperty,
            IEventSymbol @event => @event.OverriddenEvent,
            _ => null,
        };

    /// <summary>A relation, noted once.</summary>
    private void Relate(string from, Target to, List<Target> arguments)
    {
        if (related.Add((from, to.Full, to.Name)))
        {
            file.Relations.Add(new Relation(from, to, arguments));
        }
    }

    /// <summary>A use of a type or a member by a name (yak-graph spec FACT-1, FACT-3).</summary>
    private void Use(SimpleNameSyntax node)
    {
        // A namespace's own name, the names using directives bring in, an argument's name and `nameof` are no
        // uses.
        if (node.IsVar || node.Parent is NameColonSyntax or NameEqualsSyntax || IsNameOf(node.Parent)
            || node.AncestorsAndSelf().Any(ancestor => ancestor is UsingDirectiveSyntax
                || ancestor.Parent is BaseNamespaceDeclarationSyntax declaration && declaration.Name == ancestor))
        {
            return;
        }

        var symbol = Bound(node) ?? GuessedMember(node);

        if (symbol is null ? !Named(node) : !Names.IsSymbol(symbol))
        {
            return;
        }

        var target = Target(node, symbol);
        var line = Line(node);

        foreach (var within in Withins(node))
        {
            if (seen.Add((within, target.Name, target.Full, line)))
            {
                file.References.Add(new Reference(within, target, Argument(node), line));
            }
        }
    }

    /// <summary>
    /// Whether a name no symbol is bound to is a name of its own: written alone, or after a type or a
    /// namespace; not a member of a value, as <c>app.Services</c>, whose type is not resolved.
    /// </summary>
    private bool Named(SimpleNameSyntax node) =>
        node.Parent switch
        {
            MemberAccessExpressionSyntax access when access.Name == node => TypeLike(access.Expression) is not null,
            MemberBindingExpressionSyntax => false,
            _ => true,
        };

    /// <summary>When a use is an argument of a call, as <c>new GetItem(id)</c> passed to <c>Send</c>, that call.</summary>
    private Argument? Argument(SimpleNameSyntax node)
    {
        SyntaxNode use = node;

        while (use.Parent is MemberAccessExpressionSyntax access && access.Name == use || use.Parent is QualifiedNameSyntax qualified && qualified.Right == use)
        {
            use = use.Parent;
        }

        if (use.Parent is ObjectCreationExpressionSyntax creation && creation.Type == use)
        {
            use = creation;
        }

        return use.Parent is ArgumentSyntax argument && argument.Parent is ArgumentListSyntax list && list.Parent is InvocationExpressionSyntax
            && Called(list.Parent) is { } call
                ? new Argument(call, Position(argument, list), Receiver(list.Parent))
                : null;
    }

    /// <summary>The method or type a call or an object creation calls, as a target; nothing when it is not called by a name.</summary>
    private Target? Called(SyntaxNode? call)
    {
        switch (call)
        {
            case InvocationExpressionSyntax invocation when !IsNameOf(invocation):
                var name = invocation.Expression switch
                {
                    SimpleNameSyntax simple => simple,
                    MemberAccessExpressionSyntax access => access.Name,
                    MemberBindingExpressionSyntax binding => binding.Name,
                    _ => null,
                };

                return name is null ? null : Target(name, Bound(invocation) ?? GuessedMember(name));
            case ObjectCreationExpressionSyntax creation:
                return Target(creation.Type, model.GetTypeInfo(creation).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } type ? type : null);
            case ImplicitObjectCreationExpressionSyntax implicitly:
                return model.GetTypeInfo(implicitly).Type is INamedTypeSymbol { TypeKind: not TypeKind.Error } created
                    ? Protocol.Target.Resolved(created.Name, Names.Full(created), created.Arity)
                    : null;
            default:
                return null;
        }
    }

    /// <summary>
    /// The call whose result a call is made on, in the same method: directly, or through a local variable
    /// assigned once from it; with its string arguments and, in turn, its own (yak-graph spec FACT-1).
    /// </summary>
    private Receiver? Receiver(SyntaxNode? call, int depth = 0)
    {
        if (depth == Deepest || call is not InvocationExpressionSyntax { Expression: MemberAccessExpressionSyntax access })
        {
            return null;
        }

        var on = Unwrapped(access.Expression);

        if (on is IdentifierNameSyntax variable && model.GetSymbolInfo(variable).Symbol is ILocalSymbol local && AssignedOnce(local))
        {
            on = local.DeclaringSyntaxReferences.Select(reference => reference.GetSyntax()).OfType<VariableDeclaratorSyntax>()
                .FirstOrDefault()?.Initializer?.Value is { } value ? Unwrapped(value) : null;
        }

        if (on is not InvocationExpressionSyntax outer || Called(outer) is not { } target)
        {
            return null;
        }

        var strings = new List<Given>();

        foreach (var argument in outer.ArgumentList.Arguments)
        {
            if (StringValue(argument.Expression, 0) is { } value)
            {
                strings.Add(new Given(Position(argument, outer.ArgumentList), value));
            }
        }

        return new Receiver(target, strings, Receiver(outer, depth + 1));
    }

    /// <summary>Whether a node is a <c>nameof</c>, which the compiler makes a constant and calls nothing.</summary>
    private bool IsNameOf(SyntaxNode? node) =>
        node is InvocationExpressionSyntax { Expression: IdentifierNameSyntax { Identifier.ValueText: "nameof" } } invocation
            && Model(invocation).GetConstantValue(invocation).HasValue;

    /// <summary>An argument's position, from 0, or its name.</summary>
    private static Position Position(ArgumentSyntax argument, BaseArgumentListSyntax list) =>
        argument.NameColon is { } colon ? Protocol.Position.Named(colon.Name.Identifier.ValueText) : Protocol.Position.At(list.Arguments.IndexOf(argument));

    /// <summary>
    /// A string's value: a constant, worked out where it is built from constants or from a property returning
    /// one; a template of constant text and holes; a value known only at run time; or nothing when the
    /// expression is not a string (yak-graph spec FACT-4).
    /// </summary>
    private Value? StringValue(ExpressionSyntax expression, int depth)
    {
        var expressionModel = Model(expression);

        if (expressionModel.GetConstantValue(expression) is { HasValue: true, Value: string text })
        {
            return new Constant(text);
        }

        var pieces = depth < Deepest ? Pieces(expression, depth) : null;

        if (pieces is not null)
        {
            return pieces.Contains(null) ? new Template(Merged(pieces)) : new Constant(string.Concat(pieces));
        }

        if (depth < Deepest && expressionModel.GetSymbolInfo(expression).Symbol is IPropertySymbol property
            && property.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax() is PropertyDeclarationSyntax declaration
            && (declaration.ExpressionBody?.Expression ?? Returned(declaration.AccessorList) ?? (IsGetOnly(declaration) ? declaration.Initializer?.Value : null)) is { } returned
            && StringValue(returned, depth + 1) is Constant constant)
        {
            return constant;
        }

        var type = expressionModel.GetTypeInfo(expression).Type;

        return type?.SpecialType == SpecialType.System_String ? Value.Unknown : null;
    }

    /// <summary>The pieces of an interpolated string or a string concatenation, each text or <c>null</c> for a hole; nothing for any other expression.</summary>
    private List<string?>? Pieces(ExpressionSyntax expression, int depth)
    {
        switch (expression)
        {
            case InterpolatedStringExpressionSyntax interpolated:
                var pieces = new List<string?>();

                foreach (var content in interpolated.Contents)
                {
                    pieces.Add(content switch
                    {
                        InterpolatedStringTextSyntax text => text.TextToken.ValueText,
                        InterpolationSyntax { AlignmentClause: null, FormatClause: null } hole =>
                            StringValue(hole.Expression, depth + 1) is Constant constant ? constant.Text : null,
                        _ => null,
                    });
                }

                return pieces;
            case BinaryExpressionSyntax binary when binary.IsKind(SyntaxKind.AddExpression)
                && Model(binary).GetTypeInfo(binary).Type?.SpecialType == SpecialType.System_String:
                return [.. Part(binary.Left, depth), .. Part(binary.Right, depth)];
            case ParenthesizedExpressionSyntax parenthesized:
                return Pieces(parenthesized.Expression, depth);
            default:
                return null;
        }
    }

    /// <summary>One side of a concatenation, as pieces.</summary>
    private List<string?> Part(ExpressionSyntax side, int depth) =>
        StringValue(side, depth + 1) switch
        {
            Constant constant => [constant.Text],
            Template template => [.. template.Pieces],
            _ => [null],
        };

    /// <summary>A template's pieces with adjacent text joined, and empty text left out.</summary>
    private static List<string?> Merged(List<string?> pieces)
    {
        var merged = new List<string?>();

        foreach (var piece in pieces)
        {
            if (piece is null)
            {
                merged.Add(null);
            }
            else if (piece.Length > 0)
            {
                if (merged.Count > 0 && merged[^1] is { } before)
                {
                    merged[^1] = before + piece;
                }
                else
                {
                    merged.Add(piece);
                }
            }
        }

        return merged;
    }

    /// <summary>The expression a property's <c>get</c> returns, when its body is that one return.</summary>
    private static ExpressionSyntax? Returned(AccessorListSyntax? accessors) =>
        accessors?.Accessors.FirstOrDefault(accessor => accessor.IsKind(SyntaxKind.GetAccessorDeclaration)) is { } get
            ? get.ExpressionBody?.Expression ?? (get.Body?.Statements is [ReturnStatementSyntax { Expression: { } returned }] ? returned : null)
            : null;

    /// <summary>Whether a property has a <c>get</c> and no <c>set</c> or <c>init</c>, so its initializer is the value it always returns.</summary>
    private static bool IsGetOnly(PropertyDeclarationSyntax property) =>
        property.AccessorList?.Accessors is [{ Body: null, ExpressionBody: null } only] && only.IsKind(SyntaxKind.GetAccessorDeclaration);

    /// <summary>Whether a local variable is assigned only where it is declared.</summary>
    private bool AssignedOnce(ILocalSymbol local)
    {
        var declaration = local.DeclaringSyntaxReferences.FirstOrDefault()?.GetSyntax();
        var body = declaration?.Ancestors().FirstOrDefault(ancestor => ancestor is BaseMethodDeclarationSyntax or AccessorDeclarationSyntax
            or LocalFunctionStatementSyntax or AnonymousFunctionExpressionSyntax or GlobalStatementSyntax or CompilationUnitSyntax);

        if (declaration is not VariableDeclaratorSyntax { Initializer: not null } || body is null)
        {
            return false;
        }

        // A global statement is always in a compilation unit, so its Parent is not null.
        var scope = body is GlobalStatementSyntax ? body.Parent! : body;

        return !scope.DescendantNodes().Any(node => node switch
        {
            AssignmentExpressionSyntax assignment => Refers(assignment.Left, local),
            PrefixUnaryExpressionSyntax or PostfixUnaryExpressionSyntax => node.ChildNodes().Any(operand => Refers(operand, local)),
            ArgumentSyntax argument => !argument.RefKindKeyword.IsKind(SyntaxKind.None) && Refers(argument.Expression, local),
            _ => false,
        });
    }

    /// <summary>Whether an expression names a local variable.</summary>
    private bool Refers(SyntaxNode expression, ILocalSymbol local) =>
        expression is IdentifierNameSyntax name && SymbolEqualityComparer.Default.Equals(Model(name).GetSymbolInfo(name).Symbol, local);

    /// <summary>An expression without the parentheses or the <c>!</c> around it.</summary>
    private static ExpressionSyntax Unwrapped(ExpressionSyntax expression) =>
        expression switch
        {
            ParenthesizedExpressionSyntax parenthesized => Unwrapped(parenthesized.Expression),
            PostfixUnaryExpressionSyntax postfix when postfix.IsKind(SyntaxKind.SuppressNullableWarningExpression) => Unwrapped(postfix.Operand),
            _ => expression,
        };

    /// <summary>
    /// The symbol a name or a call is bound to: the one the compiler chose, or the one its candidates all
    /// name, as a method whose overloads the compiler could not choose between.
    /// </summary>
    private ISymbol? Bound(SyntaxNode node)
    {
        var info = Model(node).GetSymbolInfo(node);

        if (info.Symbol is { } symbol)
        {
            return symbol;
        }

        return OneByName([.. info.CandidateSymbols.Where(Names.IsSymbol)]);
    }

    /// <summary>
    /// The first of the symbols, when they are all of one full name, as a method's overloads are; nothing otherwise.
    /// </summary>
    private static ISymbol? OneByName(List<ISymbol> symbols) =>
        symbols.Count > 0 && symbols.Select(Names.Full).Distinct(StringComparer.Ordinal).Count() == 1 ? symbols[0] : null;

    /// <summary>A symbol as a use names it: as written, with its full name when it is resolved, else with the namespaces the file brings in.</summary>
    private Target Target(SyntaxNode written, ISymbol? symbol)
    {
        var name = Written(written);
        var arity = Last(written) is GenericNameSyntax generic ? generic.TypeArgumentList.Arguments.Count : 0;

        return symbol is null || symbol is ITypeSymbol { TypeKind: TypeKind.Error }
            ? Protocol.Target.Unresolved(name, namespaces, arity)
            : Protocol.Target.Resolved(name, Names.Full(symbol), arity);
    }

    /// <summary>A name as the code writes it, with the names of types and namespaces the code writes before it, and no type arguments.</summary>
    private string Written(SyntaxNode node) =>
        node switch
        {
            SimpleNameSyntax simple when simple.Parent is MemberAccessExpressionSyntax access && access.Name == simple =>
                TypeLike(access.Expression) is { } before ? $"{before}.{simple.Identifier.ValueText}" : simple.Identifier.ValueText,
            SimpleNameSyntax simple when simple.Parent is QualifiedNameSyntax qualified && qualified.Right == simple =>
                $"{Written(qualified.Left)}.{simple.Identifier.ValueText}",
            SimpleNameSyntax simple => simple.Identifier.ValueText,
            QualifiedNameSyntax qualified => $"{Written(qualified.Left)}.{qualified.Right.Identifier.ValueText}",
            AliasQualifiedNameSyntax alias => alias.Name.Identifier.ValueText,
            PredefinedTypeSyntax predefined => predefined.Keyword.ValueText,
            NullableTypeSyntax nullable => Written(nullable.ElementType),
            _ => node.ToString(),
        };

    /// <summary>
    /// How the code writes an expression that names a type or a namespace, or may, as a name no symbol is
    /// bound to; or nothing when it is a value, as a variable, a member or a call.
    /// </summary>
    private string? TypeLike(ExpressionSyntax expression)
    {
        switch (expression)
        {
            case SimpleNameSyntax name:
                return Bound(name) is null or ITypeSymbol or INamespaceSymbol or IAliasSymbol ? name.Identifier.ValueText : null;
            case MemberAccessExpressionSyntax access:
                var before = TypeLike(access.Expression);

                return before is not null && Bound(access.Name) is null or ITypeSymbol or INamespaceSymbol
                    ? $"{before}.{access.Name.Identifier.ValueText}"
                    : null;
            case QualifiedNameSyntax qualified:
                return Written(qualified);
            case AliasQualifiedNameSyntax alias:
                return alias.Name.Identifier.ValueText;
            case PredefinedTypeSyntax predefined:
                return predefined.Keyword.ValueText;
            default:
                return null;
        }
    }

    /// <summary>The last simple name of a written name.</summary>
    private static SyntaxNode Last(SyntaxNode node) =>
        node switch
        {
            QualifiedNameSyntax qualified => qualified.Right,
            AliasQualifiedNameSyntax alias => alias.Name,
            NullableTypeSyntax nullable => Last(nullable.ElementType),
            _ => node,
        };

    /// <summary>
    /// The full name of the symbol a node is in: the member it is in, or else the type; or nothing outside
    /// every type, as in top-level statements.
    /// </summary>
    private string? Within(SyntaxNode node)
    {
        foreach (var ancestor in node.AncestorsAndSelf())
        {
            var symbol = ancestor switch
            {
                VariableDeclaratorSyntax variable when variable.Parent?.Parent is BaseFieldDeclarationSyntax => model.GetDeclaredSymbol(variable),
                MethodDeclarationSyntax or PropertyDeclarationSyntax or EventDeclarationSyntax or EnumMemberDeclarationSyntax =>
                    model.GetDeclaredSymbol(ancestor),
                BaseTypeDeclarationSyntax or DelegateDeclarationSyntax => model.GetDeclaredSymbol(ancestor),
                _ => null,
            };

            if (symbol is not null)
            {
                return Names.Full(symbol);
            }
        }

        return null;
    }

    /// <summary>
    /// The full names of the symbols a node is in: for a node in a field declaration's attributes, each field
    /// it declares; else the one <see cref="Within" /> names.
    /// </summary>
    private List<string?> Withins(SyntaxNode node) =>
        node.FirstAncestorOrSelf<AttributeListSyntax>()?.Parent is BaseFieldDeclarationSyntax field
            ? [.. field.Declaration.Variables.Select(variable => Within(variable))]
            : [Within(node)];

    /// <summary>
    /// The line of the declaration an attribute is on: its name's, for a method, a constructor, a type, a delegate, a property,
    /// an event with accessors, an enum member, a local function or a parameter; its variables', for a field or a field-like
    /// event; else its first token's (yak-graph spec FACT-11).
    /// </summary>
    private static int? On(AttributeSyntax node) =>
        node.FirstAncestorOrSelf<AttributeListSyntax>()?.Parent switch
        {
            MethodDeclarationSyntax method => Line(method.Identifier),
            ConstructorDeclarationSyntax constructor => Line(constructor.Identifier),
            BaseTypeDeclarationSyntax type => Line(type.Identifier),
            DelegateDeclarationSyntax @delegate => Line(@delegate.Identifier),
            PropertyDeclarationSyntax property => Line(property.Identifier),
            EventDeclarationSyntax @event => Line(@event.Identifier),
            EnumMemberDeclarationSyntax member => Line(member.Identifier),
            LocalFunctionStatementSyntax function => Line(function.Identifier),
            ParameterSyntax parameter => Line(parameter.Identifier),
            BaseFieldDeclarationSyntax field => Line(field.Declaration.Variables[0].Identifier),
            { } declaration => Line(declaration),
            null => null,
        };

    /// <summary>The type a record declares, if the model knows it.</summary>
    private INamedTypeSymbol? Declared(RecordDeclarationSyntax node) => model.GetDeclaredSymbol(node);

    /// <summary>
    /// The semantic model of the tree a node is in: the file's, or another file's of the compilation or of a
    /// project it references, as a property's declaration.
    /// </summary>
    private SemanticModel Model(SyntaxNode node) =>
        node.SyntaxTree == model.SyntaxTree ? model : (Owner(compilation, node.SyntaxTree) ?? compilation).GetSemanticModel(node.SyntaxTree);

    /// <summary>The compilation a tree is in: this one, or one it references as a project, as for a property declared in a referenced project.</summary>
    private static Compilation? Owner(Compilation within, SyntaxTree tree) =>
        within.ContainsSyntaxTree(tree) ? within
            : within.References.OfType<CompilationReference>()
                .Select(reference => Owner(reference.Compilation, tree))
                .FirstOrDefault(owner => owner is not null);

    /// <summary>A node's line, from 1.</summary>
    private static int Line(SyntaxNode node) => node.GetLocation().GetLineSpan().StartLinePosition.Line + 1;

    /// <summary>A token's line, from 1.</summary>
    private static int Line(SyntaxToken token) => token.GetLocation().GetLineSpan().StartLinePosition.Line + 1;

    #endregion
}
