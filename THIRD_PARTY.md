# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `fnv`

Copyright (c) 2017 Contributors, under the [Apache-2.0](licenses/fnv/LICENSE-APACHE) or
[MIT](licenses/fnv/LICENSE-MIT) license, as you choose.

| File | Follows |
|:--|:--|
| `fnv/src/lib.rt` | The interface of version 1.0.7, in its `lib.rs`: the names, the signatures and what each function does |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The definition

FNV is by Glenn Fowler, Landon Curt Noll and Kiem-Phong Vo. [Their
page](http://www.isthe.com/chongo/tech/comp/fnv/index.html) and [RFC 9923](https://www.rfc-editor.org/rfc/rfc9923)
describe it, and `fnv/specs/Lib.antt` follows them. It copies no text or code from there. The known hashes in
`fnv/proofs/Examples.antt` are from the authors' test vectors.

## Other FNV-1a in Rattle

[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/xxhash)
has FNV-1a with 32 and 64 bits, with proofs. Nothing here comes from there.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
