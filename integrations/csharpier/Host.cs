using System.Collections.Concurrent;
using Microsoft.CodeAnalysis;

namespace CSharpier.Cli;

internal enum Formatter
{
    Unknown,
    CSharp,
    CSharpScript,
    XML,
}

internal enum EndOfLine
{
    Auto,
    CRLF,
    LF,
}

internal enum XmlWhitespaceSensitivity
{
    Strict,
    Ignore,
}

internal sealed class PrinterOptions(
    Formatter formatter,
    XmlWhitespaceSensitivity xmlWhitespaceSensitivity
)
{
    public Formatter Formatter { get; init; } = formatter;
    public XmlWhitespaceSensitivity XmlWhitespaceSensitivity { get; set; } =
        xmlWhitespaceSensitivity;
    public bool IncludeGenerated { get; set; }
    public bool UseTabs { get; set; }
    public int IndentSize { get; set; } = formatter == Formatter.XML ? 2 : 4;
    public int Width { get; set; } = 100;
    public EndOfLine EndOfLine { get; set; }

    public static Formatter GetFormatter(string path) =>
        Path.GetExtension(path).ToLowerInvariant() switch
        {
            ".cs" => Formatter.CSharp,
            ".csx" => Formatter.CSharpScript,
            ".config"
            or ".csproj"
            or ".props"
            or ".slnx"
            or ".targets"
            or ".axaml"
            or ".xaml"
            or ".xml" => Formatter.XML,
            _ => Formatter.Unknown,
        };

    public static XmlWhitespaceSensitivity GetXmlWhitespaceSensitivity(string path) =>
        Path.GetExtension(path).ToLowerInvariant() is ".xaml" or ".axaml"
            ? XmlWhitespaceSensitivity.Ignore
            : XmlWhitespaceSensitivity.Strict;
}

internal sealed class CodeFormatterResult
{
    public required string Code { get; init; }
    public IEnumerable<Diagnostic> ErrorDiagnostics { get; init; } = [];
}

internal static class GeneratedCodeUtilities
{
    public static bool IsGeneratedCodeFile(string path)
    {
        var name = Path.GetFileNameWithoutExtension(path);
        return name.StartsWith("TemporaryGeneratedFile_", StringComparison.OrdinalIgnoreCase)
            || Path.GetExtension(name).ToLowerInvariant() is ".g" or ".generated" or ".designer"
            || name.EndsWith(".g.i", StringComparison.OrdinalIgnoreCase);
    }
}

internal static class SharedFunc<T>
{
    private static readonly ConcurrentDictionary<string, Lazy<Task<T>>> Pending = new();

    public static async Task<T> GetOrAddAsync(
        string key,
        Func<Task<T>> factory,
        CancellationToken token
    )
    {
        var entry = Pending.GetOrAdd(key, static (_, create) => new Lazy<Task<T>>(create), factory);
        try
        {
            return await entry.Value.WaitAsync(token);
        }
        finally
        {
            Pending.TryRemove(new(key, entry));
        }
    }
}

internal static class StringDiffer
{
    public static string PrintFirstDifference(string expected, string actual)
    {
        using var left = new StringReader(expected);
        using var right = new StringReader(actual);
        for (int line = 1; ; line++)
        {
            var a = left.ReadLine();
            var b = right.ReadLine();
            if (a != b)
                return $"Line {line}:\nExpected: {a}\nActual:   {b}";
            if (a == null)
                return "Line endings differ.";
        }
    }
}
