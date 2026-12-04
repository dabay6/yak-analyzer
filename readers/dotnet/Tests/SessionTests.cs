// A reader's session with the analyzer, on the SQL reader (yak-graph spec PROTO-1 to PROTO-5).

namespace Yak.Readers.Tests;

#region USINGS

using Protocol;
using Sql;
using System.IO;
using System.Text.Json;
using Xunit;

#endregion

/// <summary>How a reader speaks the protocol.</summary>
public sealed class SessionTests
{
    /// <summary>The reader's <c>hello</c>, each project a <c>read</c> names read, a <c>read</c> with no files failed, and nothing after <c>shutdown</c>.</summary>
    [Fact]
    public void AnswersTheHelloReadsEachProjectAndEndsOnShutdown()
    {
        using var project = new Project(("Items.sql", "CREATE TABLE dbo.Items (Id INT);\n"));
        using var output = new StringWriter();
        var input = new StringReader(
            "{\"type\":\"hello\",\"protocol\":1}\n" +
            $"{{\"type\":\"read\",\"root\":{JsonSerializer.Serialize(project.Root)},\"files\":[\"Items.sql\"]}}\n" +
            "{\"type\":\"read\",\"root\":\"/work\"}\n" +
            "{\"type\":\"shutdown\"}\n" +
            "{\"type\":\"read\",\"root\":\"/work\",\"files\":[]}\n");

        Assert.Equal(0, Session.Run(new SqlReader(), input, output, TextWriter.Null));
        Project.Expect(
            Project.Lines(output.ToString()),
            """{"type":"hello","protocols":[1],"name":"sql","version":"0.1.0","extensions":[".sql"]}""",
            """{"type":"file","path":"Items.sql","declarations":[{"kind":"object","name":"Items","namespace":"dbo","line":1}]}""",
            """{"type":"done"}""",
            """{"type":"failed","reason":"the read request has no root or no files"}""");
    }

    /// <summary>A line that is not a message ends the session with exit code 1, a line on standard error and nothing on standard output.</summary>
    [Fact]
    public void EndsOnALineThatIsNotAMessageWithALineOnStandardError()
    {
        using var output = new StringWriter();
        using var errors = new StringWriter();

        Assert.Equal(1, Session.Run(new SqlReader(), new StringReader("{\"type\":\"read\"\n"), output, errors));
        Assert.Equal(string.Empty, output.ToString());
        Assert.StartsWith("a line from the analyzer is not a message: ", errors.ToString(), System.StringComparison.Ordinal);
    }
}
