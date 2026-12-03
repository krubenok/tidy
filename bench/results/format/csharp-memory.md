# Formatters: C#, in memory

9863 files, 85.5 MiB, already in memory. Each tool formats every file once to warm up, then once per run; a time is the best of 5 runs. Each tidy worker keeps one `csharp::Formatter`, as `tidy check` does, and CSharpier calls `CSharpFormatter.Format`, as its CLI does. Neither starts a process or reads or writes a file.

| Threads |     tidy |  tidy speed | CSharpier | CSharpier speed | tidy is faster by |
| ------: | -------: | ----------: | --------: | --------------: | ----------------: |
|       1 | 1,606 ms |  53.3 MiB/s | 10,329 ms |       8.3 MiB/s |             6.43x |
|      10 |   203 ms | 421.3 MiB/s |  2,351 ms |      36.4 MiB/s |            11.58x |

## Setup

- Date: 2026-12-02
- Commit: b1d8687
- Machine: Apple M1 Max, 10 cores, macOS 15.7.9
- Tools: tidy at the commit above, CSharpier 1.4.2, .NET 10.0.15
