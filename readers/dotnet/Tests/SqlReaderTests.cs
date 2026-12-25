// The SQL reader on made-up database projects (yak-graph spec SQL-1 to SQL-3, FACT-5, TEST-6).

// cspell:ignore SELEC SYSNAME

namespace Yak.Readers.Tests;

#region USINGS

using Sql;
using Xunit;

#endregion

/// <summary>What the SQL reader reports of made-up scripts.</summary>
public sealed class SqlReaderTests
{
    /// <summary>Each object a script creates or alters, in <c>dbo</c> when the script names no schema, and each object its body names, by the name it was declared with whatever its brackets and letter case (SQL-2).</summary>
    [Fact]
    public void DeclaresEachObjectAndReferencesWhatItsBodyNamesByTheNameItWasDeclaredWith()
    {
        using var project = new Project(
            ("Tables/Items.sql", "CREATE TABLE [dbo].[Items]\n(\n    Id INT NOT NULL,\n    Name NVARCHAR(50) NOT NULL\n);\n"),
            ("Procedures/GetItem.sql",
                "CREATE PROCEDURE GetItem\n    @id INT\nAS\nBEGIN\n    SELECT Id, Name FROM [DBO].[items] WHERE Id = @id;\n" +
                "    EXEC Audit.WriteEntry @id;\nEND\n"),
            ("Procedures/WriteEntry.sql",
                "CREATE OR ALTER PROCEDURE [Audit].[WriteEntry]\n    @id INT\nAS\n    INSERT INTO Audit.Entries (ItemId) VALUES (@id);\n"),
            ("Views/Report.sql",
                "CREATE VIEW dbo.Report\nAS\nWITH Recent AS (SELECT Id FROM dbo.Items)\n" +
                "SELECT r.Id, dbo.Label(r.Id) AS Label FROM Recent r JOIN Archive.dbo.Items a ON a.Id = r.Id;\n"));

        Project.Expect(
            project.Read(new SqlReader()),
            """{"type":"file","path":"Procedures/GetItem.sql","declarations":[{"kind":"procedure","name":"GetItem","namespace":"dbo","line":1}],"references":[{"within":"dbo.GetItem","to":{"name":"DBO.items","full":"dbo.Items"},"line":5},{"within":"dbo.GetItem","to":{"name":"Audit.WriteEntry","full":"Audit.WriteEntry"},"line":6}]}""",
            """{"type":"file","path":"Procedures/WriteEntry.sql","declarations":[{"kind":"procedure","name":"WriteEntry","namespace":"Audit","line":1}],"references":[{"within":"Audit.WriteEntry","to":{"name":"Audit.Entries"},"line":4}]}""",
            """{"type":"file","path":"Tables/Items.sql","declarations":[{"kind":"object","name":"Items","namespace":"dbo","line":1}]}""",
            """{"type":"file","path":"Views/Report.sql","declarations":[{"kind":"object","name":"Report","namespace":"dbo","line":1}],"references":[{"within":"dbo.Report","to":{"name":"dbo.Items","full":"dbo.Items"},"line":3},{"within":"dbo.Report","to":{"name":"Archive.dbo.Items","full":"dbo.Items"},"line":4},{"within":"dbo.Report","to":{"name":"dbo.Label"},"line":4}]}""");
    }

    /// <summary>A statement run by a name that is not constant as a string with no value, and one run from a constant with its value (SQL-3).</summary>
    [Fact]
    public void ReportsAStatementRunByANameThatIsNotConstantAsAStringWithNoValue()
    {
        using var project = new Project(
            ("Run.sql",
                "CREATE PROCEDURE dbo.Run @sql NVARCHAR(MAX), @name SYSNAME\nAS\nBEGIN\n    EXEC (@sql);\n" +
                "    EXEC sp_executesql @sql;\n    EXEC @name;\n    EXEC ('SELECT 1');\nEND\n"));

        Project.Expect(
            project.Read(new SqlReader()),
            """{"type":"file","path":"Run.sql","declarations":[{"kind":"procedure","name":"Run","namespace":"dbo","line":1}],"strings":[{"within":"dbo.Run","value":null,"site":{"argument":{"call":{"name":"EXEC"},"position":0}},"line":4},{"within":"dbo.Run","value":null,"site":{"argument":{"call":{"name":"sp_executesql"},"position":0}},"line":5},{"within":"dbo.Run","value":null,"site":{"argument":{"call":{"name":"EXEC"},"position":0}},"line":6},{"within":"dbo.Run","value":"SELECT 1","site":{"argument":{"call":{"name":"EXEC"},"position":0}},"line":7}]}""");
    }

    /// <summary>A script that does not parse, named with the reason, and the rest read (FACT-5).</summary>
    [Fact]
    public void NamesAScriptThatDoesNotParseAndReadsTheRest()
    {
        using var project = new Project(
            ("Broken.sql", "CREATE PROCEDURE dbo.Broken\nAS\n    SELEC Id FROM dbo.Items;\n"),
            ("Items.sql", "CREATE TABLE dbo.Items (Id INT);\n"));

        Project.Expect(
            project.Read(new SqlReader()),
            """{"type":"unparsed","path":"Broken.sql","reason":"line 3: Incorrect syntax near 'SELEC'."}""",
            """{"type":"file","path":"Items.sql","declarations":[{"kind":"object","name":"Items","namespace":"dbo","line":1}]}""");
    }

    /// <summary>The reader changes no file of the project it reads (READ-5).</summary>
    [Fact]
    public void ChangesNoFileOfTheProjectItReads()
    {
        using var project = new Project(
            ("Items.sql", "CREATE TABLE dbo.Items (Id INT);\n"),
            ("GetItems.sql", "CREATE PROCEDURE dbo.GetItems AS SELECT Id FROM dbo.Items;\n"));
        var before = project.Snapshot();

        project.Read(new SqlReader());

        Assert.Equal(before, project.Snapshot());
    }
}
