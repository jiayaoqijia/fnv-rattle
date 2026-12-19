<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fnv-rattle</h1>

<p align="center">
  <strong>The hash function FNV-1a, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/servo/rust-fnv"><code>fnv</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20fnv%201.0.7-46%2C080%20cases-blue" alt="tested against fnv 1.0.7: 46,080 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/servo/rust-fnv"><img src="https://img.shields.io/badge/port%20of-fnv-dea584?logo=rust&amp;logoColor=white" alt="port of: fnv" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

FNV-1a turns bytes into a number: for each byte, one xor and one multiplication. It is small, quick for short keys, and
the same on every machine, so file formats and protocols use it too. This is the variant with 64 bits, for hash maps and
for hashes of your own.

```rust
use fnv::{FnvHashMap, FnvHasher};
use std::hash::Hasher;

let mut hasher = FnvHasher::default();
hasher.write(b"foo");
hasher.write(b"bar");
assert!(hasher.finish() == 0x8594_4171_f739_67e8);  // the hash of "foobar"

let mut stock: FnvHashMap<u32, u32> = FnvHashMap::default();
stock.insert(7, 100);
assert!(stock.get(&7).copied() == Some(100));
```

| Claim | Basis |
|:--|:--|
| The hasher gives FNV-1a, however the bytes are cut, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same results as the Rust crate, in 46,080 cases | **Tested** |
| It is about as fast as the Rust crate: faster for 4 and 8 bytes, 12 % slower for 16, the same from 1 KiB on | **Measured**, on one machine |

FNV is no protection against attackers: keys with the same hash are easy to find. Don't use it for a map whose keys come
from strangers.

**Related work.** [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/xxhash)
also has FNV-1a in Rattle, with 32 and 64 bits, as functions on slices. Their contracts fix the hash of the empty slice.
[vibed-and-tested/rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
builds the Rust crate itself, unchanged, with proofs that it is memory safe. This one has the interface of the Rust
crate, and proofs that its hashes are right.

## Features

- **Proved from the definition**, for slices of every length and for pieces.
- **`FnvHashMap` and `FnvHashSet`**, with what the standard library proves about its maps and sets.
- **No `unsafe`**, and 50 lines of code.
- **The whole interface of the Rust crate.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/fnv-rattle.git
cd fnv-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/fnv.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/fnv.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take seconds.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "fnv_rattle")
local_path_override(module_name = "fnv_rattle", path = "../fnv-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@fnv_rattle//fnv",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the whole definition
that the contracts rest on, from [`fnv/specs/Lib.antt`](fnv/specs/Lib.antt):

```
prime = 0x100000001b3

offset_basis = 0xcbf29ce484222325

step hash byte = bit_xor hash byte * prime % 2 ^ 64

fnv1a hash [] = hash
fnv1a hash (byte ∷ rest) = fnv1a (step hash byte) rest
```

It is the FNV-1a of the [authors' page](http://www.isthe.com/chongo/tech/comp/fnv/index.html) and of [RFC
9923](https://www.rfc-editor.org/rfc/rfc9923), sections 2 and 5.

```mermaid
flowchart LR
    src["<b>fnv/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>fnv/specs</b><br/>the hash, byte by byte"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>fnv/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `FnvHasher::default` | The hash is `offset_basis` |
| `FnvHasher::with_key` | The hash is the given key |
| `write` | The hash becomes `fnv1a` of the old one and the bytes |
| `write_u8` to `write_u128`, `write_usize`, `write_i8` to `write_i128`, `write_isize` | The same, with the number's bytes, the lowest first |
| `finish` | It gives the hash |
| `FnvHashMap`, `FnvHashSet` | What the standard library promises for its maps and sets |

[`fnv/specs/Lemmas.antt`](fnv/specs/Lemmas.antt) has laws for callers: that the cut between two writes makes no
difference, that a hash stays below 2 ^ 64, and the fact that the contracts of maps ask of a hasher.
[`example`](example) uses them.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`fnv/src/lib.rt`](fnv/src/lib.rt), and the definition above. The proof
  checker also computes [known hashes](fnv/proofs/Examples.antt) from it, and the offset basis itself, which the
  authors found by hashing a signature.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 50 | 23 | 79 |

A third of the proofs are known hashes, which the proof checker computes to test the definition. No step was hard.

## Design

For each byte, the xor changes the lowest 8 bits of the hash, and the product with the prime spreads them:

```mermaid
flowchart LR
    old["the hash<br/>64 bits"] --> x(("⊕"))
    byte["a byte"] --> x
    x --> times["<b>· 0x100000001b3</b><br/>modulo 2 ^ 64"]
    times --> new["the new hash"]
    new -- "next byte" --> old
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class times step
    class new done
```

Each byte needs the hash of the one before, so nothing can be done side by side. `write` takes 8 bytes in each turn of
its loop, which saves the test for the end between them, and then the rest one at a time.

## API

| Part | Available |
|:--|:--|
| `FnvHasher` | `with_key`, `Default`, `std::hash::Hasher` |
| Types | `FnvBuildHasher`, `FnvHashMap`, `FnvHashSet` |

### What is missing

- A `no_std` build.
- The crate has no FNV-1, no other sizes than 64 bits and no hash of a slice in one call, and neither has this.

The aliases `FnvHashMap<K, V>` and `FnvHashSet<T>` ask for `K: Hash` and `T: Hash`, which the Rust ones ask for only
when a key is used.

## Use it with an AI model

[`skills/fnv-rattle`](skills/fnv-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/fnv-rattle
/plugin install fnv-rattle@fnv-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/fnv-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Give each record of this file its FNV-1a hash, and prove that it doesn't depend on the size of the buffer.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`fnv/src`](fnv/src) | The code, with its contracts |
| [`fnv/specs`](fnv/specs) | The definition of the hash, and laws for callers |
| [`fnv/proofs`](fnv/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 46,080 hashes, and compares each with that of the Rust crate 1.0.7. A quarter each are for
the default hasher, for pieces that go on from any key, for the same with an integer of each type after each piece, and
for a number and a text that write themselves to the hasher. The lengths are all up to 300, some around 1 MiB, 3,000,001
and 2,000 random ones. The bytes are random, all 0, all 255, all high or counting up. The [quickstart](#quickstart) has
the commands.

<details>
<summary><b>Ten planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the product comes before the xor, as in FNV-1
- the prime has a wrong digit
- the offset basis has a wrong digit
- `with_key` ignores its key
- the last bytes are left out
- two bytes of a block are in the wrong order
- a byte of a block is used twice
- `finish` gives 32 bits only
- `write` starts over
- `write` forgets what it did

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `fnv` 1.0.7, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `write_u32` | 1.9 ns | 3.1 ns | **1.5 ns** |
| `write_u64` | **4.1 ns** | 8.4 ns | 4.2 ns |
| 4 bytes | **4.1 ns** | 6.1 ns | 6.1 ns |
| 16 bytes | 11.9 ns | **10.7 ns** | **10.7 ns** |
| 64 bytes | 65.4 ns | **62.9 ns** | 63.0 ns |
| 1 KiB | 1.50 µs | 1.50 µs | 1.50 µs |
| 1 MiB | 1.57 ms | 1.57 ms | 1.57 ms |
| `FnvHashMap`, 10,000 inserts, each | **21.8 ns** | 25.2 ns | 25.7 ns |
| `FnvHashMap`, `get` | 6.8 ns | 6.8 ns | **6.4 ns** |
| The default `HashMap`, 10,000 inserts, each | **15.9 ns** | 39.2 ns | 39.5 ns |
| The default `HashMap`, `get` | **4.8 ns** | 12.8 ns | 12.6 ns |

For long texts, every version waits for one multiplication after the other, at 0.67 GB/s. With 16 bytes this one is 12 %
slower than Rust, and with 64 bytes 4 %. The rows on maps compare the maps of the two standard libraries too, and not
only the hashes.

These are the best of 36 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should my map use it?

In Rattle, mostly not. Rust's maps use SipHash by default, which is slow for short keys. Rattle's use another, quick
hasher, and the benchmarks show that it makes maps faster than this one does. Use `FnvHashMap` if you port a program
that has it, and `FnvHasher` if you need the numbers of FNV-1a themselves.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `fnv` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //fnv:fnv.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/fnv-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

fnv-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The hash is by Glenn Fowler, Landon Curt Noll and Kiem-Phong Vo. The interface follows
[`fnv`](https://github.com/servo/rust-fnv), copyright (c) 2017 its contributors, which is under the Apache-2.0 or MIT
license, as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from
where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
