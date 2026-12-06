# Changelog

## 0.1.0 - 2026-12-06

First stable release of `rumenx-assign`.

- Solve a rectangular cost table with Hungarian, Jonker–Volgenant, auction, global greedy, greedy-by-row, or full enumeration.
- Exact solvers share one optimal total. Greedy solvers report `Guarantee::Heuristic`.
- Forbidden pairs are `None`. Extra rows and columns come back as unassigned indexes.
- Integer costs only, so every exact solver uses the same optimum. Scale milliseconds, cents, or points before the call.
