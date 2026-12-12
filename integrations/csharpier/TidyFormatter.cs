using System.Buffers;
using System.Buffers.Binary;
using System.Collections.Concurrent;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using CSharpier.Core;
using CSharpier.Core.CSharp;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace CSharpier.Cli;

// This host owns configuration, decoding, file selection and writes. Workers only see text.
internal static class TidyFormatter
{
    private static readonly SemaphoreSlim Slots = new(Environment.ProcessorCount);
    private static readonly ConcurrentQueue<Process> Idle = new();
    private static readonly UTF8Encoding Utf8 = new(false, true);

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

    // In script mode a missing final semicolon returns the value of the expression.
    // CSharpier 1.4.2 prints that missing token, then fails its own validation.
    internal static async Task<CodeFormatterResult> ReferenceAsync(
        string text,
        PrinterOptions options,
        CancellationToken token
    )
    {
        var result = await CodeFormatter.FormatAsync(text, options, token);
        if (
            options.Formatter != Formatter.CSharpScript
            || result.Code == text
            || result.Code.Length == 0
            || result.ErrorDiagnostics.Any()
        )
        {
            return result;
        }
        var script = new CSharpParseOptions(LanguageVersion.Preview, kind: SourceCodeKind.Script);
        SyntaxToken? Terminator(string code)
        {
            var root = CSharpSyntaxTree
                .ParseText(code, script, cancellationToken: token)
                .GetCompilationUnitRoot(token);
            return
                root.Members.LastOrDefault()
                    is GlobalStatementSyntax { Statement: ExpressionStatementSyntax statement }
                ? statement.SemicolonToken
                : null;
        }
        if (
            Terminator(text) is not { IsMissing: true }
            || Terminator(result.Code) is not { IsMissing: false } end
        )
        {
            return result;
        }
        return new CodeFormatterResult
        {
            Code = result.Code.Remove(end.SpanStart, end.Span.Length),
            ReorderedModifiers = result.ReorderedModifiers,
            ReorderedUsingsWithDisabledText = result.ReorderedUsingsWithDisabledText,
            MovedTrailingTrivia = result.MovedTrailingTrivia,
        };
    }

    internal static async Task<CodeFormatterResult?> TryFormatAsync(
        string text,
        PrinterOptions options,
        CancellationToken token,
        bool validate = true
    )
    {
        if (
            !HasWorker
            || options.Formatter != Formatter.CSharp
            || options.IncludeAST
            || options.IncludeDocTree
            || options.Width <= 0
        )
        {
            return null;
        }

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

        if (formatted == null)
        {
            return null;
        }
        if (validate && formatted != text)
        {
            // Only CSharpier knows its reorder flags. Try its strict comparison first.
            // If that fails, let the reference printer and validator handle this file.
            var comparer = new SyntaxNodeComparer(
                text,
                formatted,
                false,
                false,
                false,
                SourceCodeKind.Regular,
                token
            );
            if (!string.IsNullOrEmpty(await comparer.CompareSourceAsync(token)))
            {
                return null;
            }
        }
        return new CodeFormatterResult { Code = formatted };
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
