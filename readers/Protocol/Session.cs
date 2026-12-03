// A reader's session with the analyzer: its hello, each read, and the shutdown (yak-graph spec PROTO-1 to
// PROTO-5).

namespace Yak.Readers.Protocol;

#region USINGS

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

#endregion

/// <summary>A reader of one language's files (yak-graph spec READ-1).</summary>
public interface IReader
{
    /// <summary>Its name, as the hand-off file's reader entry gives it.</summary>
    string Name { get; }

    /// <summary>Its version, as the hand-off file's reader entry gives it.</summary>
    string Version { get; }

    /// <summary>The extensions of the files it reads, each with its dot.</summary>
    IReadOnlyList<string> Extensions { get; }

    /// <summary>Reads the files given of the project at the root given, and sends their facts.</summary>
    /// <param name="root">The project's root, an absolute path.</param>
    /// <param name="files">The paths of the files to read, from the root, with <c>/</c> between folders.</param>
    /// <param name="messages">Where the facts go.</param>
    void Read(string root, IReadOnlyList<string> files, Messages messages);
}

/// <summary>Speaks the reader protocol with the analyzer on standard input and output.</summary>
public static class Session
{
    /// <summary>The protocol version this library speaks (yak-graph spec PROTO-3).</summary>
    public const int Protocol = 1;

    /// <summary>The version of the assembly a reader's type is in, as its project file sets it.</summary>
    public static string VersionOf(Type type)
    {
        ArgumentNullException.ThrowIfNull(type);

        return type.Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion ?? "0.0.0";
    }

    /// <summary>Runs a session on the process's standard input and output, and gives its exit code.</summary>
    public static int Run(IReader reader)
    {
        var encoding = new UTF8Encoding(false);
        using var input = new StreamReader(Console.OpenStandardInput(), encoding);
        using var output = new StreamWriter(Console.OpenStandardOutput(), encoding);

        return Run(reader, input, output, Console.Error);
    }

    /// <summary>
    /// Runs a session: answers the analyzer's <c>hello</c>, reads each project a <c>read</c> names, and ends on
    /// <c>shutdown</c> or when the input closes. A line that is not a message the protocol knows ends the
    /// session with a line on standard error and exit code 1.
    /// </summary>
    public static int Run(IReader reader, TextReader input, TextWriter output, TextWriter errors)
    {
        ArgumentNullException.ThrowIfNull(reader);
        ArgumentNullException.ThrowIfNull(input);
        ArgumentNullException.ThrowIfNull(errors);

        var messages = new Messages(output);

        while (input.ReadLine() is { } line)
        {
            if (line.Length == 0)
            {
                continue;
            }

            JsonObject message;

            try
            {
                message = JsonNode.Parse(line) as JsonObject ?? throw new JsonException("it is not an object");
            }
            catch (JsonException error)
            {
                errors.WriteLine($"a line from the analyzer is not a message: {error.Message}");

                return 1;
            }

            switch (Text(message, "type"))
            {
                case "hello":
                    messages.Hello(reader);
                    break;
                case "read":
                    Read(reader, message, messages, errors);
                    break;
                case "shutdown":
                    return 0;
                default:
                    errors.WriteLine($"a line from the analyzer is not a message the protocol knows: {line}");

                    return 1;
            }
        }

        return 0;
    }

    /// <summary>Answers one <c>read</c>: the project's facts and <c>done</c>, or <c>failed</c> with why.</summary>
    private static void Read(IReader reader, JsonObject message, Messages messages, TextWriter errors)
    {
        var root = Text(message, "root");
        var files = (message["files"] as JsonArray)?.Select(file => file?.GetValue<string>()).OfType<string>().ToList();

        if (root is null || files is null)
        {
            messages.Failed("the read request has no root or no files");

            return;
        }

        try
        {
            reader.Read(root, files, messages);
            messages.Done();
        }
#pragma warning disable CA1031 // Any failure to read a project is the project's, said in one line; the session goes on.
        catch (Exception error)
#pragma warning restore CA1031
        {
            errors.WriteLine(error.ToString());
            messages.Failed(FirstLine(error.Message));
        }
    }

    /// <summary>A message's text field, or nothing when it has none.</summary>
    private static string? Text(JsonObject message, string field) =>
        message[field] is JsonValue value && value.TryGetValue(out string? text) ? text : null;

    /// <summary>The first line of a text.</summary>
    private static string FirstLine(string text) => text.Split('\n')[0].TrimEnd('\r');
}
