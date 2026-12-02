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

## Setup

- Date: 2026-11-26
- Commit: a7827cf
- Machine: AMD EPYC 7763, 16 threads, Windows 11
- Tools: tidy at the commit above, CSharpier 1.4.1, dotnet format 11.0.100
