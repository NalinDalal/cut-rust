//! A Rust implementation of the `cut` command.
//!
//! Extracts selected fields or characters from each line of input and writes
//! them to standard output. Supports custom delimiters, range specifications,
//! and suppression of lines lacking the delimiter.
//!
//! # Usage
//!
//! ```text
//! cut -f LIST [-d DELIM] [-s] [FILE...]
//! cut -c LIST [-s] [FILE...]
//! ```
//!
//! # Examples
//!
//! ```bash
//! # Extract fields 1 and 3 (tab-delimited)
//! echo -e "one\ttwo\tthree" | cut-rust -f 1,3
//!
//! # Extract with custom delimiter
//! echo "a:b:c:d" | cut-rust -d : -f 2,4
//!
//! # Extract characters 1 through 5
//! echo "hello world" | cut-rust -c 1-5
//! ```

mod args;
mod processor;

use std::fs::File;
use std::io::{self, BufReader};
use std::process;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let (opts, files) = match args::parse_args(args) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("cut: {}", e);
            eprintln!("Try 'cut --help' for more information.");
            process::exit(1);
        }
    };

    if files.is_empty() {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin.lock());
        if let Err(e) = processor::process(reader, io::stdout(), &opts) {
            eprintln!("cut: {}", e);
            process::exit(1);
        }
    } else {
        for file_path in &files {
            let file = match File::open(file_path) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("cut: {}: {}", file_path, e);
                    process::exit(1);
                }
            };
            let reader = BufReader::new(file);
            if let Err(e) = processor::process(reader, io::stdout(), &opts) {
                eprintln!("cut: {}", e);
                process::exit(1);
            }
        }
    }
}
