<div align="center">

# cut-rust

**A fast, zero-dependency Rust implementation of the POSIX `cut` command.**

[![Rust](https://img.shields.io/badge/Rust-1.70+-orange?logo=rust)](https://www.rust-lang.org)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Tests](https://img.shields.io/badge/tests-passing-brightgreen)](#testing)

Extract selected fields or characters from text — exactly like `cut`, but written in safe, idiomatic Rust.

</div>

---

## Quick Start

```bash
cargo build --release
./target/release/cut-rust --help
```

## Usage

```text
cut-rust -f LIST [-d DELIM] [-s] [FILE...]
cut-rust -c LIST [-s] [FILE...]
```

### Options

| Flag | Long | Description |
|------|------|-------------|
| `-f` | `--fields` | Select only these fields |
| `-c` | `--characters` | Select only these characters |
| `-d` | `--delimiter` | Use DELIM instead of TAB as field delimiter |
| `-s` | `--only-delimited` | Do not print lines not containing delimiters |
| | `--help` | Display help and exit |

### Range Syntax

`LIST` is a comma-separated sequence of numbers or ranges:

| Syntax | Meaning | Example |
|--------|---------|---------|
| `N` | Single 1-based index | `3` |
| `N-M` | Inclusive range | `1-5` |
| `N-` | From N to end of line | `3-` |
| `-M` | From start of line to M | `-5` |

## Examples

```bash
# Extract fields 1 and 3 (tab-delimited)
echo -e "one\ttwo\tthree" | cut-rust -f 1,3
# one	three

# Extract with custom delimiter
echo "a:b:c:d" | cut-rust -d : -f 2,4
# b:d

# Extract characters 1–5
echo "hello world" | cut-rust -c 1-5
# hello

# From file
cut-rust -f 1,3 data.txt

# Suppress lines without delimiter
echo -e "a,b,c\nd" | cut-rust -d , -f 1 -s
# a
```

## Testing

```bash
cargo test
```

15 unit tests covering argument parsing, range parsing, field extraction, character extraction, and delimiter suppression.

## Project Structure

```text
src/
├── main.rs        # Entry point — CLI and I/O orchestration
├── args.rs        # Argument parsing and range/spec validation
└── processor.rs   # Field & character extraction engine
```

## Contributing

Contributions are welcome. Please open an issue or submit a pull request.

## License

Licensed under the GNU General Public License v3.0 — see the [LICENSE](LICENSE) file for details.
