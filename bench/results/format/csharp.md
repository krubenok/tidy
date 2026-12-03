# Formatters: C#

9863 files, 85.5 MB. Each tool checks every file. A time is the mean of 10 runs in each order, or 3 for Prettier.

| Tool            |       Time | Against tidy |
| --------------- | ---------: | -----------: |
| tidy            |   307.9 ms |        1.00x |
| tidy (1 thread) |  1876.4 ms |        6.09x |
| dotnet format   | 13494.9 ms |       43.82x |
| csharpier       | 32501.7 ms |      105.54x |

## Setup

- Date: 2026-12-02
- Commit: b1d8687
- Machine: Apple M1 Max, 10 cores, macOS 15.7.9
- Tools: tidy at the commit above, dotnet format 10.0.404, CSharpier 1.4.2
