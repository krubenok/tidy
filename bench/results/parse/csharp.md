# Parsers: C#

9669 of 9863 files, 84.54 MB: the files that every tool accepts. Each tool parses them on one thread, from memory, and drops what it builds. A time is the median of 20 passes. The tools build different things: a tree for a formatter keeps comments and positions, and a value keeps only the data.

| Tool                | Builds                |        Time |    Speed | Against fastest | Rejects |
| ------------------- | --------------------- | ----------: | -------: | --------------: | ------: |
| tidy                | Roslyn's tree, trivia |   640.44 ms | 132 MB/s |           1.00x |       0 |
| tree-sitter-c-sharp | tree, error tolerant  | 11137.66 ms |   8 MB/s |          17.39x |     194 |

## Setup

- Date: 2026-12-02
- Commit: b1d8687
- Machine: Apple M1 Max, 10 cores, macOS 15.7.9
- Tools: tidy at the commit above, tree-sitter-c-sharp 0.23.5
