#![forbid(unsafe_code)]
//! # ramsey-cert
//!
//! Deterministic, dependency-free re-verification of small Ramsey-number
//! witness graphs. The product is a *verdict you can replay*: a published
//! two-coloring of a complete graph is re-checked edge by edge and clique by
//! clique with exhaustive, branch-and-bound search in a fixed vertex order,
//! and every branch decision can be written to a journal.
//!
//! What is checked, exactly:
//!
//! - a canonical witness format ([format]) for undirected simple graphs and
//!   for two-colorings of K_n (see docs/WITNESS-FORMAT.md);
//! - is_k_free: does the graph contain a K_k? Exhaustive search, so a
//!   true answer is a proof of K_k-freeness and a false answer comes
//!   with an explicit clique certificate;
//! - check_ramsey_witness: given a full two-coloring, no K_r in color 1
//!   and no K_s in color 2 — a witness that R(r, s) >= n + 1;
//! - a non-cryptographic FNV-1a-128 fingerprint ([fnv]) over the canonical
//!   adjacency bytes, used to pin goldens.
//!
//! What is *not* done here: no new Ramsey bounds are claimed, no search for
//! new witnesses, no cryptographic hashing. This crate re-verifies published
//! mathematics; it does not extend it.

pub mod clique;
pub mod fnv;
pub mod format;
pub mod graph;
pub mod ramsey;

pub use clique::{is_k_free, is_k_free_journaled, CliqResult, Journal, JournalEvent};
pub use fnv::{fnv1a128, fnv1a128_hex, FNV1A128_OFFSET_BASIS, FNV1A128_PRIME};
pub use format::{parse_two_coloring, parse_witness, FormatError};
pub use graph::{ColorError, Graph, GraphError, TwoColoring};
pub use ramsey::{check_ramsey_witness, check_ramsey_witness_journaled, RamseyVerdict};
