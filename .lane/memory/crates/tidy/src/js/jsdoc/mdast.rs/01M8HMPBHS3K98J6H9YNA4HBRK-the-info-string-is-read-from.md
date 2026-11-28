---
id: 01M8HMPBHS3K98J6H9YNA4HBRK
anchor: fn fence_info
created: 2026-11-28T17:54:19Z
norm: "1"
sig: 897838b99bb0b4c4
body_hash: 9ecebfa5ca7afda4
raw_hash: ccb3f2cc1af828c0
lines: 473-477
---

The info string is read from the source, not from pulldown-cmark's CodeBlockKind::Fenced: pulldown-cmark decodes entities and escapes in it, and JSDoc must print it as written.
