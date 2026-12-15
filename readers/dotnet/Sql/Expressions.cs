// The names a SQL statement gives its common table expressions, which are no schema objects (yak-graph spec SQL-2).

namespace Yak.Readers.Sql;

#region USINGS

using Microsoft.SqlServer.TransactSql.ScriptDom;
using System;
using System.Collections.Generic;

#endregion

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
