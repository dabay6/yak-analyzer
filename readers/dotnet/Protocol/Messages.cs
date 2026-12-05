// The reader's messages, each one JSON object on one line (yak-graph spec PROTO-2 to PROTO-4).

namespace Yak.Readers.Protocol;

#region USINGS

using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;

#endregion

/// <summary>Writes a reader's messages to the analyzer, one JSON object to a line.</summary>
/// <param name="output">Where the lines go: the reader's standard output, or a test's writer.</param>
public sealed class Messages(TextWriter output)
{
    #region Static Fields and Constants

    /// <summary>How text is written: as it is, with only what JSON must escape escaped.</summary>
    private static readonly JsonWriterOptions Options = new() { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping };

    #endregion

    #region Public Methods

    /// <summary>The reader's <c>hello</c>: the protocol versions it speaks, its name and version, and its extensions.</summary>
    /// <param name="reader">The reader.</param>
    public void Hello(IReader reader)
    {
        ArgumentNullException.ThrowIfNull(reader);
        Line(json =>
        {
            json.WriteString("type", "hello");
            json.WriteStartArray("protocols");
            json.WriteNumberValue(Session.Protocol);
            json.WriteEndArray();
            json.WriteString("name", reader.Name);
            json.WriteString("version", reader.Version);
            json.WriteStartArray("extensions");

            foreach (var extension in reader.Extensions)
            {
                json.WriteStringValue(extension);
            }

            json.WriteEndArray();
        });
    }

    /// <summary>The facts of one file read.</summary>
    /// <param name="file">The file's facts.</param>
    public void File(FileFacts file)
    {
        ArgumentNullException.ThrowIfNull(file);
        Line(json =>
        {
            json.WriteString("type", "file");
            json.WriteString("path", file.Path);
            List(json, "declarations", file.Declarations, Declaration);
            List(json, "references", file.References, Reference);
            List(json, "strings", file.Strings, StringUse);
            List(json, "relations", file.Relations, Relation);
        });
    }

    /// <summary>A file given that could not be read, with why (yak-graph spec FACT-5).</summary>
    /// <param name="path">The file's path from the project's root.</param>
    /// <param name="reason">Why it could not be read.</param>
    public void Unparsed(string path, string reason) =>
        Line(json =>
        {
            json.WriteString("type", "unparsed");
            json.WriteString("path", path);
            json.WriteString("reason", reason);
        });

    /// <summary>A package the project publishes.</summary>
    /// <param name="package">The package.</param>
    public void Published(Package package) => PackageLine("published", "version", package);

    /// <summary>A package the project depends on.</summary>
    /// <param name="package">The package.</param>
    public void Dependency(Package package) => PackageLine("dependency", "range", package);

    /// <summary>What the reader did not follow in a file, said once (yak-graph spec CS-2).</summary>
    /// <param name="path">The file's path from the project's root.</param>
    /// <param name="text">What the reader did not follow.</param>
    public void Note(string path, string text) =>
        Line(json =>
        {
            json.WriteString("type", "note");
            json.WriteString("path", path);
            json.WriteString("text", text);
        });

    /// <summary>The end of a <c>read</c>'s facts.</summary>
    public void Done() => Line(json => json.WriteString("type", "done"));

    /// <summary>The reader could not read the project, with one line saying why.</summary>
    /// <param name="reason">Why, on one line.</param>
    public void Failed(string reason) =>
        Line(json =>
        {
            json.WriteString("type", "failed");
            json.WriteString("reason", reason);
        });

    #endregion

    #region Private Methods

    /// <summary>Writes one message, and sends it on.</summary>
    private void Line(Action<Utf8JsonWriter> write)
    {
        using var buffer = new MemoryStream();

        using (var json = new Utf8JsonWriter(buffer, Options))
        {
            json.WriteStartObject();
            write(json);
            json.WriteEndObject();
        }

        output.Write(Encoding.UTF8.GetString(buffer.ToArray()));
        output.Write('\n');
        output.Flush();
    }

    /// <summary>A package fact, with its version or range under the name given.</summary>
    private void PackageLine(string type, string versionField, Package package)
    {
        ArgumentNullException.ThrowIfNull(package);
        Line(json =>
        {
            json.WriteString("type", type);
            json.WriteString("ecosystem", package.Ecosystem);
            json.WriteString("name", package.Name);
            json.WriteString(versionField, package.Version);
            json.WriteString("file", package.File);
            json.WriteNumber("line", package.Line);
        });
    }

    /// <summary>A list under a name, left out when it is empty.</summary>
    private static void List<T>(Utf8JsonWriter json, string name, List<T> items, Action<Utf8JsonWriter, T> write)
    {
        if (items.Count == 0)
        {
            return;
        }

        json.WriteStartArray(name);

        foreach (var item in items)
        {
            write(json, item);
        }

        json.WriteEndArray();
    }

    private static void Declaration(Utf8JsonWriter json, Declaration declaration)
    {
        json.WriteStartObject();
        json.WriteString("kind", declaration.Kind switch
        {
            SymbolKind.Type => "type",
            SymbolKind.Member => "member",
            SymbolKind.Procedure => "procedure",
            _ => "object",
        });
        json.WriteString("name", declaration.Name);
        Optional(json, "namespace", declaration.Namespace);
        Optional(json, "within", declaration.Within);
        Count(json, "arity", declaration.Arity);
        json.WriteNumber("line", declaration.Line);
        json.WriteEndObject();
    }

    private static void Reference(Utf8JsonWriter json, Reference reference)
    {
        json.WriteStartObject();
        Optional(json, "within", reference.Within);
        json.WritePropertyName("to");
        Target(json, reference.To);

        if (reference.Call is not null)
        {
            json.WritePropertyName("call");
            Argument(json, reference.Call);
        }

        json.WriteNumber("line", reference.Line);
        json.WriteEndObject();
    }

    private static void StringUse(Utf8JsonWriter json, StringUse use)
    {
        json.WriteStartObject();
        Optional(json, "within", use.Within);
        json.WritePropertyName("value");
        Value(json, use.Value);
        json.WritePropertyName("site");
        json.WriteStartObject();

        switch (use.Site)
        {
            case ArgumentSite site:
                json.WritePropertyName("argument");
                Argument(json, site.Argument);
                break;
            case AttributeSite site:
                json.WriteStartObject("attribute");
                json.WritePropertyName("name");
                Target(json, site.Name);
                json.WritePropertyName("position");
                Position(json, site.Position);

                if (site.On is { } on)
                {
                    json.WriteNumber("on", on);
                }

                json.WriteEndObject();
                break;
            case AssignedSite site:
                json.WriteString("assigned", site.Member);
                break;
            case DeclaredSite site:
                json.WriteString("declared", site.Symbol);
                break;
            default:
                throw new ArgumentException($"no site of the kind {use.Site.GetType().Name}", nameof(use));
        }

        json.WriteEndObject();
        json.WriteNumber("line", use.Line);
        json.WriteEndObject();
    }

    private static void Relation(Utf8JsonWriter json, Relation relation)
    {
        json.WriteStartObject();
        json.WriteString("from", relation.From);
        json.WritePropertyName("to");
        Target(json, relation.To);

        if (relation.Arguments.Count > 0)
        {
            json.WriteStartArray("arguments");

            foreach (var argument in relation.Arguments)
            {
                Target(json, argument);
            }

            json.WriteEndArray();
        }

        json.WriteEndObject();
    }

    private static void Target(Utf8JsonWriter json, Target target)
    {
        json.WriteStartObject();
        json.WriteString("name", target.Name);
        Optional(json, "full", target.Full);

        if (target.Namespaces.Count > 0)
        {
            json.WriteStartArray("namespaces");

            foreach (var name in target.Namespaces)
            {
                json.WriteStringValue(name);
            }

            json.WriteEndArray();
        }

        Count(json, "arity", target.Arity);
        json.WriteEndObject();
    }

    private static void Argument(Utf8JsonWriter json, Argument argument)
    {
        json.WriteStartObject();
        json.WritePropertyName("call");
        Target(json, argument.Call);
        json.WritePropertyName("position");
        Position(json, argument.Position);

        if (argument.Receiver is not null)
        {
            json.WritePropertyName("receiver");
            Receiver(json, argument.Receiver);
        }

        json.WriteEndObject();
    }

    private static void Receiver(Utf8JsonWriter json, Receiver receiver)
    {
        json.WriteStartObject();
        json.WritePropertyName("call");
        Target(json, receiver.Call);

        if (receiver.Strings.Count > 0)
        {
            json.WriteStartArray("strings");

            foreach (var given in receiver.Strings)
            {
                json.WriteStartObject();
                json.WritePropertyName("position");
                Position(json, given.Position);
                json.WritePropertyName("value");
                Value(json, given.Value);
                json.WriteEndObject();
            }

            json.WriteEndArray();
        }

        if (receiver.Outer is not null)
        {
            json.WritePropertyName("outer");
            Receiver(json, receiver.Outer);
        }

        json.WriteEndObject();
    }

    private static void Position(Utf8JsonWriter json, Position position)
    {
        if (position.Index is int index)
        {
            json.WriteNumberValue(index);
        }
        else
        {
            json.WriteStringValue(position.Name);
        }
    }

    private static void Value(Utf8JsonWriter json, Value value)
    {
        switch (value)
        {
            case Constant constant:
                json.WriteStringValue(constant.Text);
                break;
            case Template template:
                json.WriteStartArray();

                foreach (var piece in template.Pieces)
                {
                    json.WriteStringValue(piece);
                }

                json.WriteEndArray();
                break;
            default:
                json.WriteNullValue();
                break;
        }
    }

    /// <summary>A text field, left out when it has no value.</summary>
    private static void Optional(Utf8JsonWriter json, string name, string? text)
    {
        if (text is not null)
        {
            json.WriteString(name, text);
        }
    }

    /// <summary>A count, left out when it is 0.</summary>
    private static void Count(Utf8JsonWriter json, string name, int count)
    {
        if (count != 0)
        {
            json.WriteNumber(name, count);
        }
    }

    #endregion
}
