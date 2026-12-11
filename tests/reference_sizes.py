"""Generate independent Decimal references near units and rounding transitions."""

from decimal import Decimal, ROUND_HALF_UP, localcontext
from pathlib import Path
from random import Random
import sys


def display(size, base, units):
    if size < base:
        return f"{size} B"
    exponent = min(len(units), next(k for k in range(1, 8) if base ** (k + 1) > size))
    with localcontext() as context:
        context.prec = 80
        quotient = Decimal(size) / Decimal(base ** exponent)
        return f'{quotient.quantize(Decimal("0.1"), rounding=ROUND_HALF_UP)} {units[exponent - 1]}'


def inputs():
    maximum = (1 << 63) - 1
    result = {-1, -1000, -1024, 0, 1, 512, 999, 1000, 1023, 1024, maximum, maximum - 1}
    for base in (1000, 1024):
        for exponent in range(1, 6):
            threshold = base ** exponent
            result.update(range(threshold - 2, threshold + 3))
            for whole in (1, 19, 999, 5000):
                for tenth in (0, 1, 5, 9):
                    floor = ((20 * whole + 2 * tenth + 1) * threshold) // 20
                    result.update(range(floor - 1, floor + 3))
    random = Random(546)
    result.update(random.randrange(maximum) for _ in range(100))
    return sorted(value for value in result if value <= maximum)


def generate(path):
    values = inputs()
    rows = []
    for size in values:
        si = display(size, 1000, ("KB", "MB", "GB", "TB", "PB"))
        iec = display(size, 1024, ("KiB", "MiB", "GiB", "TiB", "PiB"))
        rows.append(f"{size}|{iec}|{si}")
    path.write_text("\n".join(rows) + "\n", encoding="ascii")
    print(f"Decimal generated {len(rows)} inputs for exact half-up rounding")


if __name__ == "__main__":
    generate(Path(sys.argv[1]))
