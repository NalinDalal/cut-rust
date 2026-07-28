//! Command-line argument parsing for the `cut` utility.
//!
//! This module handles parsing CLI arguments into a [`CutOptions`] struct
//! that drives the processor. It supports the same flags as the POSIX `cut`
//! command: `-f`, `-c`, `-d`, `-s`, and `--help`.
//!
//! # Range Syntax
//!
//! Lists are comma-separated numbers or ranges:
//! - `N` — single 1-based index (e.g. `3`)
//! - `N-M` — inclusive range from N to M (e.g. `1-5`)
//! - `N-` — open-ended range from N to end of line (e.g. `3-`)
//! - `-M` — range from start of line to M (e.g. `-5`)

use std::fmt;

/// Determines whether `cut` extracts fields or characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutMode {
    /// Extract fields split by the delimiter (default: tab).
    Fields,
    /// Extract individual characters (1-based byte offsets).
    Characters,
}

/// Parsed command-line options for the `cut` command.
#[derive(Debug, Clone)]
pub struct CutOptions {
    /// Whether to extract fields or characters.
    pub mode: CutMode,
    /// Field delimiter character (default: `\t`).
    pub delimiter: char,
    /// 1-based index ranges to extract. A sentinel value of `-1` for the end
    /// component means "to the end of the line".
    pub ranges: Vec<(i32, i32)>,
    /// When `true`, lines that do not contain the delimiter are silently
    /// omitted from output.
    pub suppress_non_delimited: bool,
}

impl Default for CutOptions {
    fn default() -> Self {
        Self {
            mode: CutMode::Fields,
            delimiter: '\t',
            ranges: Vec::new(),
            suppress_non_delimited: false,
        }
    }
}

/// Errors that can occur while parsing command-line arguments.
#[derive(Debug)]
pub enum ParseError {
    /// Neither `-f` nor `-c` was provided.
    MissingMode,
    /// Both `-f` and `-c` were specified on the same invocation.
    ConflictingModes(String),
    /// A flag that expects a value was not followed by one.
    OptionRequiresArgument(String),
    /// The delimiter argument was an empty string.
    EmptyDelimiter,
    /// The delimiter argument contained more than one character.
    DelimiterTooLong,
    /// The field/character specification string was malformed.
    InvalidSpec(String),
    /// An individual range within a specification was invalid.
    InvalidRange(String),
    /// An unrecognized CLI option was encountered.
    InvalidOption(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingMode => write!(f, "you must specify one of -f or -c"),
            ParseError::ConflictingModes(msg) => write!(f, "{}", msg),
            ParseError::OptionRequiresArgument(opt) => {
                write!(f, "option requires an argument -- '{}'", opt)
            }
            ParseError::EmptyDelimiter => write!(f, "delimiter cannot be empty"),
            ParseError::DelimiterTooLong => write!(f, "delimiter must be a single character"),
            ParseError::InvalidSpec(s) => write!(f, "invalid specification: '{}'", s),
            ParseError::InvalidRange(s) => write!(f, "invalid range: '{}'", s),
            ParseError::InvalidOption(opt) => write!(f, "invalid option -- '{}'", opt),
        }
    }
}

/// Parses a vector of command-line arguments into options and file paths.
///
/// Returns the parsed [`CutOptions`] and a list of file paths to process.
/// If no file paths are given, the caller should read from standard input.
///
/// # Errors
///
/// Returns a [`ParseError`] if the arguments are invalid or incomplete.
pub fn parse_args(args: Vec<String>) -> Result<(CutOptions, Vec<String>), ParseError> {
    let mut opts = CutOptions::default();
    let mut mode_set = false;
    let mut files = Vec::new();
    let mut i = 1;

    while i < args.len() {
        let arg = &args[i];

        if arg == "-d" || arg == "--delimiter" {
            if i + 1 >= args.len() {
                return Err(ParseError::OptionRequiresArgument('d'.to_string()));
            }
            i += 1;
            let delim_arg = &args[i];
            if delim_arg.is_empty() {
                return Err(ParseError::EmptyDelimiter);
            }
            if delim_arg.len() == 1 {
                opts.delimiter = delim_arg.chars().next().unwrap();
            } else if delim_arg == "\\t" {
                opts.delimiter = '\t';
            } else if delim_arg == "\\n" {
                opts.delimiter = '\n';
            } else if delim_arg == "\\0" {
                opts.delimiter = '\0';
            } else {
                return Err(ParseError::DelimiterTooLong);
            }
        } else if arg == "-f" || arg == "--fields" {
            if mode_set && opts.mode != CutMode::Fields {
                return Err(ParseError::ConflictingModes(
                    "cannot specify both -f and -c".to_string(),
                ));
            }
            opts.mode = CutMode::Fields;
            mode_set = true;
            if i + 1 >= args.len() {
                return Err(ParseError::OptionRequiresArgument('f'.to_string()));
            }
            i += 1;
            opts.ranges = parse_spec(&args[i], "field")?;
        } else if arg == "-c" || arg == "--characters" {
            if mode_set && opts.mode != CutMode::Characters {
                return Err(ParseError::ConflictingModes(
                    "cannot specify both -f and -c".to_string(),
                ));
            }
            opts.mode = CutMode::Characters;
            mode_set = true;
            if i + 1 >= args.len() {
                return Err(ParseError::OptionRequiresArgument('c'.to_string()));
            }
            i += 1;
            opts.ranges = parse_spec(&args[i], "byte")?;
        } else if arg == "-s" || arg == "--only-delimited" {
            opts.suppress_non_delimited = true;
        } else if arg == "--help" {
            print_usage();
            std::process::exit(0);
        } else if arg.starts_with('-') && arg.len() > 1 {
            return Err(ParseError::InvalidOption(arg[1..2].to_string()));
        } else {
            // Remaining args are file paths
            files.push(arg.clone());
            i += 1;
            while i < args.len() {
                files.push(args[i].clone());
                i += 1;
            }
            break;
        }

        i += 1;
    }

    if !mode_set {
        return Err(ParseError::MissingMode);
    }

    Ok((opts, files))
}

/// Parses a comma-separated specification string (e.g. `"1,3-5,-2"`) into a
/// list of 1-based index ranges.
///
/// Each range is represented as `(start, end)` where `end == -1` means
/// "extend to the end of the line".
fn parse_spec(spec: &str, _kind: &str) -> Result<Vec<(i32, i32)>, ParseError> {
    if spec.is_empty() || spec.starts_with(',') || spec.ends_with(',') {
        return Err(ParseError::InvalidSpec(spec.to_string()));
    }

    let mut ranges = Vec::new();

    for token in spec.split(',') {
        if token.is_empty() {
            return Err(ParseError::InvalidSpec(spec.to_string()));
        }
        let range = parse_range(token)?;
        ranges.push(range);
    }

    if ranges.is_empty() {
        return Err(ParseError::InvalidSpec(spec.to_string()));
    }

    Ok(ranges)
}

/// Parses a single range token such as `"3"`, `"1-5"`, `"3-"`, or `"-5"`.
///
/// Returns `(start, end)` with 1-based indexing. A sentinel value of `-1`
/// for `end` indicates an open-ended range that extends to the end of the
/// line.
fn parse_range(range_str: &str) -> Result<(i32, i32), ParseError> {
    if range_str.is_empty() {
        return Err(ParseError::InvalidRange(range_str.to_string()));
    }

    let parts: Vec<&str> = range_str.splitn(2, '-').collect();

    if parts.len() == 1 {
        // Single number like "3"
        let num: i32 = parts[0]
            .parse()
            .map_err(|_| ParseError::InvalidRange(range_str.to_string()))?;
        if num < 1 {
            return Err(ParseError::InvalidRange(range_str.to_string()));
        }
        Ok((num, num))
    } else {
        // Range like "1-5", "3-", "-5"
        let start_str = parts[0];
        let end_str = parts[1];

        let start = if start_str.is_empty() {
            1
        } else {
            start_str
                .parse::<i32>()
                .map_err(|_| ParseError::InvalidRange(range_str.to_string()))?
        };

        let end = if end_str.is_empty() {
            -1
        } else {
            end_str
                .parse::<i32>()
                .map_err(|_| ParseError::InvalidRange(range_str.to_string()))?
        };

        if start < 1 || (end != -1 && end < start) {
            return Err(ParseError::InvalidRange(range_str.to_string()));
        }

        Ok((start, end))
    }
}

/// Prints usage information to stderr and exits.
fn print_usage() {
    eprintln!(
        "Usage: cut -f LIST [-d DELIM] [-s] [FILE...]
       cut -c LIST [-s] [FILE...]

Print selected parts of lines from each FILE to standard output.

Options:
  -f, --fields=LIST      select only these fields
  -c, --characters=LIST  select only these characters
  -d, --delimiter=DELIM  use DELIM instead of TAB as field delimiter
  -s, --only-delimited   do not print lines not containing delimiters
      --help             display this help and exit

LIST is comma-separated numbers or ranges. Ranges are N-M (from N to M),
N- (from N to end), or -M (from start to M).

Examples:
  cut -f 1,3          print fields 1 and 3
  cut -f 2-           print from field 2 to end
  cut -c 1-5          print characters 1 through 5
  cut -d : -f 3 file  print field 3 using : as delimiter"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_range_single() {
        assert_eq!(parse_range("3").unwrap(), (3, 3));
    }

    #[test]
    fn test_parse_range_bounded() {
        assert_eq!(parse_range("1-5").unwrap(), (1, 5));
    }

    #[test]
    fn test_parse_range_open_end() {
        assert_eq!(parse_range("3-").unwrap(), (3, -1));
    }

    #[test]
    fn test_parse_range_open_start() {
        assert_eq!(parse_range("-5").unwrap(), (1, 5));
    }

    #[test]
    fn test_parse_spec() {
        assert_eq!(parse_spec("1,3", "field").unwrap(), vec![(1, 1), (3, 3)]);
    }

    #[test]
    fn test_parse_spec_ranges() {
        assert_eq!(
            parse_spec("1-3,5", "field").unwrap(),
            vec![(1, 3), (5, 5)]
        );
    }

    #[test]
    fn test_parse_spec_invalid_empty() {
        assert!(parse_spec("", "field").is_err());
    }

    #[test]
    fn test_parse_spec_invalid_trailing_comma() {
        assert!(parse_spec("1,3,", "field").is_err());
    }
}
