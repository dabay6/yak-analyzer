// The C# reader's program: one session with the analyzer on standard input and output.

namespace Yak.Readers.CSharp;

#region USINGS

using Protocol;

#endregion

/// <summary>Starts the C# reader.</summary>
internal static class Program
{
    /// <summary>Runs one session, and exits with its code.</summary>
    private static int Main() => Session.Run(new CSharpReader());
}
