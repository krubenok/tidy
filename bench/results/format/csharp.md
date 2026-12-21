# C# formatter checks

## CSharpier 1.4.3

On Linux x64, tidy matched CSharpier 1.4.3 byte for byte on all 10,651 accepted files. Both rejected the same five files. Of the accepted files, 8,852 changed on the first pass and 17 changed again on the second. Both passes matched. All 217 C# fixtures matched Roslyn 5.12.0 trees, CSharpier output and fixture expectations.

The corpus contains 10,656 nonempty C# files (98,931,732 bytes), selected with the filters in `bench/run.ts`. One empty file was excluded.

| Repository | Revision |
| --- | --- |
| Newtonsoft.Json | `52fa3ae` |
| AutoMapper | `6fb123e` |
| Polly | `2f2627d` |
| Serilog | `f951c20` |
| MessagePack-CSharp | `75d8c28` |
| CSharpier | `f228d9a` |
| Aspire | `3caeff7` |

## CLI performance

| Check | Runs | Median | Range |
| --- | ---: | ---: | ---: |
| tidy `5d8b43e` | 10 | 1.250 s | 1.230–1.403 s |
| tidy `2e1e6ab` | 10 | 1.310 s | 1.230–1.641 s |
| tidy `5d8b43e` (1 thread) | 10 | 4.004 s | 3.895–4.132 s |
| tidy `2e1e6ab` (1 thread) | 10 | 4.056 s | 3.857–4.683 s |
| CSharpier 1.4.3 | 2 | 31.198 s | 31.150–31.246 s |

Linux x64, Intel Xeon Platinum 8573C, four-CPU quota, Rust 1.98.0 release builds, .NET 10.0.15. Each command ran once to warm up. The tidy builds ran in alternating order on the same files in tmpfs. CSharpier ran separately on the same machine and corpus. Times include process startup, validation and diagnostics redirected to files.

The commands were `tidy check --no-config --no-embedded` with and without `--threads 1`, and `csharpier check`. Both tools reported formatting differences and invalid input. The [in-memory benchmark](csharp-memory.md) excludes file discovery and process startup.

Compared with the previous PR build, median wall time increased by 4.8% with default threading and 1.3% on one thread. In ten additional alternating pairs with both binaries pinned to CPUs 0–3, the default-thread median fell from 1.658 s to 1.639 s. The direction changed with CPU affinity, so these runs cannot rule out a small regression.

The three 40-level trailing lambda cases from CSharpier 1.4.3 exceeded a 10-second timeout together on the old Rust oracle. The new oracle matched all three and a 250-term binary expression in under 10 ms. The old printer rejected that expression at its fixed depth limit.
