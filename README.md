<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">hex-rattle</h1>

<p align="center">
  <strong>Hexadecimal text, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/KokaKiwi/rust-hex"><code>hex</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20hex%200.4.3-72%2C901%20cases-blue" alt="tested against hex 0.4.3: 72,901 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/KokaKiwi/rust-hex"><img src="https://img.shields.io/badge/port%20of-hex-dea584?logo=rust&amp;logoColor=white" alt="port of: hex" /></a>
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

Hashes, keys and addresses are written as hexadecimal text, with two digits for each byte. This library writes that text
and reads it back. When a text can't be read, it says which character is wrong and where. Fast code looks at 32
characters at once, and sees only that one of them is wrong. Here it is proved that the answer is still the first of
them, and that every other text gives the right bytes.

```rust
use hex::FromHexError;

assert!(hex::encode("kiwi") == "6b697769");
assert!(hex::encode_upper(&[1, 2, 3, 15, 16]) == "0102030F10");
assert!(hex::decode("f9B4Ca") == Ok(vec![0xf9, 0xb4, 0xca]));

assert!(hex::decode("123") == Err(FromHexError::OddLength));
assert!(hex::decode("66ag") == Err(FromHexError::InvalidHexCharacter { c: 'g', index: 3 }));
```

| Claim | Basis |
|:--|:--|
| Each function gives exactly the text, the bytes or the error that the definition says, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same results as the Rust crate, in 72,901 cases | **Tested** |
| For 1 KiB it is 18 to 38 times as fast as the Rust crate, which has no SIMD code, and for 8 bytes 1.4 to 2.5 times | **Measured**, on one machine |

**Related work.** Others have hexadecimal text in Rattle too:

- [greglum/kurokeep-rattle](https://github.com/greglum/kurokeep-rattle/tree/d0c0b38b31634c7415a20875220d88fc6dbc8d2f/crates/hex)
  has a `hex` with exact contracts for encoding and decoding, in lower case only.
- [iluebbe/coilback](https://github.com/iluebbe/coilback/tree/49cc8f4d2ae870c7ee5205b36151911dd74ccbbb/coilback) has both
  with exact contracts as well. It writes lower case and reads either case, and it also has base 64.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/hex)
  has a `hex` with SIMD code. For a whole text, its contracts give the length of the result.
- [vibed-and-tested/rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
  compiles the Rust crate itself, unchanged, in a small program that is proved to be safe for memory.

This one adds the functions of the Rust crate with exact contracts for its errors, so which character is wrong and where,
and for what stays in a slice. It has SIMD code under those contracts, and was tested against the crate.

## Features

- **Proved from the definition**, for texts and slices of every length.
- **Errors are proved too**: which character is wrong, at which place, and which error comes first if there are several
  reasons.
- **Proved laws for callers**: decoding undoes encoding, different bytes have different texts, and exactly the texts
  with an even number of digits can be decoded.
- **SIMD code**: 16 bytes at a time, with AVX2.
- **The functions of the Rust crate**, without [its traits](#what-is-missing).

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
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/hex-rattle.git
cd hex-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/hex.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/hex.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "hex_rattle")
local_path_override(module_name = "hex_rattle", path = "../hex-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@hex_rattle//hex",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`hex/specs/Lib.antt`](hex/specs/Lib.antt). Texts and slices are lists of bytes, and `∷` puts
one in front of a list:

```
digit is_upper v = cond (ltb v 10) (48 + v) (cond is_upper 65 97 + (v - 10))

digits u [] = []
digits u (byte ∷ rest) = digit u (byte / 16) ∷ digit u (byte % 16) ∷ digits u rest

value c = …                        -- 0 to 15 for a digit in either case, and 16 for every other character

first_bad place [] = none
first_bad place (c ∷ rest) =
    cond (ltb (value c) 16) (first_bad (suc place) rest) (some (InvalidHexCharacter c place))

bytes (high ∷ low ∷ rest) = (value high * 16 + value low) ∷ bytes rest
bytes _ = []

read text = elim (first_bad 0 text) [ none ↦ Ok (bytes text) | some error ↦ Err error ]

decode text = cond (eqb (length text % 2) 0) (read text) (Err OddLength)
```

```mermaid
flowchart LR
    src["<b>hex/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>hex/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>hex/proofs</b><br/>answers to the goals"] --> antt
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
| `encode`, `encode_upper` | The result is `digits` of the bytes, in lower or in upper case |
| `encode_to_slice` | The slice holds those digits if it is exactly twice as long as the input. Otherwise the result is `InvalidStringLength`, and the slice stays as it was |
| `decode` | The result is `decode` of the text: the bytes, or `OddLength`, or else the first character that isn't a digit with its place |
| `decode_to_slice` | The same, where `InvalidStringLength` comes after `OddLength` and before a wrong character. It also says what an error leaves in the slice |
| `decode_to_array` | The same for an array |

Nothing panics, and every call ends. [`hex/specs/Lemmas.antt`](hex/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `decode-digits` | Decoding undoes encoding, in both cases |
| `digits-injective` | Two texts are equal only if their bytes are |
| `accepts`, `accepted` | A text can be decoded if its length is even and every character is a digit, and only then |
| `bad_character` | The character of an `InvalidHexCharacter` is at that place, it isn't a digit, and all before it are |
| `encode-decoded` | Encoding what was decoded gives the text again, in lower case |

[`example`](example) uses the last one for a function that brings a text to lower case.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`hex/src/lib.rt`](hex/src/lib.rt), and the definition above. The proof
  checker also computes [known texts](hex/proofs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 180 | 82 | 1,097 |

That is about six lines of proof for each line of code. Most are about the vectors: that each lane holds what one
character gives by itself, and that the lanes end up in the right order. What a single lane does is no work, since the
proof checker tries all 256 characters.

## Design

**Writing.** A byte's two halves pick their digits from a table of 16, and one instruction does that for 16 bytes. Then
the two vectors are put together like a zip:

```mermaid
flowchart LR
    in["16 bytes<br/>f9 b4 …"] -- "high halves" --> hi["<b>look up</b><br/>f b …"]
    in -- "low halves" --> lo["<b>look up</b><br/>9 4 …"]
    hi --> zip(("zip"))
    lo --> zip
    zip --> out["32 digits<br/>f9b4…"]
    classDef look fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class hi,lo look
    class out done
```

**Reading.** Each of 32 characters is tested and turned into its value without a table. If all are digits, then the even
and the odd places become the two halves of the bytes. If one isn't, then the loop goes on with one pair at a time,
which finds the first one:

```mermaid
flowchart LR
    in["32 characters"] --> test{"all digits?"}
    test -- "yes" --> pair["<b>even places · 16 + odd places</b>"]
    pair --> out["16 bytes"]
    out -- "next 32" --> in
    test -- "no" --> slow["<b>a pair at a time</b><br/>with a table of 256"]
    slow --> err["the first wrong character,<br/>and its place"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class pair,slow step
    class out done
    class err bad
```

What is left at the end, fewer than 16 bytes, goes one byte at a time in both directions.

## API

| Part | Available |
|:--|:--|
| Encoding | `encode`, `encode_upper`, `encode_to_slice` |
| Decoding | `decode`, `decode_to_slice`, `decode_to_array` |
| `FromHexError` | `InvalidHexCharacter { c, index }`, `OddLength`, `InvalidStringLength`, with `Clone`, `Copy`, `Debug`, `Display`, `PartialEq`, `std::error::Error` |

The functions take what can be seen as a slice of bytes and be copied: `&str`, `&[u8]`, `&String`, `&Vec<u8>`, arrays
and references to them.

### What is missing

- The trait `FromHex`. For `Vec<u8>::from_hex` use `decode`, and for `<[u8; N]>::from_hex` use `decode_to_array`, which
  the Rust crate doesn't have.
- The trait `ToHex`, which collects the digits into any type that is made from characters.
- A `Vec` or a `String` by value as the input. Write `&` before it.
- The module `serde`, and a `no_std` build.

Two details of the Rust crate differ from its documentation, and this port does what the code does. `encode_to_slice`
needs a slice of exactly twice the length, where the documentation says at least. And `InvalidHexCharacter` has one byte
as its character, so for `é` it has `Ã`, the first of its two bytes.

## Use it with an AI model

[`skills/hex-rattle`](skills/hex-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/hex-rattle
/plugin install hex-rattle@hex-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/hex-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a SHA-256 digest from the command line as hexadecimal text, and prove that every other text is refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`hex/src`](hex/src) | The code, with its contracts |
| [`hex/specs`](hex/specs) | The definition of the text, and laws for callers |
| [`hex/proofs`](hex/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 72,901 cases, and compares each with what the Rust crate 0.4.3 gave: the text or the bytes,
the error with its character and place, its message, and what is left in a slice after an error. Among them are each of
the 256 characters at each of the first 70 places of a text, all lengths up to 130, some around 64 and 128 KiB, slices
that are too short and too long, 1,500 texts with up to four wrong characters, and random bytes. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Sixteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `encode` writes upper case
- `encode_upper` writes lower case
- `encode_to_slice` takes a slice that is one byte too long
- `encode_to_slice` gives `OddLength` for a slice of the wrong size
- `decode_to_array` gives zeros for every text that can be decoded
- both digits of a byte come from its low half
- the two digits of each byte are swapped in the vectors
- the table of digits has a `G` for the `F`
- the `String` has one character too many
- `decode_to_slice` doesn't look at the length of the slice
- it looks at that length first, so `InvalidStringLength` hides `OddLength`
- the second character of a pair is reported at the place of the first
- the second character of a pair is looked at first, so that one is reported if both are wrong
- the table of values takes `g` for a digit
- the vectors take `g` and `G` for digits
- two bytes of a group of 16 have each other's high half

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

One call, and the lower the better. The length is that of the bytes, so a text has twice as many characters. `Rust` is
`hex` 0.4.3, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column lets
rustc assume it too.

| Call | Length | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `encode` | 8 bytes | **41.5 ns** | 73.1 ns | 82.3 ns |
| | 32 bytes | **75.9 ns** | 216 ns | 256 ns |
| | 1 KiB | **150 ns** | 5.69 µs | 7.06 µs |
| | 1 MiB | **213 µs** | 5.98 ms | 7.18 ms |
| `encode_to_slice` | 8 bytes | **14.2 ns** | 19.6 ns | 19.9 ns |
| | 32 bytes | **12.0 ns** | 74.0 ns | 74.0 ns |
| | 1 KiB | **98.6 ns** | 2.32 µs | 2.34 µs |
| | 1 MiB | **124 µs** | 2.39 ms | 2.38 ms |
| `decode` | 8 bytes | **37.1 ns** | 50.9 ns | 50.7 ns |
| | 32 bytes | **54.7 ns** | 194 ns | 196 ns |
| | 1 KiB | **303 ns** | 10.9 µs | 10.8 µs |
| | 1 MiB | **313 µs** | 12.6 ms | 12.8 ms |
| `decode_to_slice` | 8 bytes | **15.5 ns** | 42.1 ns | 39.2 ns |
| | 32 bytes | **14.8 ns** | 160 ns | 148 ns |
| | 1 KiB | **272 ns** | 5.21 µs | 4.78 µs |
| | 1 MiB | **274 µs** | 13.8 ms | 14.0 ms |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. The
bytes are random. For 1 MiB, `encode_to_slice` writes the text of 8.5 GB of bytes in a second, and `decode_to_slice`
reads 3.8 GB. The Rust crate works on one character at a time. Other crates for Rust use SIMD as this port does, and
weren't measured. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for keys and other secrets?

Better not. The last bytes are looked up in a table, and reading stops at the first wrong character, so the time of a
call can depend on the data. Nothing is proved about timing. The Rust crate makes no promise about it either.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `hex` there.

### Why is there an `unsafe` call?

A `String` has to be valid UTF-8, and checking the text again would take time. `String::from_utf8_unchecked` doesn't
check it, and the build asks for a proof instead. The proof says that all digits are ASCII.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //hex:hex.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/hex-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

hex-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`hex`](https://github.com/KokaKiwi/rust-hex), copyright (c) 2013-2014 The Rust Project Developers
and (c) 2015-2020 The rust-hex Developers, which is under the MIT or Apache-2.0 license, as you choose. Its authors have
no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
