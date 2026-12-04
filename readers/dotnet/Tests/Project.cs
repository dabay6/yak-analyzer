// Made-up projects written for a test, read by a reader, and what it printed, each line checked against the
// protocol's schema (yak-graph spec TEST-6, PROTO-6).

namespace Yak.Readers.Tests;

#region USINGS

using Json.Schema;
using Protocol;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using Xunit;

#endregion

/// <summary>A made-up project in a folder of its own, removed when the test ends.</summary>
internal sealed class Project : IDisposable
{
    #region Static Fields and Constants

    /// <summary>The protocol's schema, from the repository's <c>tests/reader/</c>.</summary>
    private static readonly Lazy<JsonSchema> Schema = new(() => JsonSchema.FromText(File.ReadAllText(SchemaPath())));

    #endregion

    #region Public Constructors

    /// <summary>A project of the files given, each path from the root with its text.</summary>
    /// <param name="files">Each file: its path from the root, and its text.</param>
    public Project(params (string Path, string Text)[] files)
    {
        ArgumentNullException.ThrowIfNull(files);
        Root = Path.Combine(Path.GetTempPath(), "yak-readers-" + Guid.NewGuid().ToString("N"));

        foreach (var (path, text) in files)
        {
            var full = Path.Combine(Root, path);

            // The path is under the root, so it has a folder and GetDirectoryName is not null.
            Directory.CreateDirectory(Path.GetDirectoryName(full)!);
            File.WriteAllText(full, text);
        }

        Files = [.. files.Select(file => file.Path).Order(StringComparer.Ordinal)];
    }

    #endregion

    #region Public Properties

    /// <summary>The project's root.</summary>
    public string Root { get; }

    /// <summary>The paths of its files, from the root, sorted.</summary>
    public IReadOnlyList<string> Files { get; }

    #endregion

    #region Public Methods

    /// <summary>What the reader prints for a <c>read</c> of every file of the project, one message to a line, each checked against the schema.</summary>
    /// <param name="reader">The reader.</param>
    /// <returns>The messages printed.</returns>
    public IReadOnlyList<JsonNode> Read(IReader reader) => Read(reader, Files);

    /// <summary>What the reader prints for a <c>read</c> of the files given, one message to a line, each checked against the schema.</summary>
    /// <param name="reader">The reader.</param>
    /// <param name="files">The paths of the files to read, from the root.</param>
    /// <returns>The messages printed.</returns>
    public IReadOnlyList<JsonNode> Read(IReader reader, IReadOnlyList<string> files)
    {
        ArgumentNullException.ThrowIfNull(reader);

        using var output = new StringWriter();

        reader.Read(Root, files, new Messages(output));

        return Lines(output.ToString());
    }

    /// <summary>Each file under the root, with its bytes and when it was last written.</summary>
    /// <returns>Each file's path, its bytes in base 64, and when it was last written.</returns>
    public IReadOnlyList<(string Path, string Bytes, DateTime Written)> Snapshot() =>
        [.. Directory.EnumerateFiles(Root, "*", SearchOption.AllDirectories)
            .Order(StringComparer.Ordinal)
            .Select(path => (path, Convert.ToBase64String(File.ReadAllBytes(path)), File.GetLastWriteTimeUtc(path)))];

    /// <inheritdoc />
    public void Dispose() => Directory.Delete(Root, recursive: true);

    /// <summary>Each line printed, read as JSON and checked against the protocol's schema.</summary>
    /// <param name="printed">What the reader printed.</param>
    /// <returns>The messages, one to a line.</returns>
    public static IReadOnlyList<JsonNode> Lines(string printed)
    {
        ArgumentNullException.ThrowIfNull(printed);
        Assert.EndsWith("\n", printed, StringComparison.Ordinal);

        var lines = printed[..^1].Split('\n');
        var messages = new List<JsonNode>();

        foreach (var line in lines)
        {
            using var document = JsonDocument.Parse(line);
            var result = Schema.Value.Evaluate(document.RootElement);

            Assert.True(result.IsValid, $"the line does not follow the protocol's schema: {line}");
            // The schema holds every message to be an object, so the line is not JSON's null and Parse is not null.
            messages.Add(JsonNode.Parse(line)!);
        }

        return messages;
    }

    /// <summary>Asserts that the messages are those expected, each written as JSON.</summary>
    /// <param name="messages">The messages printed.</param>
    /// <param name="expected">Each message expected, written as JSON.</param>
    public static void Expect(IReadOnlyList<JsonNode> messages, params string[] expected)
    {
        ArgumentNullException.ThrowIfNull(messages);
        ArgumentNullException.ThrowIfNull(expected);
        // Each line expected is a message, a JSON object, so Parse is not null.
        Assert.Equal(
            expected.Select(line => JsonNode.Parse(line)!.ToJsonString()),
            messages.Select(message => message.ToJsonString()));
    }

    #endregion

    #region Private Methods

    /// <summary>The schema's path: the repository's <c>tests/reader/protocol.schema.json</c>, found above the tests' folder.</summary>
    private static string SchemaPath()
    {
        for (var folder = new DirectoryInfo(AppContext.BaseDirectory); folder is not null; folder = folder.Parent)
        {
            var path = Path.Combine(folder.FullName, "tests", "reader", "protocol.schema.json");

            if (File.Exists(path))
            {
                return path;
            }
        }

        throw new FileNotFoundException("the protocol's schema is not in tests/reader/ above the tests' folder");
    }

    #endregion
}
