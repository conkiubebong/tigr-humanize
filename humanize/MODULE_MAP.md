# Module map

## Capabilities

Install `tigr-humanize` with `daomai install tigr-humanize` and import `humanize`. There are no external module dependencies. The release declares Windows x64. Current source byte-size and duration formatting also pass native tests on Linux x64.

| Task | Public API | Source |
| --- | --- | --- |
| Format byte counts in IEC units such as KiB and MiB | `humanize_bytes_binary` | `humanize.tg` |
| Format byte counts in decimal SI units such as KB and MB | `humanize_bytes_decimal` | `humanize.tg` |
| Render nonnegative whole seconds as compact days, hours, minutes and seconds | `humanize_duration` | `humanize.tg` |
| Format nonnegative values with one decimal digit | `format_one_decimal` | `humanize.tg` |

Byte-size functions use exact integer rounding. The separate float helper requires a backend with floating-point support.

See the [consumer example](README.md#import).

Generated from the current .tg source tree for **tigr-humanize**.

- Distribution/import identifiers: `humanize`

## Source ownership

- `humanize.tg`

## Public API

- `humanize.tg` — `format_one_decimal(value: float)`
- `humanize.tg` — `humanize_bytes_binary(n: int)`
- `humanize.tg` — `humanize_bytes_decimal(n: int)`
- `humanize.tg` — `humanize_duration(seconds: int)`

## Dependencies

- No import edges found.

- `floatfmt.tg` (import `floatfmt`): `format_f64_display` (Rust `{}` of an f64), `format_f32_fixed` (Rust `{:.N}` of an f32).
