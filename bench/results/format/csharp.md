# Formatters: C#

8538 files, 73.7 MiB. The CLI times include process startup and file I/O. Each tool checks every file. A time is the
mean of 10 runs, or 3 for CSharpier and dotnet format.

| Tool            |      Time | Against tidy |
| --------------- | --------: | -----------: |
| tidy            |    849 ms |        1.00x |
| tidy (1 thread) |  6,382 ms |        7.52x |
| csharpier       | 33,921 ms |       39.96x |
| dotnet format   | 35,467 ms |       41.78x |

`dotnet format whitespace` only fixes whitespace, and keeps line breaks where they are: it does less than the others.

## In memory

The same corpus, already loaded, on the same machine (2026-11-27). tidy reuses one `csharp::Formatter` per worker;
CSharpier calls `CSharpFormatter.Format` after a warm-up pass. The tidy times are the median of three best-of-five
measurements; the CSharpier times are the best of three.

| Formatter         | 1 thread | 16 threads |
| ----------------- | -------: | ---------: |
| tidy, `6a09e28`   | 2,653 ms |     505 ms |
| tidy, `f1becf9`   | 2,570 ms |     511 ms |
| CSharpier 1.4.1   | 16,588 ms |   3,021 ms |

tidy at `f1becf9` is 6.45x as fast as CSharpier on one thread and 5.91x on 16. The one-thread improvement over
`6a09e28` is repeatable; the 16-thread timings overlap (504–530 ms before, 508–522 ms after).

## CLI setup

- Date: 2026-11-26
- Commit: a7827cf
- Machine: AMD EPYC 7763, 16 threads, Windows 11
- Tools: tidy at the commit above, CSharpier 1.4.1, dotnet format 11.0.100
