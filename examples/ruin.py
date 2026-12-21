"""Exact finite-time mass for a fair walk with absorbing endpoints."""


def counts(width, start, steps):
    if not (1 <= width <= 8 and 0 <= start <= width and 0 <= steps <= 16):
        raise ValueError("require width 1..8, valid start, and horizon 0..16")
    current = [0] * (width + 1)
    current[start] = 1
    for _ in range(steps):
        next_row = [0] * (width + 1)
        # An absorbed prefix has two suffix extensions but stays in place.
        next_row[0] = 2 * current[0]
        next_row[width] = 2 * current[width]
        for site in range(1, width):
            next_row[site - 1] += current[site]
            next_row[site + 1] += current[site]
        current = next_row
    return current


def oracle(width, start, steps):
    histogram = [0] * (width + 1)
    for bits in range(1 << steps):
        site = start
        for bit in range(steps):
            if site in (0, width):
                break
            site += 1 if (bits >> bit) & 1 else -1
        histogram[site] += 1
    return histogram


def main():
    fixtures = 0
    for width in range(1, 9):
        for start in range(width + 1):
            for steps in range(11):
                row = counts(width, start, steps)
                assert row == oracle(width, start, steps)
                assert sum(row) == 1 << steps
                fixtures += 1
    low, a, b, high = counts(3, 1, 4)
    assert (low, a, b, high) == (10, 1, 0, 5)
    print(f"fixtures={fixtures}; low={low} high={high} alive={a+b} total=16")


if __name__ == "__main__":
    main()
