# Formatters: C#, in memory

8538 files, 73.7 MiB, already in memory. Each tool formats every file once to warm up, then once per run; a time is the best of 5 runs. Each tidy worker keeps one `csharp::Formatter`, as `tidy check` does, and CSharpier calls `CSharpFormatter.Format`, as its CLI does. Neither starts a process or reads or writes a file.

| Threads |     tidy |  tidy speed | CSharpier | CSharpier speed | tidy is faster by |
| ------: | -------: | ----------: | --------: | --------------: | ----------------: |
|       1 | 2,341 ms |  31.5 MiB/s | 16,386 ms |       4.5 MiB/s |             7.00x |
|      16 |   278 ms | 264.8 MiB/s |  3,553 ms |      20.7 MiB/s |            12.77x |

## Setup

- Date: 2026-12-02
- Commit: 189890b
- Machine: AMD EPYC 7763 64-Core Processor , 16 cores, 10.0.26300
- Tools: tidy at the commit above, CSharpier 1.4.1, .NET 10.0.15
