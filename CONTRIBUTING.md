# Contributing to rumenx-assign

Thanks for helping with rumenx-assign.

## Setup

1. Fork the repository.
2. Clone your fork.
3. Create a branch for the change.

Rust 1.85 or newer is required.

## Tests and checks

```bash
make quality
make coverage
make wiki
```

`make quality` checks formatting, runs Clippy with warnings denied, runs the tests, and runs the examples.

An exact solver must return the same total as `Solver::Enumerate` on the tables in `tests/`. Pairs may differ when several assignments share that total. A greedy solver must keep its documented tie-break: smaller row, then smaller column, and row order for `Solver::GreedyByRow`.

## Pull requests

- Add tests for new behavior.
- Update the README and the wiki pages when the public API changes.
- Use a conventional commit such as `feat:`, `fix:`, `test:`, or `docs:`.

## Issues

Use the [GitHub issue tracker](https://github.com/RumenDamyanov/rust-assign/issues). Include the Rust version, the solver, and a small cost table that shows the total you expected.

## Code of Conduct

Be respectful and inclusive. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
