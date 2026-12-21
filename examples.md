# Exact absorbing-walk lab

## A deadline changes the question

Start at an integer location between 0 and the right boundary. At each tick, a fair bit moves an interior state by one step left or right; a boundary state stays fixed. For horizon N, the exact denominator is 2^N. A prefix absorbed before the deadline still has two choices of the next bit, even though its location can no longer change.

- [Python path counts](examples/ruin.py)
- [Rust path counts](examples/ruin.rs)

From the repository root:

```sh
python3 examples/ruin.py
rustc --edition=2021 -D warnings -O examples/ruin.rs -o /tmp/feller-ruin
/tmp/feller-ruin
```

## Verify the counts

Both implementations compare their dynamic-programming histograms with an independent enumeration of full step sequences. Widths 1–8, every starting state, and horizons 0–10 yield 484 comparisons. Starting at 1 with right boundary 3 and horizon 4 gives 10 left, 5 right and 1 still interior, out of 16. The eventual right-boundary probability is 1/3, not the finite-clock 5/16: the remaining interior path can still reach either boundary.

The program uses exact integer counts, not simulated sampling or a floating-point approximation. Its bounded input sizes are an implementation choice for this lab, not assumptions of the general theorem.
