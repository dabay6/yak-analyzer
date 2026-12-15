// One of the facts a reader reports about one project's files, in the shape the reader protocol's schema states
// (yak-graph spec FACT-1 to FACT-6, PROTO-6).

namespace Yak.Readers.Protocol;

/// <summary>A package the project publishes or depends on (yak-graph spec FACT-6).</summary>
/// <param name="Ecosystem">Its ecosystem, <c>nuget</c> or <c>npm</c>.</param>
/// <param name="Name">Its name.</param>
/// <param name="Version">For a package published, the version the source states; for a dependency, the range it asks for.</param>
/// <param name="File">The file that names it, by its path from the root.</param>
/// <param name="Line">The line that names it.</param>
public sealed record Package(string Ecosystem, string Name, string? Version, string File, int Line);
