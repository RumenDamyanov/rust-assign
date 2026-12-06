# rumenx-assign

[![CI](https://github.com/RumenDamyanov/rust-assign/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-assign/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-assign/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-assign/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-assign/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-assign/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-assign/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-assign)
[![crates.io](https://img.shields.io/crates/v/rumenx-assign.svg)](https://crates.io/crates/rumenx-assign)
[![docs.rs](https://docs.rs/rumenx-assign/badge.svg)](https://docs.rs/rumenx-assign)

`rumenx-assign` solves the linear assignment problem. You pass a rectangular cost table and a solver. It returns row–column pairs and the total of those costs.

A row can be a driver and a column a slot. It can also be a courier and an order, a taxi and a request, a worker and a shift, or a machine and a job. The crate does not know those words. One call is one batch. Your code builds the table, reads the pairs, and applies them. The next cycle is another call.

This is a beta. It needs use in real projects before a stable 0.1.0. The crate targets Rust 1.85 and has no dependencies. Longer walkthroughs are on the [Examples](https://github.com/RumenDamyanov/rust-assign/wiki/Examples) wiki page.

## Assign family

- [php-assign](https://github.com/RumenDamyanov/php-assign) — PHP 8.3+, package `rumenx/php-assign`
- [go-assign](https://github.com/RumenDamyanov/go-assign) — Go 1.25+, module `go.rumenx.com/assign`
- [rust-assign](https://github.com/RumenDamyanov/rust-assign) — this crate, `rumenx-assign`

The three packages use the same solver names and the same totals on the shared examples.

## Rust crates

- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — XML, text, HTML, and Google News sitemaps
- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — RSS 2.0, Atom 1.0, and JSON Feed 1.1
- [rust-calendar](https://github.com/RumenDamyanov/rust-calendar) — iCalendar events
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — vCard 3.0 and 4.0
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — meta tags, JSON-LD, and a deterministic score
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — Cloudflare country headers and language choice
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — conversation state and a model trait
- [rust-langid](https://github.com/RumenDamyanov/rust-langid) — language detection

## Solvers

| Solver | What you get | Bound |
| --- | --- | --- |
| `Solver::Hungarian` | Best total. This is the default. | O(n³) |
| `Solver::JonkerVolgenant` | Same best total, usually faster on real batch sizes. | O(n³) |
| `Solver::Auction` | Same best total. Integer auction with epsilon scaling. | O(n A log(nC)) |
| `Solver::Greedy` | Cheapest remaining pair, one pair at a time. | O(DS log DS) after sorting |
| `Solver::GreedyByRow` | Each row, in order, takes its best free column. | O(DS) |
| `Solver::Enumerate` | Best total by checking every permutation. Small tables only. | O(n!) |

`n` is the longer side after the table is padded to a square. `D` and `S` are the row and column counts. `A` is the number of allowed pairs. `C` is the largest absolute cost.

Exact solvers agree on the total. When several assignments share that total, each solver keeps its own deterministic pairs. Greedy totals can be worse, and the result says so with `Guarantee::Heuristic`.

Compare them on one table:

```rust
use rumenx_assign::{solve, Objective, Solver};

let eta_seconds = [[8, 4, 7], [5, 9, 6], [6, 3, 5]];

let optimal = solve(&eta_seconds, Objective::Minimize, Solver::Hungarian)?;
let greedy = solve(&eta_seconds, Objective::Minimize, Solver::Greedy)?;

assert_eq!(optimal.total(), 14);
assert_eq!(optimal.pairs(), &[(0, 1), (1, 0), (2, 2)]);
assert_eq!(greedy.total(), 15);
```

Ada takes Center (4s), Bo takes North (5s), Chen takes South (5s). The cheapest-pair rule grabs Chen–Center (3s) first and finishes at 15s.

## Install

`0.1.0-beta.1` is a prerelease. `cargo add rumenx-assign` will not select it. Pin the beta:

```toml
[dependencies]
rumenx-assign = "0.1.0-beta.1"
```

## A batch

```rust
use rumenx_assign::{minimize, Solver};

let drivers = ["Ada", "Bo", "Chen"];
let slots = ["North", "Center", "South"];
let eta_seconds = [[8, 4, 7], [5, 9, 6], [6, 3, 5]];

let assignment = minimize(&eta_seconds, Solver::Hungarian)?;

for &(driver, slot) in assignment.pairs() {
    println!(
        "{} -> {} ({}s)",
        drivers[driver], slots[slot], eta_seconds[driver][slot]
    );
}
```

`minimize` and `maximize` are `solve` with the objective filled in. Costs are integers: milliseconds, cents, preference points, or any other scale you choose before the call. Floating point stays outside the crate so every exact solver shares one definition of a best total.

## Forbidden pairs and a short side

`None` means that pair cannot be used. A rectangular table leaves the extra rows or columns unassigned.

```rust
use rumenx_assign::minimize;
use rumenx_assign::Solver;

let eta_minutes = [
    [Some(10), None, Some(12)],
    [Some(7), Some(9), Some(8)],
    [Some(15), Some(6), Some(11)],
];
let dispatch = minimize(&eta_minutes, Solver::Hungarian)?;
assert_eq!(dispatch.total(), 24);
assert_eq!(dispatch.pairs(), &[(0, 0), (1, 2), (2, 1)]);

let taxis = [[4, 8, 6], [9, 3, 7]];
let served = minimize(&taxis, Solver::Hungarian)?;
assert_eq!(served.total(), 7);
assert_eq!(served.unassigned_cols(), &[2]);
```

Two taxis and three requests: the airport request stays in `unassigned_cols`. The crate reports that. Your queue decides what happens to it.

`cost_fn(rows, cols, |row, col| ...)` builds the table from data you already hold, such as two coordinate lists, without an intermediate `Vec` of every pair you can write down yourself.

## What the total means

The total is the sum of the original costs of the returned pairs.

- `Objective::Minimize` picks the smallest such sum.
- `Objective::Maximize` picks the largest. A shift roster of preference points uses this.
- An empty assignment, or a table whose every pair is forbidden, has total `0`.
- Among feasible assignments, exact solvers use as many pairs as the shorter side allows, then optimize the sum. A forbidden pair is left out when a real pair can take its place.
- `Solver::Greedy` sorts allowed pairs by cost, then by row, then by column, and takes a pair when both ends are free. `Objective::Maximize` sorts the largest cost first.
- `Solver::GreedyByRow` walks rows from `0`. Row order is your priority. Ties take the smaller column.

The longer side may be at most `2048`. `Solver::Enumerate` accepts at most `10` on a side. A sum that does not fit in the cost type is `Error::TotalOverflow`.

## Where the methods come from

The code is an independent implementation. It is not a translation of another library, and it does not reproduce the journal articles.

- Kuhn, H. W. (1955). The Hungarian method for the assignment problem. *Naval Research Logistics Quarterly*, 2, 83–97.
- Munkres, J. (1957). Algorithms for the assignment and transportation problems. *Journal of the Society for Industrial and Applied Mathematics*, 5(1), 32–38.
- Tomizawa, N. (1971). On some techniques useful for solution of transportation network problems. *Networks*, 1, 173–194. The Hungarian solver uses this O(n³) shortest-augmenting-path form.
- Jonker, R., & Volgenant, A. (1987). A shortest augmenting path algorithm for dense and sparse linear assignment problems. *Computing*, 38, 325–340.
- Bertsekas, D. P. (1988). The auction algorithm: A distributed relaxation method for the assignment problem. *Annals of Operations Research*, 14, 105–123.

## Development

```bash
make quality
make coverage
make wiki
```

`make quality` checks formatting, runs Clippy with warnings denied, runs the tests, and runs the examples. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`. `make wiki` checks the local wiki pages.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, run it from branch `master`, and enter that tag.

## Guides

- [Examples](https://github.com/RumenDamyanov/rust-assign/wiki/Examples) — driver balancing, couriers, taxis, shifts, machines, rooms, reviewers, and a cost function
- [Solvers](https://github.com/RumenDamyanov/rust-assign/wiki/Solvers) — what each rule guarantees
- [Costs](https://github.com/RumenDamyanov/rust-assign/wiki/Costs) — integers, forbidden pairs, rectangular tables
- [Quick start](https://github.com/RumenDamyanov/rust-assign/wiki/Quick-Start)

## Funding

[![Donate using Liberapay](https://liberapay.com/assets/widgets/donate.svg)](https://liberapay.com/RumenX/donate)

## License

MIT. See [LICENSE.md](LICENSE.md).
