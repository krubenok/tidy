using System.Buffers;
using System.Buffers.Binary;
using System.Collections.Concurrent;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;
using Microsoft.CodeAnalysis.Text;

namespace CSharpier.Cli;

// This host owns configuration, decoding, file selection and writes. Workers only see text.
internal static class TidyFormatter
{
    private static readonly SemaphoreSlim Slots = new(Environment.ProcessorCount);
    private static readonly ConcurrentQueue<Process> Idle = new();
    private static readonly UTF8Encoding Utf8 = new(false, true);

    private static readonly CSharpParseOptions Regular = new(LanguageVersion.Preview);
    private static readonly CSharpParseOptions Script = Regular.WithKind(SourceCodeKind.Script);

    private static readonly string Worker = Path.Combine(
        AppContext.BaseDirectory,
        "workers",
        RuntimeInformation.RuntimeIdentifier,
        OperatingSystem.IsWindows() ? "tidy-csharp-worker.exe" : "tidy-csharp-worker"
    );
    private static readonly bool HasWorker = File.Exists(Worker);

    internal static void Shutdown()
    {
        while (Idle.TryDequeue(out var worker))
        {
            using (worker)
            {
                worker.StandardInput.Close();
                worker.WaitForExit();
            }
        }
    }

    private static bool IsError(Diagnostic diagnostic) =>
        diagnostic.Severity == DiagnosticSeverity.Error && diagnostic.Id != "CS1029";

    internal static async Task<CodeFormatterResult> FormatAsync(
        string text,
        PrinterOptions options,
        CancellationToken token,
        bool validate = true
    )
    {
        if (options.Width <= 0 || options.IndentSize <= 0)
            throw new ArgumentException("Invalid formatting dimensions");
        if (options.Formatter == Formatter.XML)
            return XmlPrinter.Format(text, options);
        if (!HasWorker)
            throw new PlatformNotSupportedException(
                $"Missing tidy worker for {RuntimeInformation.RuntimeIdentifier}"
            );
        var script = options.Formatter == Formatter.CSharpScript;
        var parseOptions = script ? Script : Regular;
        CompilationUnitSyntax Parse(string source) =>
            CSharpSyntaxTree
                .ParseText(source, parseOptions, cancellationToken: token)
                .GetCompilationUnitRoot(token);
        var root = script ? Parse(text) : null;
        var source = text;
        var marker = "//tidy-script:";
        var value = false;
        if (root != null)
        {
            while (text.Contains(marker, StringComparison.Ordinal))
                marker += "_";
            var edits = new List<TextChange>();
            foreach (var trivia in root.DescendantTrivia())
            {
                if (
                    trivia.Kind()
                    is SyntaxKind.ReferenceDirectiveTrivia
                        or SyntaxKind.LoadDirectiveTrivia
                )
                    edits.Add(new(new(trivia.SpanStart, 0), marker));
            }
            // A script can return its final expression. Give the regular parser a terminator
            // only for transport and remove that precise token before checking the result.
            if (
                root.Members.LastOrDefault() is GlobalStatementSyntax
                {
                    Statement: ExpressionStatementSyntax
                    {
                        SemicolonToken.IsMissing: true
                    } statement
                }
            )
            {
                value = true;
                edits.Add(new(new(statement.Expression.Span.End, 0), ";"));
            }
            source = root.SyntaxTree.GetText(token).WithChanges(edits).ToString();
        }
        var formatted = await RunAsync(source, options, token);
        if (!script && formatted == text)
            return new() { Code = text };
        if (script || formatted == null || validate)
        {
            root ??= Parse(text);
            var errors = root.GetDiagnostics().Where(IsError).ToArray();
            if (errors.Length != 0)
                return new() { Code = text, ErrorDiagnostics = errors };
        }
        if (formatted == null)
            throw new InvalidDataException("Tidy could not safely format this file.");
        // The worker checks tree equivalence in every preprocessor branch. Also reject
        // output that Roslyn diagnoses, even if tidy accepted the original syntax.
        if (!script && validate && Parse(formatted).GetDiagnostics().Any(IsError))
            throw new InvalidDataException("Formatted C# failed Roslyn validation.");
        if (script)
        {
            formatted = formatted.Replace(marker, "", StringComparison.Ordinal);
            if (
                value
                && Parse(formatted).Members.LastOrDefault()
                    is GlobalStatementSyntax { Statement: ExpressionStatementSyntax last }
            )
                formatted = formatted.Remove(
                    last.SemicolonToken.SpanStart,
                    last.SemicolonToken.Span.Length
                );
            var result = Parse(formatted);
            if (
                result.GetDiagnostics().Any(IsError)
                || !SyntaxFactory.AreEquivalent(root, result)
                || !ScriptDirectives(root!).SequenceEqual(ScriptDirectives(result))
            )
                throw new InvalidDataException("Formatting changed script syntax.");
        }
        return new() { Code = formatted };
    }

    private static IEnumerable<string> ScriptDirectives(CompilationUnitSyntax root) =>
        root.DescendantTrivia().Where(t => t.IsDirective).Select(t => t.ToString().Trim());

    private static async Task<string?> RunAsync(
        string text,
        PrinterOptions options,
        CancellationToken token
    )
    {
        string? formatted;
        await Slots.WaitAsync(token);
        Process? worker = null;
        try
        {
            if (!Idle.TryDequeue(out worker))
            {
                worker = Process.Start(
                    new ProcessStartInfo(Worker)
                    {
                        UseShellExecute = false,
                        RedirectStandardInput = true,
                        RedirectStandardOutput = true,
                    }
                ) ?? throw new IOException("Could not start the tidy worker");
            }

            formatted = await ExchangeAsync(worker, text, options, token);
            Idle.Enqueue(worker);
            worker = null;
        }
        finally
        {
            Slots.Release();
            // A cancelled or incomplete exchange must never leak a frame into the next request.
            if (worker != null)
            {
                using (worker)
                {
                    if (!worker.HasExited)
                    {
                        worker.Kill();
                        worker.WaitForExit();
                    }
                }
            }
        }

        return formatted;
    }

    private static async Task<string?> ExchangeAsync(
        Process worker,
        string text,
        PrinterOptions options,
        CancellationToken token
    )
    {
        var size = Utf8.GetByteCount(text);
        var buffer = ArrayPool<byte>.Shared.Rent(checked(size + 16));
        try
        {
            int flags =
                (options.UseTabs ? 1 : 0)
                | (options.IncludeGenerated ? 2 : 0)
                | (
                    options.EndOfLine switch
                    {
                        EndOfLine.LF => 4,
                        EndOfLine.CRLF => 8,
                        _ => 0,
                    }
                );
            BinaryPrimitives.WriteInt32LittleEndian(buffer, size);
            BinaryPrimitives.WriteInt32LittleEndian(buffer.AsSpan(4), options.Width);
            BinaryPrimitives.WriteInt32LittleEndian(buffer.AsSpan(8), options.IndentSize);
            BinaryPrimitives.WriteInt32LittleEndian(buffer.AsSpan(12), flags);
            Utf8.GetBytes(text, buffer.AsSpan(16));
            await worker.StandardInput.BaseStream.WriteAsync(buffer.AsMemory(0, size + 16), token);

            var output = worker.StandardOutput.BaseStream;
            await output.ReadExactlyAsync(buffer.AsMemory(0, 4), token);
            var length = BinaryPrimitives.ReadInt32LittleEndian(buffer);
            switch (length)
            {
                case -1:
                    return text;
                case -2:
                    return null; // Let Roslyn produce diagnostics.
                case -3:
                    throw new InvalidDataException("C# nesting or directive search limit exceeded");
                case < 0:
                    throw new InvalidDataException("Invalid tidy response");
            }
            if (length > buffer.Length)
            {
                var larger = ArrayPool<byte>.Shared.Rent(length);
                ArrayPool<byte>.Shared.Return(buffer);
                buffer = larger;
            }
            await output.ReadExactlyAsync(buffer.AsMemory(0, length), token);
            return Utf8.GetString(buffer, 0, length);
        }
        finally
        {
            ArrayPool<byte>.Shared.Return(buffer);
        }
    }
}
