# Formatters: C#, in memory

8538 files, 73.7 MiB, already in memory. Each tool formats every file once to warm up, then once per run; a time is the best of 5 runs. Each tidy worker keeps one `csharp::Formatter`, as `tidy check` does, and CSharpier calls `CSharpFormatter.Format`, as its CLI does. Neither starts a process or reads or writes a file.

| Threads |     tidy |  tidy speed | CSharpier | CSharpier speed | tidy is faster by |
| ------: | -------: | ----------: | --------: | --------------: | ----------------: |
|       1 | 2,580 ms |  28.6 MiB/s | 19,773 ms |       3.7 MiB/s |             7.67x |
|      16 |   320 ms | 230.2 MiB/s |  4,052 ms |      18.2 MiB/s |            12.66x |

## Setup

- Date: 2026-12-02
- Commit: b569f9d
- Machine: AMD EPYC 7763 64-Core Processor , 16 cores, 10.0.26300
- Tools: tidy at the commit above, CSharpier 1.4.2, .NET 10.0.15
