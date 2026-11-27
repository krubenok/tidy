# Parsers: C#

8355 of 8538 files, 72.30 MB: the files that every tool accepts. Each tool parses them on one thread, from memory, and drops what it builds. A time is the median of 5 passes. The tools build different things: a tree for a formatter keeps comments and positions, and a value keeps only the data.

| Tool                | Builds                |      Time |   Speed | Against fastest | Rejects |
| ------------------- | --------------------- | --------: | ------: | --------------: | ------: |
| tidy                | Roslyn's tree, trivia |    730 ms | 99 MB/s |           1.00x |       0 |
| tree-sitter-c-sharp | tree, error tolerant  | 17,352 ms |  4 MB/s |          23.76x |     183 |

## Setup

- Date: 2026-11-26
- Commit: a7827cf
- Machine: AMD EPYC 7763, 16 threads, Windows 11
- Tools: tidy at the commit above, tree-sitter 0.26.13, tree-sitter-c-sharp 0.23.5
