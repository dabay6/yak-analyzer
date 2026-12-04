// The SQL reader's program: one session with the analyzer on standard input and output.

namespace Yak.Readers.Sql;

#region USINGS

using Protocol;

#endregion

/// <summary>Starts the SQL reader.</summary>
internal static class Program
{
    /// <summary>Runs one session, and exits with its code.</summary>
    private static int Main() => Session.Run(new SqlReader());
}
