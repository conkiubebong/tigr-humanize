# tigr-humanize

Format byte counts and durations for display.

## Capabilities

Install `tigr-humanize` with `daomai install tigr-humanize` and import `humanize`. There are no external module dependencies. The release declares Windows x64. In the current source, byte counts and durations also pass native tests on Linux x64.

| Task | Public API | Source |
| --- | --- | --- |
| Format byte counts in IEC units such as KiB and MiB | `humanize_bytes_binary` | `humanize.tg` |
| Format byte counts in decimal SI units such as KB and MB | `humanize_bytes_decimal` | `humanize.tg` |
| Render nonnegative whole seconds as compact days, hours, minutes and seconds | `humanize_duration` | `humanize.tg` |
| Format nonnegative values with one decimal digit | `format_one_decimal` | `humanize.tg` |

The functions produce fixed display strings with a decimal point and compact unit suffixes.

## Exact Rust number text (`floatfmt`, v0.2.0)

Import `floatfmt` when output must match a Rust program byte for byte. `format_f64_display(x)` is Rust `format!("{}", x)` for an `f64` (shortest round-trip digits, plain notation, `NaN`, `inf`, `-0`). `format_f32_fixed(x, places)` is `format!("{:.N}", x)` for an `f32` value held in a float (exact binary value rounded to N places, ties to even, N = 0 to 9). Tests compare 32,762 cases with the Rust standard library (`tests/gen_floatfmt` makes the golden files). One known difference: a double whose exact value is a tie at the 17th digit (for example 1341538170625153.25) prints the even neighbour in Tigr `str()` and the upper one in Rust.

Test: `powershell -ExecutionPolicy Bypass -File tests\run_tests.ps1`.

## Install

Run from the consumer project's directory.

```sh
daomai install tigr-humanize
```

You can also pass the ZIP URL from the [latest release](https://github.com/conkiubebong/tigr-humanize/releases/latest) to `daomai install`.

## Import

Save as `app.tg` and run `daomai run app.tg` after installation.

```tigr
from humanize import humanize_bytes_binary, humanize_duration

print(humanize_bytes_binary(1536))
print(humanize_duration(3661))
```

This prints `1.5 KiB` and `1h1m1s`. The distribution `tigr-humanize` exposes `humanize.tg` as `humanize` and has no runtime module dependencies.

## Test

From this repository, check out any dependency repos beside it and run the release-profile test.

```sh
daomai build tests/smoke_test.tg --path . --release -o module-test
./module-test
```

On Windows use `module-test.exe` for the output and executable. The byte-size and duration smoke tests run natively on Windows x64 and Debian WSL x64 from source. Generate the rounding fixture with `python tests/reference_sizes.py SIZES.txt`. Build `tests/format_edges.tg` with the same paths and pass the absolute `SIZES.txt` to the executable.

## Metadata and license

[update.json](update.json) records the release ZIP, SHA-256, public imports and dependencies.

[LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT)
## API reference

Import each function with `from humanize import <name>`.

| Public API | Behavior |
| --- | --- |
| `humanize_bytes_binary(n: int) -> str` | Format a byte count in IEC units. Counts below 1024 use whole bytes, and larger counts round to one decimal place using exact integer arithmetic. |
| `humanize_bytes_decimal(n: int) -> str` | Format a byte count in SI units using the same convention with a threshold of 1000. |
| `format_one_decimal(value: float) -> str` | Format a nonnegative value with one decimal place, rounding to the nearest tenth. |
| `humanize_duration(seconds: int) -> str` | Format nonnegative whole seconds as days, hours, minutes and seconds. Omit zero-valued units and print `0s` for zero. |


The byte-size functions choose the unit before rounding. For example, `19049999999999999` bytes formats as `19.0 PB` in SI units. Direct use of the separate `format_one_decimal(float)` helper still requires native floating-point support on the selected target.

## Module map

See [MODULE_MAP.md](MODULE_MAP.md) for source ownership, public API signatures and import/dependency edges.

