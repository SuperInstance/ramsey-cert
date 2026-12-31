# ramsey-cert

Deterministic, dependency-free re-verification of small Ramsey-number
witness graphs. Given a published two-coloring of a complete graph, this
crate checks — exactly, with exhaustive search — that one color class has no
`K_r` and the other has no `K_s`, which is precisely what it takes to
witness `R(r, s) >= n + 1`. The product is a verdict you can replay: fixed
vertex order, byte-stable canonical formats, and a full search-tree journal.

Claim labels used throughout: **[design]** = engineering choice, **[proved]**
= mathematical proof (by this crate's exhaustive search or cited from the
literature), **[measured]** = observed in a test run on the date noted, **[inferred]**
= consequence stated here, **[unverified]** = recorded but not checked here.

## What it does

- **Canonical witness formats** [design], specified strictly in
  `docs/WITNESS-FORMAT.md`: single graphs (`ramsey-witness 1`) and full
  two-colorings of `K_n` (`ramsey-2color 1`). No loops, no multi-edges,
  canonical lexicographic edge order, LF-only, no comments, strict decimal
  ASCII. Anything ambiguous is rejected, not normalized.
- **`is_k_free(g, k)`** [design]: does `g` contain a `K_k`? Branch-and-bound
  with a deterministic vertex order (candidates always in ascending vertex
  order). The count-based prune can never discard a branch that still
  contains a `K_k`, so the search is exhaustive [proved]: `free == true` is a
  proof of `K_k`-freeness, and `free == false` carries an explicit clique
  certificate that any third party can re-check in O(k^2).
- **Search-tree journals** [design]: `is_k_free_journaled` records every
  branch decision (enter / prune / backtrack / found) as an event stream;
  `Journal::render()` is byte-stable. The same `(graph, k)` always yields the
  same journal [measured: determinism tests].
- **`check_ramsey_witness(coloring, r, s)`** [design]: re-checks a full
  two-coloring for a `K_r` in color 1 and a `K_s` in color 2, and reports the
  lower bound `R(r, s) >= n + 1` it proves when both classes are clique-free.
- **FNV-1a-128 fingerprints** [design]: non-cryptographic fingerprints over
  canonical adjacency bytes (RFC 9923 constants, validated against the RFC's
  official test vectors [measured]) pin goldens across runs and machines.
  These are fingerprints, not digests — do not use them for security.

## The flagship check [measured]

Exoo's 1989 witness for `R(5,5) >= 43` — a 42-vertex two-coloring of `K_42`
with no monochromatic `K_5` (G. Exoo, "A lower bound for r(5,5)", J. Graph
Theory 13: 97-98, 1989; doi:10.1002/jgt.3190130113) — is shipped as a
fixture and re-verified by this crate:

- color 1: 428 edges, exhaustive K5 search free (2,380 nodes, 1,798 prunes);
- color 2: 433 edges, exhaustive K5 search free (2,359 nodes, 1,731 prunes);
- pinned fingerprint of the color-1 canonical adjacency:
  `07812537712a421128404896676f24d7`.

The fixture's provenance (fetch URLs, commit pin, sha256 checksums, access
dates) is in `fixtures/SOURCE.md`; the canonical fixture is re-derived
edge-by-edge from the published matrix in the golden tests [measured]. An
independent cross-check against Kejriwal's kernel-checked Lean encoding of
the same graph (`github.com/mayankkejriwal/small-ramsey-lean`,
`Exoo_R5_5.lean`) agrees entry-by-entry (861/861 pairs under the documented
permutation and color swap) and on the verdict [measured]. Full numbers and
findings are in `RESULTS.md`.

## What it does NOT do

- **No new Ramsey bounds.** `R(5,5) >= 43` is Exoo's 1989 result, cited not
  discovered; this crate re-verifies it [measured]. No claim of
  `R(5,5) = 43/44/45/46` is made or implied.
- **No search.** No witness hunting, no SAT/SMT, no distributed anything.
  This crate re-verifies published witnesses; that is all it does.
- **No cryptographic claims.** FNV-1a-128 is a fingerprint, full stop.

## Building and testing

Zero third-party dependencies (house law), `#![forbid(unsafe_code)]`, MSRV
1.70.

```
cargo test                    # stable
cargo +1.70.0 test            # MSRV (move Cargo.lock aside first if your
                              # stable cargo wrote a newer lock format)
```

Test layout: `tests/fnv.rs` (RFC 9923 vectors), `tests/format.rs` (parser
accept/reject), `tests/clique.rs` (certificates, brute-force cross-checks,
journal determinism), `tests/golden.rs` (pinned fingerprints),
`tests/witness.rs` (the Exoo (5,5) check), `tests/lean_crosscheck.rs`
(agreement with the Lean encoding).

## License

MIT OR Apache-2.0. The Exoo fixture is cited to its author; see
`fixtures/SOURCE.md`.
