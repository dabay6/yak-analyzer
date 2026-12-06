// A reader of one language's files, which a session with the analyzer runs (yak-graph spec READ-1).

namespace Yak.Readers.Protocol;

#region USINGS

using System.Collections.Generic;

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
