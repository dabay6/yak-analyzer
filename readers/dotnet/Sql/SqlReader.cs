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
    #region Static Fields and Constants

    /// <summary>The schema SQL Server puts an object in when a script names none.</summary>
    internal const string DefaultSchema = "dbo";

    #endregion

    #region Public Properties

    /// <inheritdoc />
    public string Name => "sql";

    /// <inheritdoc />
    public string Version { get; } = Session.VersionOf(typeof(SqlReader));

    /// <inheritdoc />
    public IReadOnlyList<string> Extensions { get; } = [".sql"];

    #endregion

    #region Public Methods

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

    #endregion

    #region Internal Methods

    /// <summary>
    /// A schema object's name as SQL Server compares it by default: its schema and its name, without
    /// brackets and without regard to letter case.
    /// </summary>
    internal static string Key(string schema, string name) =>
        $"{schema.ToUpperInvariant()}.{name.ToUpperInvariant()}";

    #endregion

    #region Private Methods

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

    #endregion
}
