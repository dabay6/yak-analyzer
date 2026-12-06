// The uses one SQL statement makes: each schema object it names, and each procedure it runs by a name that is not
// constant (yak-graph spec SQL-2, SQL-3).

namespace Yak.Readers.Sql;

#region USINGS

using Microsoft.SqlServer.TransactSql.ScriptDom;
using Protocol;
using System;
using System.Collections.Generic;
using System.Linq;

#endregion

/// <summary>The uses in one statement: each object it names, and each procedure it runs by a name that is not constant.</summary>
/// <param name="within">The full name of the object the statement declares, or <c>null</c>.</param>
/// <param name="declared">Each object the project's scripts declare, by its key, with its full name.</param>
/// <param name="expressions">The names the statement gives its common table expressions, which are no schema objects.</param>
/// <param name="file">The file's facts, which the uses are added to.</param>
internal sealed class Uses(string? within, Dictionary<string, string> declared, HashSet<string> expressions, FileFacts file)
    : TSqlFragmentVisitor
{
    #region Static Fields and Constants

    /// <summary>The tables a trigger's body reads its changed rows from, which are no schema objects.</summary>
    private static readonly HashSet<string> TriggerTables = new(StringComparer.OrdinalIgnoreCase) { "inserted", "deleted" };

    #endregion

    #region Private Fields

    /// <summary>The uses already noted, so a name used twice on one line is one use.</summary>
    private readonly HashSet<(string Name, int Line)> seen = [];

    #endregion

    #region Public Methods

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

    #endregion

    #region Private Methods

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

    #endregion
}
