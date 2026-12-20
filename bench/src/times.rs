// Copyright 2026 The heck-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the conversions. This file also compiles against the Rust crate `heck`, with which it compares: see README.md.

use heck::{AsSnakeCase, ToLowerCamelCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase, ToUpperCamelCase};
use std::hint::black_box;
use std::time::Instant;

const ROUNDS: u64 = 20000;

// The best of 9 runs.
fn time(name: &str, rounds: u64, work: impl Fn() -> usize) {
    let mut best = u64::MAX;
    for _ in 0..9 {
        let mut sum = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            sum += work();
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        if nanos < best {
            best = nanos;
        }
    }
    let tenths = best * 10 / rounds;
    println!("{:<48} {:>7}.{} ns", name, tenths / 10, tenths % 10);
}

const SENTENCE: &str = "We carry a new world here, in our hearts.";
const GREEK: &str = "Καλημέρα Κόσμε, ΤΙ ΚΑΝΕΙΣ ΣΗΜΕΡΑ";
const CHINESE: &str = "我们 心中 怀着 一个 新世界";

// Fields of a structure, as a code generator meets them.
const FIELDS: [&str; 16] = [
    "id",
    "name",
    "created_at",
    "isActive",
    "XMLHttpRequest",
    "user_agent_string",
    "maxRetryCount",
    "HTTPServer2Config",
    "base64_encoded",
    "Content-Type",
    "lastModifiedBy",
    "SHOUTY_SNAKE_CASE",
    "x",
    "OAuthTokenExpiresIn",
    "first name",
    "utf8",
];

pub fn all() {
    time("snake, hello", ROUNDS, || black_box("hello").to_snake_case().len());
    time("snake, XMLHttpRequest", ROUNDS, || black_box("XMLHttpRequest").to_snake_case().len());
    time("upper camel, user_agent_string", ROUNDS, || black_box("user_agent_string").to_upper_camel_case().len());
    time("lower camel, user_agent_string", ROUNDS, || black_box("user_agent_string").to_lower_camel_case().len());
    time("shouty snake, maxRetryCount", ROUNDS, || black_box("maxRetryCount").to_shouty_snake_case().len());
    time("title, a sentence of 41 bytes", ROUNDS, || black_box(SENTENCE).to_title_case().len());
    time("snake through format!, XMLHttpRequest", ROUNDS, || {
        format!("{}", AsSnakeCase(black_box("XMLHttpRequest"))).len()
    });
    time("snake, 32 characters of Greek", ROUNDS, || black_box(GREEK).to_snake_case().len());
    time("shouty snake, 32 characters of Greek", ROUNDS, || black_box(GREEK).to_shouty_snake_case().len());
    time("snake, 15 characters of Chinese", ROUNDS, || black_box(CHINESE).to_snake_case().len());
    time("snake, 16 names of fields", ROUNDS / 4, || {
        let mut sum = 0;
        for field in black_box(&FIELDS) {
            sum += field.to_snake_case().len();
        }
        sum
    });
}
