# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Encoding gives exactly the text of the bytes.** That holds for every slice of bytes and both cases. The contracts are
in [`hex/src/lib.rt`](hex/src/lib.rt), and the text is defined in [`hex/specs/Lib.antt`](hex/specs/Lib.antt).

**Decoding gives exactly the bytes, or exactly the error.** The error is the one that comes first: an odd length, then a
slice of the wrong size, then the first character that isn't a digit, with its place.

**A slice is left as the contract says**, also after an error.

**Decoding undoes encoding**, and nothing but an even number of digits can be decoded. These laws and more are in
[`hex/specs/Lemmas.antt`](hex/specs/Lemmas.antt).

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One function has an `unsafe` block, which turns bytes into a `String`. The build asks for a proof that they are valid
  UTF-8, and has it. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Yes. Don't use it for secrets if someone can measure the time |
| Does it behave as the Rust crate does? | 72,901 cases give the same results. The contracts say nothing of the crate |
| Is an error's message right? | The tests compare it with that of the Rust crate. It has no contract |
| What if the input is of a type of your own, with an `AsRef<[u8]>`? | The contract speaks of the bytes that its `as_ref_gives` allows. If you leave that out, the contract says little |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the text.** It is about 40 lines. [`hex/proofs/Examples.antt`](hex/proofs/Examples.antt) has known
  texts that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
