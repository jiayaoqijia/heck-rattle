// Copyright 2026 The heck-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The answer to a case. This file compiles against this crate and against the Rust crate `heck`.

use heck::{
    AsKebabCase, AsLowerCamelCase, AsPascalCase, AsShoutyKebabCase, AsShoutySnakeCase, AsShoutySnekCase, AsSnakeCase,
    AsSnekCase, AsTitleCase, AsTrainCase, AsUpperCamelCase, ToKebabCase, ToLowerCamelCase, ToPascalCase,
    ToShoutyKebabCase, ToShoutySnakeCase, ToShoutySnekCase, ToSnakeCase, ToSnekCase, ToTitleCase, ToTrainCase,
    ToUpperCamelCase,
};

/// All eight conversions of the text, with a tab between two.
pub fn conversions(text: &str) -> String {
    let mut all = text.to_snake_case();
    for next in [
        text.to_kebab_case(),
        text.to_shouty_snake_case(),
        text.to_shouty_kebab_case(),
        text.to_title_case(),
        text.to_train_case(),
        text.to_upper_camel_case(),
        text.to_lower_camel_case(),
    ] {
        all.push('\t');
        all.push_str(next.as_str());
    }
    all
}

/// The same through the wrappers, and then the conversions that have a second name.
pub fn shown(text: &str) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n{}\t{}\t{}\t{}\t{}\t{}",
        AsSnakeCase(text),
        AsKebabCase(text),
        AsShoutySnakeCase(text),
        AsShoutyKebabCase(text),
        AsTitleCase(text),
        AsTrainCase(text),
        AsUpperCamelCase(text),
        AsLowerCamelCase(text),
        text.to_snek_case(),
        text.TO_SHOUTY_SNEK_CASE(),
        text.to_pascal_case(),
        AsSnekCase(text),
        AsShoutySnekCase(text),
        AsPascalCase(text),
    )
}

fn mix(sum: &mut u64, text: &str) {
    for &byte in text.as_bytes() {
        *sum = (*sum ^ byte as u64).wrapping_mul(0x100_0000_01b3);
    }
}

/// A checksum (FNV-1a) of what each of 256 characters becomes: alone, beside letters of either case, and beside sigmas.
pub fn block(number: u32) -> u64 {
    let mut sum = 0xcbf2_9ce4_8422_2325;
    for code in number * 256..(number + 1) * 256 {
        let c = match char::from_u32(code) {
            Some(c) => c,
            None => continue,
        };
        let mut text = String::new();
        for around in ["- ", "a- ", "-b ", "a-B ", "AB-c ", "X-Y ", "x-- ", "Σ- ", "aΣ-b ", "-Σ"] {
            for d in around.chars() {
                text.push(if d == '-' { c } else { d });
            }
        }
        mix(&mut sum, conversions(text.as_str()).as_str());
    }
    sum
}
