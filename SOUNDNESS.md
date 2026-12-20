# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The result of each conversion.** For every valid text, the eight methods give exactly the text that
[`heck/specs/Lib.antt`](heck/specs/Lib.antt) defines: the text is split into words, each word is put in a case, and they
are joined. The methods with a second name give the same, and so does what `{}` writes for each wrapper.

**Laws about that definition.** "Text" is a list of characters here:

| Theorem | Says |
|:--|:--|
| `words_have_all` in [`Words.antt`](heck/specs/Lemmas/Words.antt) | The words, one after the other, are the letters and digits of the text. None is lost, added or moved |
| `words_joined` in the same file | Words that are joined with a separator are the words of the result |
| `snake_scalars` and seven others, and `writes_utf8`, in [`Scalars.antt`](heck/specs/Lemmas/Scalars.antt) | A text of valid characters gives valid characters, and so a valid `str` gives valid UTF-8 |
| `snake_ascii`, `kebab_ascii`, `shouty_snake_ascii`, `shouty_kebab_ascii`, `title_ascii` and `train_ascii` in [`Twice.antt`](heck/specs/Lemmas/Twice.antt) | For every ASCII text, converting twice gives the same as once |
| `snake_twice` and five others in the same file | The same for every text whose letters and digits all pass a test: `settles_low` for snake and kebab, `settles_up` for the shouty cases, `settles_title` for title and train |
| `upper_camel_twice` and `lower_camel_twice` in [`Camel.antt`](heck/specs/Lemmas/Camel.antt) | For every text that passes `settles_title`, so for every ASCII text: converting twice gives the same as once if and only if each capital of the result after its first character starts a word there |

**No call panics, and each one ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` block.
- No crate calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the lists of letters, and of what each becomes, those of Unicode? | They have what Rust 1.97's `char` says of each character, and were [compared with three other programs](README.md#the-lists-are-data) |
| Does it behave as the Rust crate does? | The same results for 90,132 texts, and for every character beside several others. The contracts say nothing of the crate |
| Does a text with a character that fails its test always change the second time? | No. For each such character, the Rust crate changes one of seven short texts with it. The oracle checks that |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of a word**, in [`heck/specs/Words.antt`](heck/specs/Words.antt). No standard has one, so it was
  written from the Rust crate's code.
- **The lists** in [`heck/specs/Tables.antt`](heck/specs/Tables.antt). If a range there is wrong, the proof is of the
  wrong thing.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library, such as
  the ones for the characters of a `str`.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
