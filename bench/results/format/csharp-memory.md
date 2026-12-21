# C# formatters in memory

On the [seven-project corpus](csharp.md), both formatters processed 10,656 files and rejected the same five. With one worker, tidy took 3.956 s and CSharpier took 24.856 s at the median, a 6.3× speedup.

| Formatter | Best | Median |
| --- | ---: | ---: |
| tidy `2e1e6ab` | 3.775 s | 3.956 s |
| CSharpier 1.4.3 | 24.594 s | 24.856 s |

The benchmarks in `bench/csharp` loaded the files before timing and ran one warmup followed by three measured passes each. The Rust worker reused one formatter. The .NET worker used `CSharpFormatter.Format`. The Rust inputs included UTF-8 byte order marks, while .NET's `File.ReadAllText` removed them.

Linux x64, Intel Xeon Platinum 8573C, .NET 10.0.15, release builds pinned to one logical CPU. Other work ran on the host during this measurement.
