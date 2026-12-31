//! (r, s) Ramsey-witness verdicts over full two-colorings.
//!
//! A two-coloring of `K_n` with no `K_r` in color 1 and no `K_s` in color 2
//! is a witness for `R(r, s) >= n + 1`. [`check_ramsey_witness`] re-checks
//! exactly that, with the same exhaustive, deterministic, journaled search
//! as [`crate::clique::is_k_free`].

use crate::clique::{search, CliqResult, Journal};
use crate::graph::TwoColoring;

#[derive(Debug, Clone)]
pub struct RamseyVerdict {
    /// Vertex count of the coloring.
    pub n: usize,
    /// No `K_r` in color 1.
    pub color1_k_r_free: bool,
    /// No `K_s` in color 2.
    pub color2_k_s_free: bool,
    /// Explicit `K_r` in color 1, present iff `color1_k_r_free == false`.
    pub color1_clique: Option<Vec<u32>>,
    /// Explicit `K_s` in color 2, present iff `color2_k_s_free == false`.
    pub color2_clique: Option<Vec<u32>>,
    /// Search-tree sizes (vertices chosen) per color.
    pub color1_nodes: u64,
    pub color2_nodes: u64,
    /// Pruned branches per color.
    pub color1_prunes: u64,
    pub color2_prunes: u64,
}

impl RamseyVerdict {
    /// `true` iff both color classes are clique-free — a valid `(r, s)`
    /// witness.
    pub fn is_witness(&self) -> bool {
        self.color1_k_r_free && self.color2_k_s_free
    }

    /// If [`is_witness`](Self::is_witness), the lower bound `R(r, s) >= n + 1`
    /// this coloring proves; otherwise `None`.
    pub fn lower_bound(&self) -> Option<usize> {
        if self.is_witness() {
            Some(self.n + 1)
        } else {
            None
        }
    }
}

/// Re-check a full two-coloring: no `K_r` in color 1, no `K_s` in color 2.
///
/// Total function: `r == 0` or `s == 0` can never yield a witness (the empty
/// clique sits in every graph); `r > n` or `s > n` is vacuously clique-free.
pub fn check_ramsey_witness(c: &TwoColoring, r: usize, s: usize) -> RamseyVerdict {
    verdict(c, r, s, None, None)
}

/// Same as [`check_ramsey_witness`], with a full search-tree journal per
/// color class.
pub fn check_ramsey_witness_journaled(
    c: &TwoColoring,
    r: usize,
    s: usize,
    journal1: &mut Journal,
    journal2: &mut Journal,
) -> RamseyVerdict {
    verdict(c, r, s, Some(journal1), Some(journal2))
}

fn verdict(
    c: &TwoColoring,
    r: usize,
    s: usize,
    j1: Option<&mut Journal>,
    j2: Option<&mut Journal>,
) -> RamseyVerdict {
    let r1: CliqResult = match j1 {
        Some(j) => search(c.color1(), r, Some(j)),
        None => search(c.color1(), r, None),
    };
    let r2: CliqResult = match j2 {
        Some(j) => search(c.color2(), s, Some(j)),
        None => search(c.color2(), s, None),
    };
    RamseyVerdict {
        n: c.n(),
        color1_k_r_free: r1.free,
        color2_k_s_free: r2.free,
        color1_clique: r1.clique,
        color2_clique: r2.clique,
        color1_nodes: r1.nodes_visited,
        color2_nodes: r2.nodes_visited,
        color1_prunes: r1.prunes,
        color2_prunes: r2.prunes,
    }
}
