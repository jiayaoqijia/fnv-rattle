---
name: fnv-rattle
description: "Use fnv-rattle, the proved hash function FNV-1a with 64 bits for Rattle. Use when Rattle code (.rt files) computes an FNV hash, needs a small hash that is the same on every machine, uses `FnvHashMap`, `FnvHashSet` or `FnvHasher`, when porting Rust code that uses the `fnv` crate, or when a proof has to say what such a hash is."
license: GPL-3.0-only
---

# fnv-rattle

The hash function FNV-1a with 64 bits, as a `Hasher`. Its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `fnv-rattle`. If there is none, clone `https://github.com/jiayaoqijia/fnv-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "fnv_rattle")
   local_path_override(module_name = "fnv_rattle", path = "../fnv-rattle")
   ```

3. Add `"@fnv_rattle//fnv"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use fnv::{FnvHashMap, FnvHasher};
use std::hash::Hasher;

let mut hasher = FnvHasher::default();           // or FnvHasher::with_key(earlier), to go on from a hash
hasher.write(b"foo");
hasher.write(b"bar");
let hash = hasher.finish();                      // 0x85944171f73967e8, the hash of "foobar"

let mut stock: FnvHashMap<u32, u32> = FnvHashMap::default();
stock.insert(7, 100);
```

- **Use `write` for bytes.** `"foobar".hash(&mut hasher)` also writes a byte 255 after the text, as Rust does.
- **`write_u32` and the like** write the number's bytes, the lowest first.
- **There is no `FnvHashMap::new`**, as in Rust. Use `FnvHashMap::default()`.
- **For a plain map, use the standard library's `HashMap`.** Its own hasher is faster in Rattle.
- **It's no protection against attackers.** Keys with the same hash are easy to find.

## Prove with it

`Rattle.fnv.specs` has the definitions, on lists of bytes. A contract sees an `FnvHasher` as its hash, a number.

| Word | Meaning |
|:--|:--|
| `offset_basis` | The hash of no bytes |
| `fnv1a hash bytes` | The hash after these bytes, from the one before. The hash of a text is `fnv1a offset_basis text`. |
| `step hash byte` | The same for one byte |
| `hashing hash` | The hasher as the standard library's contracts see it |

| After | The fact is |
|:--|:--|
| `let mut hasher = FnvHasher::default()` | `hasher ≡ offset_basis` |
| `hasher.write(bytes)` | `hashing self.new ≡ bytes bytes.now (hashing self.old)`, so `self.new ≡ fnv1a self.old bytes.now` |
| `hasher.finish()` | `result ≡ self.now` |

`Rattle.fnv.specs.Lemmas` has the laws that callers need. Add the ones that you use to your `default_tactic`:

| Lemma | Says |
|:--|:--|
| `fnv1a-append hash xs ys` | `fnv1a hash (xs ++ ys) ≡ fnv1a (fnv1a hash xs) ys` |
| `fnv1a-small hash bytes small` | A hash stays below `2 ^ 64` |
| `fnv_hasher` | The hash of a key is the same each time. The contracts of `FnvHashMap` and `FnvHashSet` ask for it. |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) needs one line for a hash in two parts and for a map:

```antt
pub ruleset default_tactic = (with_maps, fnv_hasher, fnv1a-append)
```

In a loop over pieces, let the invariant say `now.hasher ≡ fnv1a offset_basis (what came so far)`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
