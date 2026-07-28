//! Line processing engine for the `cut` utility.
//!
//! Reads input line-by-line, applies field or character extraction according
//! to [`CutOptions`], and writes the results to the provided output stream.
//!
//! # Field Extraction
//!
//! When operating in field mode (`-f`), each line is split by the configured
//! delimiter. Only the fields whose 1-based indices fall within the requested
//! ranges are included in the output, re-joined by the delimiter.
//!
//! # Character Extraction
//!
//! When operating in character mode (`-c`), the line is treated as a sequence
//! of `char` values. Only the characters at the requested 1-based positions
//! are emitted.

use std::io::{self, BufRead, Write};

use crate::args::{CutMode, CutOptions};

/// Processes all lines from `input`, applies the cut operation described by
/// `opts`, and writes the results to `output`.
///
/// Each line is processed independently. When `suppress_non_delimited` is
/// enabled and a line lacks the delimiter, it is silently skipped.
///
/// # Errors
///
/// Returns an I/O error if reading from `input` or writing to `output` fails.
pub fn process<R: BufRead, W: Write>(
    input: R,
    mut output: W,
    opts: &CutOptions,
) -> io::Result<()> {
    for line_result in input.lines() {
        let line = line_result?;
        let result = match opts.mode {
            CutMode::Fields => extract_fields(&line, opts),
            CutMode::Characters => extract_characters(&line, opts),
        };

        if !result.is_empty() || !opts.suppress_non_delimited {
            writeln!(output, "{}", result)?;
        }
    }

    Ok(())
}

/// Splits `line` into substrings separated by `delimiter`.
///
/// This is a thin wrapper around [`str::split`] that returns owned `&str`
/// slices for easier downstream indexing.
fn split_by_delimiter(line: &str, delimiter: char) -> Vec<&str> {
    if delimiter == '\t' {
        line.split('\t').collect()
    } else {
        line.split(delimiter).collect()
    }
}

/// Extracts the fields from `line` whose 1-based indices fall within the
/// ranges specified in `opts`.
///
/// Fields are re-joined using the delimiter. If `suppress_non_delimited` is
/// enabled and `line` does not contain the delimiter, an empty string is
/// returned.
fn extract_fields(line: &str, opts: &CutOptions) -> String {
    let has_delimiter = line.contains(opts.delimiter);

    if !has_delimiter && opts.suppress_non_delimited {
        return String::new();
    }

    let fields = split_by_delimiter(line, opts.delimiter);
    let mut result = String::new();
    let mut first = true;

    for &(start, end) in &opts.ranges {
        let mut i = start;
        loop {
            if end != -1 && i > end {
                break;
            }
            let idx = (i - 1) as usize;
            if idx < fields.len() {
                if !first {
                    result.push(opts.delimiter);
                }
                result.push_str(fields[idx]);
                first = false;
            } else if end == -1 {
                break;
            }
            i += 1;
        }
    }

    result
}

/// Extracts the characters from `line` whose 1-based positions fall within
/// the ranges specified in `opts`.
///
/// Character positions are 1-based Unicode scalar values, not byte offsets.
fn extract_characters(line: &str, opts: &CutOptions) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut result = String::new();

    for &(start, end) in &opts.ranges {
        let mut i = start;
        loop {
            if end != -1 && i > end {
                break;
            }
            let idx = (i - 1) as usize;
            if idx < chars.len() {
                result.push(chars[idx]);
            } else if end == -1 {
                break;
            }
            i += 1;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::CutMode;

    fn opts_fields(ranges: Vec<(i32, i32)>, delim: char) -> CutOptions {
        CutOptions {
            mode: CutMode::Fields,
            delimiter: delim,
            ranges,
            suppress_non_delimited: false,
        }
    }

    fn opts_chars(ranges: Vec<(i32, i32)>) -> CutOptions {
        CutOptions {
            mode: CutMode::Characters,
            delimiter: '\t',
            ranges,
            suppress_non_delimited: false,
        }
    }

    #[test]
    fn test_extract_fields_basic() {
        let opts = opts_fields(vec![(1, 1), (3, 3)], '\t');
        assert_eq!(extract_fields("one\ttwo\tthree", &opts), "one\tthree");
    }

    #[test]
    fn test_extract_fields_custom_delim() {
        let opts = opts_fields(vec![(2, 2), (4, 4)], ':');
        assert_eq!(extract_fields("a:b:c:d", &opts), "b:d");
    }

    #[test]
    fn test_extract_fields_range() {
        let opts = opts_fields(vec![(2, -1)], '\t');
        assert_eq!(extract_fields("one\ttwo\tthree", &opts), "two\tthree");
    }

    #[test]
    fn test_extract_characters() {
        let opts = opts_chars(vec![(1, 5)]);
        assert_eq!(extract_characters("hello world", &opts), "hello");
    }

    #[test]
    fn test_extract_characters_open_end() {
        let opts = opts_chars(vec![(7, -1)]);
        assert_eq!(extract_characters("hello world", &opts), "world");
    }

    #[test]
    fn test_suppress_non_delimited() {
        let mut opts = opts_fields(vec![(1, 1)], ',');
        opts.suppress_non_delimited = true;
        assert_eq!(extract_fields("a,b,c", &opts), "a");
        assert_eq!(extract_fields("no-delimiter", &opts), "");
    }

    #[test]
    fn test_extract_multiple_ranges() {
        let opts = opts_chars(vec![(1, 2), (5, 6)]);
        assert_eq!(extract_characters("abcdef", &opts), "abef");
    }
}
