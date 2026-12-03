// The SQL reader: each schema object a script creates or alters, and what each object's body names
// (yak-graph spec SQL-1 to SQL-3).

namespace Yak.Readers.Sql;

#region USINGS

using Microsoft.SqlServer.TransactSql.ScriptDom;
using Protocol;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

#endregion

/// <summary>Reads T-SQL scripts with Microsoft's parser (yak-graph spec SQL-1).</summary>
internal sealed class SqlReader : IReader
{
    /// <summary>The schema SQL Server puts an object in when a script names none.</summary>
    internal const string DefaultSchema = "dbo";

    /// <inheritdoc />
    public string Name => "sql";

    /// <inheritdoc />
    public string Version { get; } = Session.VersionOf(typeof(SqlReader));

    /// <inheritdoc />
    public IReadOnlyList<string> Extensions { get; } = [".sql"];

    /// <inheritdoc />
    public void Read(string root, IReadOnlyList<string> files, Messages messages)
    {
        ArgumentNullException.ThrowIfNull(files);
        ArgumentNullException.ThrowIfNull(messages);

        var parsed = new List<(string Path, TSqlScript Script)>();

        foreach (var path in files)
        {
            if (Parse(root, path, messages) is { } script)
            {
                parsed.Add((path, script));
            }
        }

        // The objects every script declares, so that a use in one script resolves to an object another
        // declares, by the name it was declared with.
        var declared = new Dictionary<string, string>(StringComparer.Ordinal);
        var facts = parsed.Select(file => (file.Script, Facts: new FileFacts(file.Path))).ToList();

        foreach (var (script, file) in facts)
        {
            foreach (var statement in Statements(script))
            {
                if (Declared(statement) is { } declaration)
                {
                    file.Declarations.Add(declaration);
                    // Declared always gives a schema object's declaration its schema, dbo when the script names none.
                    declared.TryAdd(Key(declaration.Namespace!, declaration.Name), FullName(declaration));
                }
            }
        }

        foreach (var (script, file) in facts)
        {
            foreach (var statement in Statements(script))
            {
                var within = Declared(statement) is { } declaration ? FullName(declaration) : null;

                var expressions = new Expressions();

                statement.Accept(expressions);
                statement.Accept(new Uses(within, declared, expressions.Names, file));
            }

            // In the order of the script's lines, whatever order the parser's tree holds them in.
            file.References.Sort((one, other) => one.Line.CompareTo(other.Line));
            file.Strings.Sort((one, other) => one.Line.CompareTo(other.Line));

            messages.File(file);
        }
    }

    /// <summary>A script's statements, batch by batch.</summary>
    private static IEnumerable<TSqlStatement> Statements(TSqlScript script) =>
        script.Batches.SelectMany(batch => batch.Statements);

    /// <summary>Parses one script, or says why it could not (yak-graph spec FACT-5).</summary>
    private static TSqlScript? Parse(string root, string path, Messages messages)
    {
        string text;

        try
        {
            text = File.ReadAllText(Path.Combine(root, path));
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException)
        {
            messages.Unparsed(path, error.Message);

            return null;
        }

        var parser = new TSql170Parser(initialQuotedIdentifiers: true);

        using var reader = new StringReader(text);

        var fragment = parser.Parse(reader, out var errors);

        if (errors.Count > 0)
        {
            var first = errors[0];

            messages.Unparsed(path, $"line {first.Line}: {first.Message}");

            return null;
        }

        return fragment as TSqlScript;
    }

    /// <summary>The schema object a statement creates or alters, if it creates or alters one (yak-graph spec SQL-2).</summary>
    private static Declaration? Declared(TSqlStatement statement) =>
        statement switch
        {
            ProcedureStatementBody procedure => Declaration(SymbolKind.Procedure, procedure.ProcedureReference?.Name),
            FunctionStatementBody function => Declaration(SymbolKind.Object, function.Name),
            ViewStatementBody view => Declaration(SymbolKind.Object, view.SchemaObjectName),
            CreateTableStatement table => Declaration(SymbolKind.Object, table.SchemaObjectName),
            AlterTableStatement table => Declaration(SymbolKind.Object, table.SchemaObjectName),
            CreateTypeStatement type => Declaration(SymbolKind.Object, type.Name),
            CreateSynonymStatement synonym => Declaration(SymbolKind.Object, synonym.Name),
            _ => null,
        };

    /// <summary>A schema object's declaration, in <c>dbo</c> when the script names no schema.</summary>
    private static Declaration? Declaration(SymbolKind kind, SchemaObjectName? name) =>
        name?.BaseIdentifier is { } simple
            ? new Declaration(kind, simple.Value, name.SchemaIdentifier?.Value ?? DefaultSchema, null, 0, simple.StartLine)
            : null;

    /// <summary>A schema object's full name: its schema, then its name.</summary>
    private static string FullName(Declaration declaration) => $"{declaration.Namespace}.{declaration.Name}";

    /// <summary>
    /// A schema object's name as SQL Server compares it by default: its schema and its name, without
    /// brackets and without regard to letter case.
    /// </summary>
    internal static string Key(string schema, string name) =>
        $"{schema.ToUpperInvariant()}.{name.ToUpperInvariant()}";
}

/// <summary>The uses in one statement: each object it names, and each procedure it runs by a name that is not constant.</summary>
/// <param name="within">The full name of the object the statement declares, or <c>null</c>.</param>
/// <param name="declared">Each object the project's scripts declare, by its key, with its full name.</param>
/// <param name="expressions">The names the statement gives its common table expressions, which are no schema objects.</param>
/// <param name="file">The file's facts, which the uses are added to.</param>
internal sealed class Uses(string? within, Dictionary<string, string> declared, HashSet<string> expressions, FileFacts file)
    : TSqlFragmentVisitor
{
    /// <summary>The tables a trigger's body reads its changed rows from, which are no schema objects.</summary>
    private static readonly HashSet<string> TriggerTables = new(StringComparer.OrdinalIgnoreCase) { "inserted", "deleted" };

    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string Name, int Line)> seen = [];

    /// <inheritdoc />
    public override void Visit(NamedTableReference node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var name = node.SchemaObject;
        var simple = name.BaseIdentifier.Value;
        var single = name.SchemaIdentifier is null && name.DatabaseIdentifier is null;

        if (simple.StartsWith('#') || (single && (expressions.Contains(simple) || TriggerTables.Contains(simple))))
        {
            return;
        }

        Use(name, node.StartLine);
    }

    /// <inheritdoc />
    public override void Visit(SchemaObjectFunctionTableReference node)
    {
        ArgumentNullException.ThrowIfNull(node);
        Use(node.SchemaObject, node.StartLine);
    }

    /// <inheritdoc />
    public override void Visit(FunctionCall node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // A function a script declares is always called with its schema; one called without is built in.
        if (node.CallTarget is MultiPartIdentifierCallTarget target)
        {
            var parts = target.MultiPartIdentifier.Identifiers.Select(identifier => identifier.Value).ToList();

            parts.Add(node.FunctionName.Value);
            Use(parts, node.StartLine);
        }
    }

    /// <inheritdoc />
    public override void Visit(ExecutableProcedureReference node)
    {
        ArgumentNullException.ThrowIfNull(node);

        var called = node.ProcedureReference;

        if (called?.ProcedureReference?.Name is not { } name)
        {
            // A procedure run by a name held in a variable (yak-graph spec SQL-3).
            Run("EXEC", Value.Unknown, node.StartLine);

            return;
        }

        if (string.Equals(name.BaseIdentifier.Value, "sp_executesql", StringComparison.OrdinalIgnoreCase))
        {
            var statement = node.Parameters.FirstOrDefault()?.ParameterValue;

            Run("sp_executesql", statement is StringLiteral literal ? new Constant(literal.Value) : Value.Unknown, node.StartLine);

            return;
        }

        Use(name, node.StartLine);
    }

    /// <inheritdoc />
    public override void Visit(ExecutableStringList node)
    {
        ArgumentNullException.ThrowIfNull(node);

        // `EXEC (...)`: a constant only when every part is written as text (yak-graph spec SQL-3).
        var value = node.Strings.All(part => part is StringLiteral)
            ? new Constant(string.Concat(node.Strings.Cast<StringLiteral>().Select(literal => literal.Value)))
            : Value.Unknown;

        Run("EXEC", value, node.StartLine);
    }

    /// <summary>A use of a schema object by its name.</summary>
    private void Use(SchemaObjectName name, int line) =>
        Use(name.Identifiers.Select(identifier => identifier.Value).ToList(), line);

    /// <summary>
    /// A use of a schema object by its parts as written, the last its name and the one before it its schema;
    /// a database or server before them is kept in the name, and the object matches by schema and name.
    /// </summary>
    private void Use(List<string> parts, int line)
    {
        var written = string.Join('.', parts);

        if (!seen.Add((written, line)))
        {
            return;
        }

        var schema = parts.Count > 1 ? parts[^2] : SqlReader.DefaultSchema;
        var full = declared.GetValueOrDefault(SqlReader.Key(schema, parts[^1]));

        file.References.Add(new Reference(within, new Target(written, full, [], 0), null, line));
    }

    /// <summary>A statement run as text: its value, as the argument of what runs it.</summary>
    private void Run(string runner, Value value, int line) =>
        file.Strings.Add(new StringUse(
            within,
            value,
            new ArgumentSite(new Argument(Target.Unresolved(runner, []), Position.At(0), null)),
            line));
}

/// <summary>The names a statement gives its common table expressions.</summary>
internal sealed class Expressions : TSqlFragmentVisitor
{
    /// <summary>The names, without regard to letter case.</summary>
    public HashSet<string> Names { get; } = new(StringComparer.OrdinalIgnoreCase);

    /// <inheritdoc />
    public override void Visit(CommonTableExpression node)
    {
        ArgumentNullException.ThrowIfNull(node);
        Names.Add(node.ExpressionName.Value);
    }
}
