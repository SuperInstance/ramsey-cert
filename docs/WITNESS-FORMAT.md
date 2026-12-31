# Witness format v1

The canonical, strict text format for small undirected simple graphs and for
two-colorings of complete graphs, as implemented by `ramsey-cert` 0.1.0.
The format exists so that a witness can be stored, compared and fingerprinted
byte-identically across machines. Everything about it is deterministic; there
is no optional whitespace and no comments.

Design goals [design]:

- **Byte-stable.** One graph has exactly one canonical file representation.
- **Strict.** Anything ambiguous, redundant or non-canonical is rejected,
  not normalized. A verifier should fail loudly on drift.
- **Small.** Vertices are decimal ASCII integers; vertex count is capped at
  4096 (`ramsey_cert::graph::MAX_N`).

## 1. Graph witness files

Magic line: `ramsey-witness 1`.

```
file      := magic LF n-line LF edge-line *
magic     := "ramsey-witness 1"
n-line    := "n " decimal
edge-line := decimal " " decimal
```

Rules, all enforced by `ramsey_cert::format::parse_witness`:

1. Vertices are the integers `0 .. n-1`.
2. `n` is decimal ASCII with no leading zeros, and `1 <= n <= 4096`.
3. Every edge line is `<u> <v>`: exactly one space between the two decimal
   integers (no tabs, no extra spaces, no trailing whitespace).
4. Canonical orientation: `u < v`. Loops (`u == v`) and multi-edges are
   forbidden.
5. The edge list is strictly increasing in lexicographic order — the file
   itself carries the canonical order; the parser never sorts.
6. Line endings are LF only. A carriage return anywhere is rejected. There
   are no blank lines and no comment lines.
7. The file ends with exactly one LF after the last line.
8. Zero edge lines is valid (the edgeless graph on `n` vertices).

Example — the path `0 - 1 - 2` on three vertices:

```
ramsey-witness 1
n 3
0 1
1 2
```

## 2. Two-coloring witness files

Magic line: `ramsey-2color 1`.

```
file  := magic LF n-line LF "c1" LF edge-line * "c2" LF edge-line *
```

Rules:

1. Same edge-line rules as section 1, within each section.
2. Section markers `c1` and `c2` each appear exactly once, `c1` first.
   Lines between `c1` and `c2` are color-1 edges; lines after `c2` are
   color-2 edges.
3. **Fullness.** The two color classes must be disjoint, and together they
   must carry every edge of `K_n` (all `C(n,2)` pairs, each exactly once).
   `ramsey_cert::format::parse_two_coloring` rejects overlaps and
   incomplete coverings.

A full two-coloring with no `K_r` in color 1 and no `K_s` in color 2 is a
witness for `R(r, s) >= n + 1` — this is exactly what
`ramsey_cert::ramsey::check_ramsey_witness` re-checks.

Example — a two-coloring of `K_3` (color 1: the two edges at vertex 0;
color 2: the remaining edge):

```
ramsey-2color 1
n 3
c1
0 1
0 2
c2
1 2
```

## 3. Rejections

The parser rejects (each with a distinct `FormatError` variant): empty files
(including a lone newline); wrong magic; carriage returns; missing trailing
newline; blank lines; `n` missing, zero, non-decimal, with leading zeros, or
above `MAX_N`; edge lines with wrong token count, tab separators, leading
zeros, or non-digit characters; loops; reversed orientation (`u > v`);
duplicate or unsorted edges; vertices out of range; missing, duplicated or
misordered `c1`/`c2` sections; color overlap; incomplete coverage.

## 4. Canonical adjacency bytes

For a graph `g` with `n` vertices, the canonical adjacency bytes `CA(g)` are:

```
CA(g) := ASCII-decimal(n)  LF  b_{i,j} (i ascending, j ascending within i, j > i)
b_{i,j} := "1" if (i, j) is an edge, else "0"
```

That is: the vertex count in decimal ASCII, one LF, then the `C(n,2)`
upper-triangular adjacency bits in row-major order, one ASCII bit per pair,
with no separators and no trailing LF. Length = len(ascii(n)) + 1 + C(n,2).

## 5. Fingerprint

The fingerprint of a graph is FNV-1a-128 (RFC 9923) over `CA(g)`, rendered
as 32 lowercase hexadecimal digits. **This is a fingerprint, not a
cryptographic digest**: it pins goldens byte-identically across runs and
machines; it is not collision-resistant and must not be used for anything
security-related (RFC 9923 section 1.2 is explicit about this).

Constants (RFC 9923):

- prime = 2^88 + 2^8 + 0x3B = `0x0000000001000000000000000000013B` (section 5);
- offset basis = `0x6c62272e07bb014262b821756295c58d` (section 2.2: FNV-0
  applied to the 32-octet string `chongo <Landon Curt Noll> /\../\`).

Official test vectors used by this crate's tests: `""` hashes to the offset
basis; `"a"` hashes to
`0xd228cb696f1a8caf78912b704e4a8964` (RFC 9923 Test128, stored
little-endian).

Worked example: the graph of section 1 (`n = 3`, edges `(0,1)`, `(1,2)`) has
`CA = "3\n101"` (5 bytes) and fingerprint
`25aa05a59683d94f7080c38831a48db8`.

## 6. Determinism contract

- Vertex labels are always `0 .. n-1`; the canonical edge order is lexicographic.
- `is_k_free` explores candidates in ascending vertex order; the same
  `(graph, k)` always produces the same search trajectory and the same
  journal.
- `Journal::render()` is a pure function of the search trajectory: one event
  per line, no timestamps, no counters from the environment.

## 7. The Exoo fixture

`fixtures/exoo_g55_42.matrix.txt` is the published Exoo adjacency matrix in
its original source format (42 lines of 42 `0`/`1` characters, symmetric,
zero diagonal) — kept verbatim for provenance. `fixtures/exoo_g55_42.witness`
is the canonical-format conversion of that matrix (color 1 = the matrix `1`
entries; color 2 is the complement within `K_42`). The conversion is
re-derived and compared edge-by-edge in `tests/golden.rs`, so the fixture
cannot silently drift from the published source. See `fixtures/SOURCE.md`
for URLs, checksums and access dates.
