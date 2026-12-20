<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">heck-rattle</h1>

<p align="center">
  <strong>snake_case, CamelCase and six more, proved correct</strong> <br /> The Rust crate <a
  href="https://github.com/withoutboats/heck"><code>heck</code></a>, rewritten in <a
  href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen"
  alt="proofs: machine-checked" /></a> <img src="https://img.shields.io/badge/unsafe-none-brightgreen"
  alt="unsafe: none" /> <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img
  src="https://img.shields.io/badge/tested%20against%20heck%200.5.0-90%2C132%20texts%20and%20every%20character-blue"
  alt="tested against heck 0.5.0: 90,132 texts and every character" /></a> <a href="#security"><img
  src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img
  src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496"
  /></a> <a href="https://github.com/withoutboats/heck"><img
  src="https://img.shields.io/badge/port%20of-heck-dea584?logo=rust&amp;logoColor=white" alt="port of: heck" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform:
  x86-64 Linux" /> <a href="#use-it-with-an-ai-model"><img
  src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included"
  /></a> <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white"
  alt="license: GPL-3.0" /></a>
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

Code generators turn `XMLHttpRequest` into `xml_http_request`, and back into `XmlHttpRequest`. The hard part is where a
word starts: the `H` starts one because a lowercase letter follows it, and the `M` before it doesn't. Here a short
definition says where words start and how each is written, and a proof shows that the code gives exactly that, for every
text of Unicode.

```rust
use heck::{AsKebabCase, ToLowerCamelCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase};

assert!("XMLHttpRequest".to_snake_case() == "xml_http_request");
assert!("user-agent string".to_lower_camel_case() == "userAgentString");
assert!("maxRetryCount".to_shouty_snake_case() == "MAX_RETRY_COUNT");
assert!("ΟΔΟΣ ΑΘΗΝΩΝ".to_title_case() == "Οδος Αθηνων");
assert!(format!("{}", AsKebabCase("ContentType")) == "content-type");
```

| Claim | Basis |
|:--|:--|
| Each conversion gives the text split into words, each word in its case, and the words joined | **Proved**, for every valid text |
| No letter or digit is lost, added or moved by the split | **Proved**, for every text |
| The result is valid UTF-8 | **Proved**, for every valid text |
| In six of the eight cases, converting twice gives the same as once | **Proved** for every ASCII text, and for every other text without some rare letters. [Where it fails](#where-a-second-conversion-changes-the-result) is listed |
| In upper and lower camel case, that isn't so even for ASCII | **Proved**: when exactly it is so |
| Which characters are letters, and the other case of each | **Data** of Unicode 17.0.0, as Rust 1.97 has it. [Nothing can prove it](#the-lists-are-data) |
| The same results as the Rust crate for 90,132 texts, and for every character beside several others | **Tested** |
| From 25% to 39% of the Rust crate's time in eleven [benchmarks](#benchmarks) | **Measured**, on one machine |

**Related work.** Rattle's standard library has `to_lowercase` and `is_alphanumeric` for `char`, with contracts that
speak of ASCII only. [rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
compiles Rust crates as they are, and reports that `heck` 0.5.0 doesn't compile there, because its methods return
`Self::Owned` for an unsized `Self`. Two projects have conversions of their own for ASCII names, for use inside them:
[ravel](https://github.com/KiwiPopLLC/ravel/blob/2ca66b61ac3d2875e803168acdc976e346042560/src/fields.rt) for the names
of JSON fields, and [rattle-libs](https://github.com/johnpyp/rattle-libs/blob/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/protobuf/codegen/src/names.rt)
for generated code, with [another one](https://github.com/johnpyp/rattle-libs/blob/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/cli/src/spec.rt)
for command-line options. These functions have no contracts.

## Features

- **All eight cases** of the Rust crate, with its names: a trait and a wrapper for `{}` for each, and the second names
  such as `to_pascal_case` and `to_snek_case`.
- **All of Unicode**, also where a letter becomes several, as `ß` becomes `SS`, and with the Greek final sigma.
- **One pass.** The code looks at each character once, and writes it at once.
- **Every call ends**, and none panics.
- **No `unsafe`**, and no dependency besides Rattle's standard library.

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
git clone https://github.com/jiayaoqijia/heck-rattle.git
cd heck-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt
```

The oracle needs Rust 1.97, whose `char` follows the same version of Unicode. It stops if that is another one. The first
build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This library's own
proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "heck_rattle")
local_path_override(module_name = "heck_rattle", path = "../heck-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@heck_rattle//heck",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The definition is short. This is
where words start, from [`heck/specs/Words.antt`](heck/specs/Words.antt):

```
-- `last` is the kind of the last letter that has a case before it in the run:
--   - if that is lowercase, a word starts: hello|World, abc123|Def
--   - if it is uppercase too, a word starts if a lowercase letter follows: XML|Http, but not XMLH
starts_word last c rest = is_upper (kind c) && (is_lower last || (is_upper last && is_lower (kind_of_first rest)))

-- `word` has the characters of the current word so far.
split word last [] = ended word []
split word last (c ∷ rest) =
    cond (is_separator (kind c)) (ended word (split [] Kind.Uncased rest))
      (cond (starts_word last c rest) (ended word (split [ c ] (kind c) rest))
        (split (word ++ [ c ]) (last_cased last (kind c)) rest))
```

and these are two of the eight conversions, from [`heck/specs/Lib.antt`](heck/specs/Lib.antt):

```
snake_case text = joined [ 0x5F ] (map lowered (words_of text))
upper_camel_case text = joined [] (map capitalized (words_of text))
```

[`Examples.antt`](heck/specs/Lemmas/Examples.antt) has known texts, which AnTT computes from the definition. The code
looks different, since it has no list of words: it decides at each character, and writes it.

```mermaid
flowchart LR
    src["<b>heck/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>heck/specs</b><br/>what a word is, and each case"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>heck/proofs</b><br/>answers to the goals"] --> antt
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
| `to_snake_case` and `to_snek_case` | The result is `snake_case` of the text |
| `to_kebab_case` | It is `kebab_case` of the text |
| `to_shouty_snake_case` and `TO_SHOUTY_SNEK_CASE` | It is `shouty_snake_case` of the text |
| `to_shouty_kebab_case` | It is `shouty_kebab_case` of the text |
| `to_title_case` | It is `title_case` of the text |
| `to_train_case` | It is `train_case` of the text |
| `to_upper_camel_case` and `to_pascal_case` | It is `upper_camel_case` of the text |
| `to_lower_camel_case` | It is `lower_camel_case` of the text |
| `{}` of `AsSnakeCase` and the others | It writes the same text |

A reader shouldn't have to trust the definition alone. So these laws about it are proved too:

| Law | Says |
|:--|:--|
| `words_have_all` | The words, one after the other, are the letters and digits of the text. None is lost, added or moved |
| `words_joined` | Words that are joined with a separator are found again |
| `writes_utf8` | The result is valid UTF-8 |
| `snake_ascii` and five others | For every ASCII text, converting twice gives the same as once, in all but the camel cases |
| `snake_twice` and five others | The same for every text whose letters and digits pass a test, which the next section explains |
| `upper_camel_ascii`, `lower_camel_ascii` | For every ASCII text, converting twice gives the same as once if and only if each capital of the result after the first character starts a word there |

[`example`](example) uses `snake_ascii`. Its function converts a name twice, and its contract says that once is enough.

### Where a second conversion changes the result

| Case | Text | Once | Twice | Letters and digits that can do this |
|:--|:--|:--|:--|:--|
| snake, kebab | `Aℂ` | `aℂ` | `a_ℂ` | 550: `İ`, and 549 capitals that have no lowercase, such as `ϒ`, `ℂ` and `𝐀` |
| shouty snake, shouty kebab | `ªa` | `ªA` | `ª_A` | 1,072: lowercase letters that have no uppercase, such as `ª` and `ĸ`, and those whose uppercase has a separate mark, such as `ǰ` |
| title, train | `ß` | `SS` | `Ss` | 651: the 550, and 101 with an uppercase of several characters, such as `ß` and `ﬁ` |
| upper camel | `a b` | `AB` | `Ab` | Any, also in ASCII, if a word of the result has no lowercase letter, such as `A`, `B2` or `1` |
| lower camel | `1 a` | `1A` | `1a` | The same |

[`Examples.antt`](heck/specs/Lemmas/Examples.antt) proves these five. There are 149,106 letters and digits. For the
first three rows, the proof covers every text without the characters in the last column, and for each of those the oracle
finds a short text that the Rust crate itself changes a second time.

### The lists are data

> [!IMPORTANT]
> Nothing can prove that the lists of letters are the right ones. If a range in them is wrong, then the proof is of the
> wrong thing, and the code is wrong in the same way.

[`heck/specs/Tables.antt`](heck/specs/Tables.antt) lists the letters and digits, the lowercase ones, the uppercase ones,
and what each becomes. A [script](tools/tables.py) wrote it from the answers of Rust 1.97's `char`, which follows
Unicode 17.0.0 and is what the Rust crate uses. The same script packs the lists into the tables of the code, and the
proof shows that both say the same. This compares the files with fresh answers:

```bash
python3 tools/tables.py tests/vectors/characters.txt --check
```

The lists have not been compared with Unicode's own files, since nothing was downloaded for this port. As a second
opinion, [`tests/second_opinion.py`](tests/second_opinion.py) compares them with the Unicode data of other programs.
None of these has version 17.0:

| Program | Unicode | Compared | Differences |
|:--|:--|--:|--:|
| Node.js 26.15.1 | 18.0 | the 149,106 letters and digits of this crate | 4, and 12,833 more are one there |
| Python 3.12.3 | 15.0.0 | the 286,719 characters that it has assigned | 5 |
| Perl | 15.0.0 | the same | 38 |

No difference is on both sides: where the older data disagree with a list here, the newer ones agree with it, and the
other way around. A letter that is missing here could only hide among the 12,833, if it is newer than version 15.0.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: [`Words.antt`](heck/specs/Words.antt), [`Lib.antt`](heck/specs/Lib.antt) and
  [`Unicode.antt`](heck/specs/Unicode.antt) have 191 lines in all. No standard says what a word is, so they were written
  from the Rust crate's code.
- **[The lists](#the-lists-are-data).**
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,059 | 800 | 2,669 |

Of the code, 597 lines are tables, and of the specification, 513 lines are the lists. The laws are counted as proofs.
The largest parts are the laws about a second conversion, the tables, and the one pass over the text.

## Design

**One pass.** The Rust crate first splits the text at the separators, and then looks for words in each part. Here one
loop reads a character and the one after it. That is enough to decide everything at once:

```mermaid
flowchart TD
    next["a character, the kind of the next one,<br/>and the last case seen in this run"] --> sep{"a letter or a digit?"}
    sep -- "no" --> drop["<b>drop it</b><br/>the run ends"]
    sep -- "yes" --> start{"does a word start here?"}
    start -- "yes" --> first["<b>write the separator,<br/>then the character as a first one</b>"]
    start -- "no" --> rest["<b>write the character<br/>as one of the others</b>"]
    first --> how["uppercase or lowercase,<br/>or ς for a Σ where the word ends"]
    rest --> how
    classDef ask fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class sep,start ask
    class first,rest,drop done
```

Only a `Σ` needs more, since it becomes `ς` at the end of a word and `σ` elsewhere. If a capital follows it, then the
character after that one decides whether a word ends here.

**The cases** differ in four settings: whether the first character, the first one of each other word, and all the rest
are in uppercase, and what stands between two words.

**Tables.** For ASCII, 128 entries say what each character is. For the rest, a bit tells whether a character has a
property, and equal pieces of 512 characters are stored once. The other case comes from a binary search among runs such
as "U+0410 to U+042F, each 32 further on". All tables take about 14 kB.

## API

| Case | Trait and method | For `{}` |
|:--|:--|:--|
| `snake_case` | `ToSnakeCase::to_snake_case`, `ToSnekCase::to_snek_case` | `AsSnakeCase`, `AsSnekCase` |
| `kebab-case` | `ToKebabCase::to_kebab_case` | `AsKebabCase` |
| `SHOUTY_SNAKE_CASE` | `ToShoutySnakeCase::to_shouty_snake_case`, `ToShoutySnekCase::TO_SHOUTY_SNEK_CASE` | `AsShoutySnakeCase`, `AsShoutySnekCase` |
| `SHOUTY-KEBAB-CASE` | `ToShoutyKebabCase::to_shouty_kebab_case` | `AsShoutyKebabCase` |
| `Title Case` | `ToTitleCase::to_title_case` | `AsTitleCase` |
| `Train-Case` | `ToTrainCase::to_train_case` | `AsTrainCase` |
| `UpperCamelCase` | `ToUpperCamelCase::to_upper_camel_case`, `ToPascalCase::to_pascal_case` | `AsUpperCamelCase`, `AsPascalCase` |
| `lowerCamelCase` | `ToLowerCamelCase::to_lower_camel_case` | `AsLowerCamelCase` |

The methods work on a `&str` and on a `String`. The wrappers take anything that is `AsRef<str>`.

### What is missing

- In the Rust crate, the traits are implemented for `str`, take `&self` and return `Self::Owned`. Here they are
  implemented for `&str`, take `self` and return `String`, since an `impl` for the unsized `str` gets no proof in
  Rattle. Calls look the same. A function that is generic over one of the traits needs a change.
- The Rust crate follows the Unicode version of the compiler that builds it. Here it is always 17.0.0.
- The Rust crate works without the standard library and on any processor. This one needs x86-64 with AVX2, as all of
  Rattle.

## Use it with an AI model

[`skills/heck-rattle`](skills/heck-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/heck-rattle
/plugin install heck-rattle@heck-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/heck-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write the fields of this structure as JSON with names in lowerCamelCase, and prove what each name is.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`heck/src`](heck/src) | The code, with its contracts, and the tables |
| [`heck/specs`](heck/specs) | What a word is, what each case is, the lists of letters, and laws for callers |
| [`heck/proofs`](heck/proofs) | The proofs |
| [`example`](example) | A small program with two contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate, and Rust's answers about each character |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays the cases |
| [`tests/second_opinion.py`](tests/second_opinion.py) | Compares the lists with the Unicode data of other programs |
| [`tools/tables.py`](tools/tables.py) | Writes the lists and the tables |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program converts these texts, and compares the results with those of the Rust crate 0.5.0:

| Cases | What is compared |
|--:|:--|
| 90,132 | A text, by the eight methods, the eight wrappers and the six second names |
| 4,352 | Checksums, each over the eight conversions of ten texts with 256 characters, so that every character is in one of them |

The texts are those of the Rust crate's documentation and tests, all short ones over four small alphabets, and random
ones of up to 399 characters. In the checksums, each of the 1,112,064 characters stands alone, beside letters of either
case, and beside sigmas. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `z` has no case in the table for ASCII
- one bit is lost, so that a letter counts as a separator
- the characters from U+0800 to U+09FF have the bits of other characters
- a character behind the end of a table is looked up in it
- `is_lowercase` looks among the uppercase letters
- a letter without case counts as uppercase
- the lowercase of one run of characters is off by one
- one long uppercase lacks its third character
- the last character of each run keeps its case
- in runs with every other character, all change
- the search passes over a key that is equal
- the lowercase of `İ` has another mark than the dot
- `ß` becomes `SSS`
- each ASCII letter that should be uppercase becomes an `X`
- each of several capitals starts a word
- no word starts after a lowercase letter
- a digit makes the code forget the case before it
- the case before a separator still counts after it
- a separator stands before the first word too
- `Σ` becomes `ς` before a separator, but not before a capital that starts a word
- `Σ` becomes `ς` before any capital
- snake case joins with a hyphen
- kebab case starts with a capital
- shouty snake case has only the first letter of a word in uppercase
- shouty kebab case joins with nothing
- title case has a capital in the first word only
- train case joins with a space
- upper camel case starts in lowercase
- lower camel case starts with a capital
- `{}` of `AsTitleCase` joins the words with nothing

Some proofs name the steps of the code, so a build also refuses a harmless change that gives a step another name. No
bug above was refused for that: each log shows a value that differs, an equation that no longer follows, or a goal that
stays open. Twenty-nine of them give a wrong result for some text, and the lookup behind the end of a table would panic.
Two false laws, planted in `heck/specs/Lemmas` in the same way, were refused too.

</details>

## Benchmarks

The lower the better. `Rust` is `heck` 0.5.0, compiled by rustc 1.97 with LTO, and in the last column also with
`-C target-feature=+avx2`, since Rattle always uses AVX2.

| Conversion | This crate | Rust, as it comes | Rust with AVX2 |
|:--|--:|--:|--:|
| `hello` to snake case | **51.5 ns** | 157 ns | 157 ns |
| `XMLHttpRequest` to snake case | **118 ns** | 407 ns | 407 ns |
| `user_agent_string` to upper camel case | **124 ns** | 453 ns | 458 ns |
| `user_agent_string` to lower camel case | **123 ns** | 455 ns | 456 ns |
| `maxRetryCount` to shouty snake case | **114 ns** | 324 ns | 324 ns |
| A sentence of 41 characters to title case | **262 ns** | 1,064 ns | 1,092 ns |
| `XMLHttpRequest` through `format!` and `AsSnakeCase` | **138 ns** | 437 ns | 438 ns |
| 32 characters of Greek to snake case | **790 ns** | 2,915 ns | 2,950 ns |
| The same to shouty snake case | **935 ns** | 3,204 ns | 3,207 ns |
| 15 characters of Chinese to snake case | **362 ns** | 941 ns | 943 ns |
| 16 names of fields to snake case | **1,488 ns** | 5,740 ns | 5,700 ns |

These are the best of 12 runs, with the three programs in turn, on a shared cloud machine (Intel Xeon at 2.2 GHz), so
small differences mean little. This crate is faster in all eleven rows. The Rust crate looks at the case of most
characters several times, and sends each through `write!`, where this one calls `String::push`.

`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why is `ABC123Def` two words and `1Def` one?

A capital starts a word only if a letter with a case stands before it in the same run. In `ABC123Def` that is the `C`,
and the digits don't change it. In `1Def` there is none. The Rust crate's code does this too, although its README says
that a boundary is before every capital that lowercase letters follow.

### Why does converting twice change `AB` into `Ab`?

`a b` has two words, and in upper camel case they give `AB`. But `AB` may also be one word in capitals, and the rule
takes it for that, because no lowercase letter follows the `B`.

### Why does `_private` lose its underscore?

Everything that is neither a letter nor a digit separates words, also at the start. So `_private` and `private` give the
same result, and two names of a program may become one. The Rust crate does the same.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `heck` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //heck:heck.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/heck-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

[RustSec](https://rustsec.org) has no page for the Rust crate, so it lists no advisory for it.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

heck-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface and the definition of a word follow the Rust crate [`heck`](https://github.com/withoutboats/heck), which
is under the MIT and Apache-2.0 licenses. Its authors have no part in this port. The lists of letters are data of
Unicode, under the Unicode License v3. Four files of proofs come from
[unicode-ident-rattle](https://github.com/jiayaoqijia/unicode-ident-rattle). [THIRD_PARTY.md](THIRD_PARTY.md) says what
comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
