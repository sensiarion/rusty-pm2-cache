# pm2-cache (Rust + N-API) — archived experiment

**Status:** main features are implemented and **frozen**. This repo is **unmaintained** and kept only as a public experiment.

It was an attempt to build a fast, PM2-friendly shared cache using Rust behind [N-API](https://nodejs.org/api/n-api.html), inspired by [pm2-cluster-cache](https://github.com/pavlikm/pm2-cluster-memory-cache). The idea was solid; the bottleneck turned out to be **serialization and boundary cost between Rust and Node**, not the cache logic itself.

**Takeaway:** for hot paths that touch values on every read/write, a native addon did not beat staying in pure JavaScript for this workload. A **TypeScript rewrite** (in-process, no Rust bridge on the hot path) is planned elsewhere.

---

## Quick start (if you still want to run it)

```bash
git clone <your-fork-or-repo-url>
cd pm2-cache
yarn install
yarn build
yarn test
yarn bench
```

---

## Benchmarks (why this experiment stopped)

These numbers come from the project’s benchmark suite (tinybench; mac m1 pro). They compare a **plain in-memory JS cache** (“Native cache”), this **Rust-backed cache** over N-API (“Rust cache” / “Rust shared cache”), **pm2-cluster-cache** in-memory mode, and **mixed** workloads (not only cache hits).

| Task                       | Latency avg (ns) | Latency med (ns) | Throughput avg (ops/s) | Throughput med (ops/s) | Samples    |
| -------------------------- | ---------------- | ---------------- | ---------------------- | ---------------------- | ---------- |
| Native cache               | 56.10 ± 6.58%    | 42.00 ± 1.00     | 21,694,113 ± 0.01%     | 23,809,524 ± 580,720   | 17,839,512 |
| Rust cache                 | 731.25 ± 3.01%   | 542.00 ± 1.00    | 1,773,197 ± 0.02%      | 1,845,018 ± 3,410      | 1,367,524  |
| Rust shared cache          | 666.48 ± 1.41%   | 542.00 ± 1.00    | 1,774,070 ± 0.02%      | 1,845,018 ± 3,410      | 1,500,428  |
| pm2-cluster-cache inmemory | 343.98 ± 1.71%   | 292.00 ± 1.00    | 3,276,913 ± 0.01%      | 3,424,658 ± 11,769     | 2,907,159  |
| Native cache mixed         | 241.67 ± 2.38%   | 167.00 ± 1.00    | 5,255,463 ± 0.02%      | 5,988,024 ± 36,073     | 4,137,792  |
| Rust cache mixed           | 2250.2 ± 2.72%   | 1709.0 ± 83.00   | 569,651 ± 0.04%        | 585,138 ± 27,102       | 444,415    |
| Rust shared cache mixed    | 2385.0 ± 2.66%   | 1708.0 ± 83.00   | 574,852 ± 0.04%        | 585,480 ± 29,905       | 419,289    |

**Rough read:** for the simple cache path, median latency is **542 ns** (Rust) vs **42 ns** (native) — about **12×** slower per get-style op. Averages tell a similar story (**731 ns** vs **56 ns**). Mixed workloads are worse still for the Rust paths in both latency and throughput.

That overhead is consistent with **crossing the JS↔native boundary and (de)serializing** on every operation, which dominates when the “work” inside Rust is otherwise tiny.

---

## What’s in the box (frozen)

- Simple in-process cache exposed to Node
- Inter-process shared cache via IPC (see `Cargo.toml` / `src/`)
- Tests on the JS side (`yarn test`)

No promises of fixes, releases, or security updates—treat this as a **lab note**, not a product.

---

## License

MIT (see repository files). Third-party inspiration and dependencies have their own licenses.
