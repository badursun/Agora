# Filename aliases on the Mac workspace volume

Measured for t-7231 on 2026-12-15 on `ersins-macbook-air`, macOS 27.2.1 (build `26B131`). The shared checkout was
on the APFS volume mounted at `/System/Volumes/Data`.

In a scratch directory inside the checkout, I ran `/usr/bin/touch` once for each spelling in table order. I counted
the directory entries and compared device and inode for all 28 pairs. I repeated the test in a fresh directory in
reverse order. Both runs produced three distinct files and the same seven colliding pairs.

| Spelling | Non-ASCII code point | Inode in table order | Inode in reverse order |
| --- | --- | ---: | ---: |
| `ss` | | 83949140 | 83949146 |
| `ß` | U+00DF | 83949140 | 83949146 |
| `ẞ` | U+1E9E | 83949140 | 83949146 |
| `ﬁ` | U+FB01 | 83949141 | 83949145 |
| `fi` | | 83949141 | 83949145 |
| `Straße` | U+00DF | 83949142 | 83949144 |
| `STRASSE` | | 83949142 | 83949144 |
| `STRAẞE` | U+1E9E | 83949142 | 83949144 |

Within each group, the directory retained the first spelling created. The entries were `ss`, `ﬁ`, and `Straße`
in table order, and `ẞ`, `fi`, and `STRAẞE` in reverse order. These results describe the APFS volume used by this
checkout.
