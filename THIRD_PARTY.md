# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `heck`

[heck](https://github.com/withoutboats/heck) is copyright (c) 2015 The Rust Project Developers, under the
[MIT](licenses/heck/LICENSE-MIT) or [Apache-2.0](licenses/heck/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `heck/src/*.rt`, one for each case | The interface of version 0.5.0: the names, the order of the traits and wrappers, and the sentences in the examples of their documentation |
| `heck/specs/Words.antt`, `heck/specs/Lib.antt` | What its function `transform` gives: where a word starts, and how a word is written |
| `tests/oracle/src/main.rs` | Some of the test cases are those of its own tests |

The code in `convert.rt` and `unicode.rt` is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo`
downloads it. No copy of it is in this repository.

## The Unicode Character Database

Copyright (c) 1991-2023 Unicode, Inc., under the [Unicode License v3](licenses/unicode/LICENSE).

| Files | Have |
|:--|:--|
| `heck/specs/Tables.antt` | Which characters are letters, digits, lowercase and uppercase in version 17.0.0, and the other case of each |
| `heck/src/tables.rt` | The same data, packed |

The data came by way of the standard library of Rust 1.97: `tests/oracle` asks its `char` about every character, and
`tools/tables.py` writes both files from the answers. No file of Unicode is in this repository. A program that contains
the tables contains that data. Unicode and the Unicode Logo are registered trademarks of Unicode, Inc.

## unicode-ident-rattle

[unicode-ident-rattle](https://github.com/jiayaoqijia/unicode-ident-rattle) is under the same license as this
repository.

| Files | From `unicode_ident/proofs` |
|:--|:--|
| `Bytes.antt`, `Lookup.antt`, `Walk.antt` and `Windows.antt` in `heck/proofs` | The proof that a bit in a table tells whether a character is in a list of ranges, changed to fit the tables here. The files name their authors |

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
