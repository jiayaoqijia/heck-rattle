---
name: heck-rattle
description: "Use heck-rattle, case conversions with a proof, for Rattle: snake_case, kebab-case, SHOUTY_SNAKE_CASE, SHOUTY-KEBAB-CASE, Title Case, Train-Case, UpperCamelCase and lowerCamelCase, as the Rust crate `heck` gives them. Use when Rattle code (.rt files) turns names from one style into another, such as in a code generator or for JSON fields, when porting Rust code that uses the `heck` crate, or when a proof needs to know what a converted name is."
license: GPL-3.0-only
---

# heck-rattle

Splits a text into words, puts each in a case, and joins them. It works for all of Unicode. The contracts are proved,
so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `heck-rattle`. If there is none, clone `https://github.com/jiayaoqijia/heck-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "heck_rattle")
   local_path_override(module_name = "heck_rattle", path = "../heck-rattle")
   ```

3. Add `"@heck_rattle//heck"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and proofs. Copy from it, since every build of the library
checks it.

## Call it

```rattle
use heck::{
    AsSnakeCase, ToKebabCase, ToLowerCamelCase, ToShoutyKebabCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase,
    ToTrainCase, ToUpperCamelCase,
};

assert!("XMLHttpRequest".to_snake_case() == "xml_http_request");
assert!("XMLHttpRequest".to_kebab_case() == "xml-http-request");
assert!("XMLHttpRequest".to_shouty_snake_case() == "XML_HTTP_REQUEST");
assert!("XMLHttpRequest".to_shouty_kebab_case() == "XML-HTTP-REQUEST");
assert!("XMLHttpRequest".to_title_case() == "Xml Http Request");
assert!("XMLHttpRequest".to_train_case() == "Xml-Http-Request");
assert!("xml_http_request".to_upper_camel_case() == "XmlHttpRequest");
assert!("xml_http_request".to_lower_camel_case() == "xmlHttpRequest");
println!("{}", AsSnakeCase("XMLHttpRequest"));
```

- **Import the trait of each method**, as in Rust. Each gives a new `String`.
- **`AsSnakeCase(text)`** and its seven relatives are for `{}`. They take a `&str`, a `String` or a `&String`.
- **Digits belong to the word before them**: `base64Encoded` gives `base64_encoded`, and `1Ba` stays one word.
- **Everything else separates words** and is dropped, also at the start and the end. So `_id` and `id` both give `id`.
  Don't use this where `_` in front matters, or where two names must stay different.
- **The result may be empty**, or no valid name: `"--"` gives `""`, and `"2d"` gives `"2d"`.
- **A second conversion may change the result.** For ASCII, snake, kebab, shouty, title and train case are stable. The
  camel cases aren't: `"a b"` gives `"AB"`, and that gives `"Ab"`.

## Prove with it

`Rattle.heck.specs` has the definitions. They are about lists of characters, and `on_bytes` turns one into a function on
the bytes that a contract sees.

| After | The fact is |
|:--|:--|
| `name.to_snake_case()` for a `name: &str` | `known.to_snake_case.ensures.value : result ≡ on_bytes snake_case name.now` |
| The other seven | The same, with `kebab_case`, `shouty_snake_case`, `shouty_kebab_case`, `title_case`, `train_case`, `upper_camel_case` or `lower_camel_case` |

`characters_of`, from `Rattle.core.specs.Text.Characters`, gives the characters of the bytes. The laws are in
`Rattle.heck.specs.Lemmas`:

| Lemma | Says |
|:--|:--|
| `Twice.snake_ascii text small` | `snake_case (snake_case text) ≡ snake_case text`, if `is_ascii text`. `kebab_ascii`, `shouty_snake_ascii`, `shouty_kebab_ascii`, `title_ascii` and `train_ascii` are alike |
| `Twice.snake_twice text fine` | The same for other texts. `fine` is `settled settles_low text ≡ true`, which computes for a given text |
| `Twice.bytes_twice` | Brings such a law to the bytes |
| `Camel.upper_camel_ascii text small` | When a second conversion changes nothing, as an `↔` |
| `Words.words_have_all text` | `joined [] (words text) ≡ without_separators text`: no letter or digit is lost |
| `Words.words_joined s all` | `words (joined [ s ] all) ≡ all`, if `s` is a separator and each member of `all` is one word |
| `Scalars.writes_utf8` | The result is valid UTF-8 |

[`example/src/main.rt`](../../example/src/main.rt) writes a list of names in snake case and proves its text. Its `twice`
proves that a second conversion of an ASCII name changes nothing.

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
