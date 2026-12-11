# Display formatting

Choose the unit from the original byte count before rounding. Compute the decimal digit from the remainder and carry it into the whole part when it rounds to ten tenths. Keep the formatted unit stable across that carry. Integer byte and duration functions require no floating-point instructions. The separate float API has its own compiler target requirements.
