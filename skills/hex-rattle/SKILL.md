---
name: hex-rattle
description: "Use hex-rattle, proved hexadecimal encoding and decoding for Rattle. Use when Rattle code (.rt files) writes bytes as hexadecimal text or reads it, such as hashes, keys, addresses and colours, when porting Rust code that uses the `hex` crate, or when a proof has to say what a hexadecimal text stands for."
license: GPL-3.0-only
---

# hex-rattle

Hexadecimal text, as in section 8 of RFC 4648 and in both cases. Its contracts are proved, so your own proofs can build
on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `hex-rattle`. If there is none, clone `https://github.com/jiayaoqijia/hex-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "hex_rattle")
   local_path_override(module_name = "hex_rattle", path = "../hex-rattle")
   ```

3. Add `"@hex_rattle//hex"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use hex::FromHexError;

let text = hex::encode("kiwi");                      // "6b697769", a String
let loud = hex::encode_upper(&[1, 2, 3, 15, 16]);    // "0102030F10"
let bytes = hex::decode("f9B4Ca");                   // Ok(vec![0xf9, 0xb4, 0xca])

let mut key = [0; 4];
let done = hex::decode_to_slice("6b697769", &mut key);              // Ok(()), and key is b"kiwi"
let same: Result<[u8; 4], FromHexError> = hex::decode_to_array("6b697769");
```

- **The input** is a `&str`, a `&[u8]`, an array, or a reference to a `String`, a `Vec<u8>` or an array. A `Vec` or a
  `String` by value isn't accepted, so write `&`.
- **There is no `FromHex` and no `ToHex`.** Write `hex::decode(text)` for `Vec::from_hex(text)`,
  `hex::decode_to_array(text)` for `<[u8; N]>::from_hex(text)`, and `hex::encode(bytes)` for
  `bytes.encode_hex::<String>()`.
- **`0x`, spaces and line breaks are wrong characters.** Take them away first.
- **Slices have to fit exactly**: `encode_to_slice` needs twice the length of the input, and `decode_to_slice` half of
  it.
- **Errors come in this order**: `OddLength`, `InvalidStringLength`, `InvalidHexCharacter { c, index }`. The `index`
  counts bytes, and `c` is one byte, also if the text has characters of more than one.
- **After an `InvalidHexCharacter`, `decode_to_slice` has written the bytes before it.** After the other errors, the
  slice is as it was.
- **It isn't for secrets** if someone can measure the time, since that depends on the data.

## Prove with it

`Rattle.hex.specs` has the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `digits is_upper bytes` | The text of the bytes |
| `decode text` | `Ok` of the bytes, or `Err` of the first error |
| `decode_exactly size text` | The same, with `InvalidStringLength` if there aren't `size` bytes |
| `value c` | What a digit stands for, and 16 for any other character |
| `AreDigits text` | All characters are digits |
| `bytes text` | The bytes, if all are digits |
| `left_by error text slice` | What `decode_to_slice` leaves in the slice after an error |

The functions are generic, so a contract first says which list the input is. For a `&str` or a slice, that is `.now`:

| After | The fact is |
|:--|:--|
| `let text = hex::encode(bytes)` | `known.encode.ensures.value : (list : List ℕ) × (list ≡ bytes.now) × (result ≡ digits false list)` |
| `let result = hex::decode(text)` | `known.decode.ensures.value : (list : List ℕ) × (list ≡ text.now) × (result ≡ decode list)` |

So `known.decode.ensures.value.2 ∙ ap decode known.decode.ensures.value.1` proves `result ≡ decode text.now`.

`Rattle.hex.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `decode-digits u list small` | `decode (digits u list) ≡ Ok list`, where `small : AreBytes list` says that each number is below 256 |
| `digits-injective u one other small small' same` | `one ≡ other`, from `digits u one ≡ digits u other` |
| `digits-append u front back` | The text of a whole is that of its parts |
| `length-digits u list` | The text is twice as long |
| `accepts text even fine` | `decode text ≡ Ok (bytes text)`, for an even number of digits |
| `accepted text list is` | The other way round: the length is even, all are digits, and `list ≡ bytes text` |
| `bad_character text c place is` | The length is even, `c` stands at `place` and isn't a digit, and all before it are |
| `encode-decoded text list is` | `digits false list ≡ map to_ascii_lowercase text`, if `decode text ≡ Ok list` |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `encode-decoded` after a `match`, and shows how to carry
`decode text ≡ Ok list` to the goal.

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
