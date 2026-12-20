// Copyright 2026 The heck-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Compares the answers of this crate with those in the file named on the command line, which tests/oracle wrote.
//
// A case is a text in a line of its own, and then three lines with the answers of the Rust crate. Or it is a line that
// starts with a tab, with the number of a block of 256 characters and the checksum of their answers.

mod answers;

use std::process::exit;

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            exit(2);
        }
    };
    let data = match std::fs::read_to_string(path.as_str()) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            exit(2);
        }
    };
    let (mut passed, mut failed) = (0, 0);
    let mut lines = data.as_str().split('\n');
    while let Some(line) = lines.next() {
        let good = if line.starts_with("\t") {
            let mut parts = line.split('\t').skip(1);
            let number = parts.next().unwrap().parse::<u32>().unwrap();
            let sum = parts.next().unwrap().parse::<u64>().unwrap();
            answers::block(number) == sum
        } else {
            let Some(conversions) = lines.next() else {
                break;
            };
            let shown = format!("{}\n{}", lines.next().unwrap(), lines.next().unwrap());
            answers::conversions(line) == conversions && answers::shown(line) == shown
        };
        if good {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("wrong: {}", line);
            }
        }
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if passed == 0 || failed > 0 {
        exit(1);
    }
}
