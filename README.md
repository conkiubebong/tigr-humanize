# tigr-humanize

Format numbers for human reading in pure Tigr: byte sizes (IEC and SI), compact durations, and one-decimal floats.

## Install

```
daomai install tigr-humanize
```

## Quick start

```tigr
from humanize import humanize_bytes_binary, humanize_bytes_decimal, humanize_duration

# Byte sizes
print(humanize_bytes_binary(1073741824))   # "1.0 GiB"
print(humanize_bytes_decimal(1000000))     # "1.0 MB"
print(humanize_bytes_binary(512))          # "512 B"

# Duration
print(humanize_duration(3661))    # "1h1m1s"
print(humanize_duration(90))      # "1m30s"
print(humanize_duration(0))       # "0s"
print(humanize_duration(90061))   # "1d1h1m1s"
```

## API

### `humanize_bytes_binary(n: int) -> str`
1024-based (IEC) byte size: `"B"`, `"KiB"`, `"MiB"`, `"GiB"`, `"TiB"`, `"PiB"`. Values below 1024 print as a plain integer (e.g. `"512 B"`); at or above 1024 one decimal digit is shown (e.g. `"1.5 KiB"`).

### `humanize_bytes_decimal(n: int) -> str`
1000-based (SI) byte size: `"B"`, `"KB"`, `"MB"`, `"GB"`, `"TB"`, `"PB"`. Same formatting convention as `humanize_bytes_binary` but with a 1000 divisor.

### `humanize_duration(seconds: int) -> str`
Compact descending-unit duration: `d` / `h` / `m` / `s`. Units whose value is 0 are omitted. An input of exactly `0` returns `"0s"`.

### `format_one_decimal(value: float) -> str`
Render `value` with exactly one digit after the decimal point (e.g. `"1.5"`, `"10.2"`). Rounds half-away-from-zero.

## Platform support

| Platform | Status |
|----------|--------|
| Windows x64 | ✅ |
| Linux x64 | ✅ |
| Android ARM64 | ✅ |

## License
MIT or Apache-2.0 — see LICENSE files.
