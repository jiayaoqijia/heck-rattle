// Copyright 2026 The heck-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes two files into the folder named on the command line:
//!
//! - `cases.txt`, with the answers of the Rust crate `heck` 0.5.0, for `tests/vector_test`
//! - `characters.txt`, with what Rust's `char` says of every character, for `tools/tables.py`
//!
//! It also prints for how many characters a second conversion can change the result of the Rust crate, and checks that
//! they are those that fail the tests in `heck/specs/Lemmas/Settled.antt`.

#[path = "../../vector_test/src/answers.rs"]
mod answers;

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % limit as u64) as usize
    }
}

fn main() {
    let folder = std::env::args().nth(1).expect("name the folder to write to");
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder).unwrap();
    cases(&mut BufWriter::new(File::create(folder.join("cases.txt")).unwrap()));
    characters(&mut BufWriter::new(File::create(folder.join("characters.txt")).unwrap()));
    second_time();
}

fn cases(out: &mut impl Write) {
    let mut text = |text: &str| {
        writeln!(out, "{}\n{}\n{}", text, answers::conversions(text), answers::shown(text)).unwrap();
    };

    // The examples of the crate's documentation and tests
    for example in [
        "We carry a new world here, in our hearts.",
        "CamelCase",
        "This is Human case.",
        "MixedUP CamelCase, with some Spaces",
        "mixed_up_ snake_case with some _spaces",
        "kebab-case",
        "SHOUTY_SNAKE_CASE",
        "snake_case",
        "this-contains_ ALLKinds OfWord_Boundaries",
        "XΣXΣ baﬄe",
        "XMLHttpRequest",
        "FIELD_NAME11",
        "99BOTTLES",
        "FieldNamE11",
        "abc123def456",
        "abc123DEF456",
        "abc123Def456",
        "abc123DEf456",
        "ABC123def456",
        "ABC123DEF456",
        "ABC123Def456",
        "ABC123DEf456",
        "ABC123dEEf456FOO",
        "abcDEF",
        "ABcDE",
    ] {
        text(example);
    }

    // Every short text of a few characters
    for (length, alphabet) in [(7, "aB1_"), (5, "aBΣσ "), (4, "aBßİªǅ."), (4, "ﬁ𝐀ŉbC1")] {
        let alphabet: Vec<char> = alphabet.chars().collect();
        let mut all = vec![String::new()];
        for _ in 0..length {
            for old in &all {
                text(old);
            }
            all = all.iter().flat_map(|old| alphabet.iter().map(move |&c| format!("{old}{c}"))).collect();
        }
        for last in &all {
            text(last);
        }
    }

    // Random texts, of letters in words and of anything
    let mut random = Random(88172645463325252);
    let alphabets: [Vec<char>; 5] = [
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_- .".chars().collect(),
        "aabbccddeeXYZ_ 1".chars().collect(),
        "αβγσςΑΒΓΣΣΣ άΆ΅ΐΰ-aB1".chars().collect(),
        "éÉßŉǰıİǅǄǆªºʰ𝐀𝒃ℂⅠⅰⓐⒶﬁﬃᾳᾼᾴ\u{301}中あア한١٢ \u{200d}'aZ".chars().collect(),
        (' '..=char::MAX).filter(|c| !c.is_control() && !matches!(c, '\u{2028}' | '\u{2029}')).collect(),
    ];
    for round in 0..60000 {
        let alphabet = &alphabets[round % 5];
        let length = random.below(if round % 50 == 0 { 400 } else { 30 });
        text(&(0..length).map(|_| alphabet[random.below(alphabet.len())]).collect::<String>());
    }

    // Every character, 256 at a time
    for number in 0..0x1100 {
        writeln!(out, "\t{}\t{}", number, answers::block(number)).unwrap();
    }
}

fn characters(out: &mut impl Write) {
    assert_eq!(char::UNICODE_VERSION, (17, 0, 0), "tools/tables.py expects Unicode 17.0.0");
    let hex = |it: String| it.chars().map(|c| format!("{:X}", c as u32)).collect::<Vec<_>>().join("+");
    for c in '\0'..=char::MAX {
        let kind = if !c.is_alphanumeric() {
            'S'
        } else if c.is_lowercase() {
            'L'
        } else if c.is_uppercase() {
            'U'
        } else {
            'N'
        };
        let (lower, upper) = (c.to_lowercase().to_string(), c.to_uppercase().to_string());
        writeln!(out, "{:X} {} {} {}", c as u32, kind, hex(lower), hex(upper)).unwrap();
    }
}

fn second_time() {
    use heck::{ToKebabCase, ToShoutyKebabCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase, ToTrainCase};

    let is = |it: &str, c: char| it.chars().eq([c]);
    let stays_low = |c: char| c.is_alphanumeric() && !c.is_uppercase() && is(&c.to_lowercase().to_string(), c);
    let stays_up = |c: char| c.is_alphanumeric() && !c.is_lowercase() && is(&c.to_uppercase().to_string(), c);
    let settles_low = |c: char| c.to_lowercase().all(stays_low);
    let settles_up = |c: char| c.to_uppercase().all(stays_up);
    let settles_title = |c: char| {
        let upper: Vec<char> = c.to_uppercase().collect();
        settles_low(c)
            && is(&upper[0].to_uppercase().to_string(), upper[0])
            && (stays_low(upper[0]) || upper[0].is_uppercase() && settles_low(upper[0]))
            && upper[1..].iter().all(|&c| stays_low(c))
    };
    let checks: [(&str, fn(&str) -> String, &dyn Fn(char) -> bool); 6] = [
        ("snake", |text| text.to_snake_case(), &settles_low),
        ("kebab", |text| text.to_kebab_case(), &settles_low),
        ("shouty snake", |text| text.to_shouty_snake_case(), &settles_up),
        ("shouty kebab", |text| text.to_shouty_kebab_case(), &settles_up),
        ("title", |text| text.to_title_case(), &settles_title),
        ("train", |text| text.to_train_case(), &settles_title),
    ];
    for (name, convert, settles) in checks {
        let mut count = 0;
        for c in ('\0'..=char::MAX).filter(|c| c.is_alphanumeric()) {
            let changes = ["a", "A"].iter().any(|a| {
                [format!("{c}"), format!("{a}{c}"), format!("{c}{a}"), format!("{a}{c}{a}")].iter().any(|text| {
                    let once = convert(text);
                    convert(&once) != once
                })
            });
            assert_eq!(changes, !settles(c), "{name}: {c:?}");
            count += changes as u32;
        }
        println!("{name}: a second conversion changes a short text with any of {count} letters and digits");
    }
}
