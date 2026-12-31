# RESULTS — ramsey-cert stage 1

Date: 2026-12-30 (Alaska Standard Time). Scope: stage 1 of the witness-graph
re-verifier — deterministic parsing, exhaustive clique-free checks with
journals, the Exoo (5,5) fixture, pinned goldens, and the Lean cross-check.
No new Ramsey bounds are claimed anywhere in this crate.

## 1. What was verified

### 1.1 Exoo's (5,5) witness — the flagship check

Fixture chain (see `fixtures/SOURCE.md` for URLs, commit pin, checksums):
Exoo's published 42-vertex adjacency matrix `g55.42` (sha256
`36ba90fb6727c9a876ecc127d8acbe9b9bf07a5b0925364a1b2f46f6e15052aa`, matching
the upstream `witnesses/exoo/SHA256SUMS`) converted deterministically to the
canonical format; the conversion is re-derived edge-by-edge in the golden
tests, so the fixture cannot drift from the published source.

Graph shape [measured]: 42 vertices; color 1 = 428 edges; color 2 (the
complement within K42) = 433 edges; 428 + 433 = 861 = C(42,2), so the two
color classes form a full two-coloring of K42 (enforced by construction and
by `TwoColoring::new`).

Verdict [measured, exhaustive search in deterministic vertex order]:

- color 1, K5 search: **K5-free** — 2,380 nodes visited, 1,798 prunes;
- color 2, K5 search: **K5-free** — 2,359 nodes visited, 1,731 prunes.

> [measured] Exoo witness verified (5,5)-Ramsey by ramsey-cert at
> `07812537712a421128404896676f24d7`

(the fingerprint is FNV-1a-128 over the color-1 canonical adjacency bytes —
non-cryptographic; pinned in `tests/golden.rs`). Hence the coloring witnesses
`R(5,5) >= 43` [proved by Exoo 1989, doi:10.1002/jgt.3190130113; re-verified
here [measured]]. The survey of record (Radziszowski, DS1 rev #18, 2026-04-24)
lists 43 <= R(5,5) <= 46 and the conjecture R(5,5) = 43 with exactly 656
critical graphs on 42 vertices [MR5] — consistent with what we re-checked.

Measured context (not pinned): both color classes contain a K4 — the search
found clique certificates for k=4 in 4 nodes in each color. This is expected:
(5,5)-witness graphs only forbid 5-cliques.

### 1.2 Golden pins [measured]

- color-1 canonical adjacency fingerprint: `07812537712a421128404896676f24d7`
  (864 canonical adjacency bytes = 3 + 1 + C(42,2));
- witness-file-bytes fingerprint: `a3289b214642b50951c2c5babe2f8cd8`
  (2,385-byte file);
- FNV implementation validated against RFC 9923 official vectors: `""` ->
  offset basis `0x6c62272e07bb014262b821756295c58d`; `"a"` ->
  `0xd228cb696f1a8caf78912b704e4a8964`. The 128-bit basis itself was derived
  per RFC 9923 section 2.2 (FNV-0 over the 32-octet chongo string); the same derivation reproduces the published 32-bit basis `0x811c9dc5` and 64-bit
  basis `0xcbf29ce484222325` exactly, which validates the procedure.
  An independent Python implementation of the same algorithm produced the
  identical witness fingerprint before the Rust pins were written — two
  implementations, same bytes.

### 1.3 Cross-check against small-ramsey-lean [measured]

Kejriwal's `Exoo_R5_5.lean` (github.com/mayankkejriwal/small-ramsey-lean,
commit `8b95565298eb8dc503310ae7ba4ee92bc1373f85`) kernel-proves
`42 < ramsey 5 5` (`decide +kernel`) on a relabeled, color-swapped copy of
`g55.42`. This crate re-derived the graph from the Lean `rows` encoding and
compared it with the Exoo matrix entry-by-entry:

- **861/861 pairs agree** under the file header's permutation and color swap
  (lean edge (i,j) exists iff the source matrix entry at (perm[i], perm[j])
  is `0`);
- the Lean encoding's own (5,5) verdict under this crate's exhaustive search:
  also a valid witness — **agreement, no discrepancy**. The pre-registered
  kill condition ("our witness re-check disagrees with Kejriwal's
  Lean-checked result on the same graph") did not trigger.

Encoding note (finding, not an error): the Lean `rows` are a
lower-triangular adjacency encoding — bit `j` of `rows[i]` for `j < i` — per
the `RamseyWitness.lean` header ("no symmetry check is needed"). A
full-symmetry reading of the encoding is wrong; the first draft of the
cross-check test assumed it and failed, then was corrected against the
header and the entry-by-entry matrix agreement.

### 1.4 Search and parser validation [measured]

- `is_k_free` cross-checked against an independent brute-force combination
  search on 40 seeded pseudo-random graphs (fixed LCG seed, zero deps) for
  k = 2, 3, 4: 120/120 verdicts agree, and every returned clique
  certificate re-checks against the adjacency matrix.
- Journal determinism: repeated journaled searches render byte-identical
  event streams; event accounting (Start + Enter*nodes + Prune*prunes +
  Backtrack*backtracks + End) is asserted in tests.
- Parser: 18 accept/reject tests covering every documented rejection rule.

## 2. Counts

- Test suite: **39 tests, 0 failures** (clique 7, fnv 5, format 18, golden 4,
  lean_crosscheck 2, witness 3).
- Clique checks executed over the 42-vertex witness graphs in the suite:
  10 exhaustive K5 searches (plain + journaled + Lean-encoding runs),
  2 K4 searches, 1 K2 search.
- Flagship tree sizes (one plain run): color 1 — 2,380 nodes / 1,798 prunes;
  color 2 — 2,359 nodes / 1,731 prunes.
- Brute-force cross-checks: 120 comparisons.
- Lean entry-by-entry agreement: 861 pairs.

## 3. Findings — wild errors and discrepancies

1. **Briefing discrepancy (recorded, not "fixed").** The stage-1 task text
   describes "Exoo's 1989 43-vertex (5,5)-Ramsey witness graph". The actual
   published witness is on **42 vertices** and establishes `R(5,5) >= 43`:
   Exoo 1989's abstract says "A K5-free two-coloring of the edges of K42 is
   described, establishing 43 as a lower bound for R(5,5)"; Exoo's page lists
   "R(5,5) > 42"; DS1 rev #18 gives 43 <= R(5,5) <= 46 with critical graphs
   on 42 vertices. A 43-vertex (5,5)-witness would prove R(5,5) >= 44,
   contradicting the R(5,5) = 43 conjecture [MR5]. We verified the actual
   published graph (g55.42) and did not alter it.
2. **Landscape wild error (context only).** Project notes record that
   arXiv:2602.11459 states "R(4,5) = 24" — wrong; R(4,5) = 25. The true value
   is confirmed by DS1 rev #18 Table Ia (exact value 25) and item 2.1(g)
   (verified in HOL4). The paper itself was not fetched here
   **[unverified]**; cited as landscape context only, per the project notes.
3. **Wild error documented by the survey itself.** DS1 rev #18 item 2.1(j):
   the web claim R(5,5) = 50 [Stone] is in error and, despite being
   discredited more than once, is still cited by some authors. A
   re-verifier whose output is a replayable verdict is exactly the antidote
   to this error class.
4. **Encoding trap (see 1.3).** The Lean witness encoding is
   lower-triangular; consumers must not assume a symmetric adjacency matrix.

## 4. Validation log

- `cargo test` (stable, cargo 1.99.1): **39/39 pass**.
- `cargo +1.70.0 test` with `Cargo.lock` moved aside (house convention):
  **39/39 pass**, exit 0.
- `cargo clippy --all-targets -- -D warnings`: clean (no warnings).
  The 3 cosmetic test-only warnings recorded before publication (2x
  `needless_range_loop` in matrix-style fixture checks, 1x
  `manual_pattern_char_comparison`) are fixed: the range loops became
  iterator loops, and the char comparison now uses an array pattern, which
  compiles on Rust 1.70 (MSRV) — `Pattern for [char; N]` is present in the
  1.70.0 standard library.
- House law: zero third-party dependencies (empty `[dependencies]`),
  `#![forbid(unsafe_code)]`, `rust-version = "1.70"`, goldens pinned, fixed
  seeds (LCG constant in `tests/clique.rs`), `publish = true`.

## 5. Limitations / not in stage 1

- No distributed journal replay or merge (stage 2 scope per the project plan);
  the journal hook and deterministic rendering are the foundation for it.
- No DRAT/LRAT-adjacent certificate format; certificates here are explicit
  clique lists and exhaustive-search verdicts.
- The K5 search is exhaustive but worst-case exponential; at n = 42, k = 5
  it is tiny (~2.4k nodes per color).
- No cryptographic hashing by design — FNV-1a-128 fingerprints only.
