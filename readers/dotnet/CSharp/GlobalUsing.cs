// A global using a C# project's files or its SDK add (yak-graph spec CS-2, CS-3).

namespace Yak.Readers.CSharp;

/// <summary>A global using a project's files or its SDK add.</summary>
/// <param name="Name">The namespace or type it brings in.</param>
/// <param name="Alias">The alias it gives it, if any.</param>
/// <param name="Static">Whether it brings in a type's static members.</param>
internal sealed record GlobalUsing(string Name, string? Alias, bool Static)
{
    /// <summary>It as a line of C#.</summary>
    public string Code =>
        Alias is not null ? $"global using {Alias} = global::{Name};"
        : Static ? $"global using static global::{Name};"
        : $"global using global::{Name};";
}
