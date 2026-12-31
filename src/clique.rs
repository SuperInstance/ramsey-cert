//! Exhaustive K_k search: branch-and-bound clique-freeness with a
//! deterministic vertex order and a full search-tree journal.
//!
//! Determinism contract: vertices are labeled `0..n`, the search considers
//! candidates in ascending vertex order, and every branch decision (enter,
//! prune, backtrack, found) is recorded. The same `(graph, k)` always
//! produces the same journal, byte for byte.
//!
//! Completeness contract: the search is exhaustive — the count-based prune
//! (`|candidates| < k - depth`) can never discard a branch that still
//! contains a `K_k`, because a `K_k` extension needs that many distinct
//! further candidates. So `free == true` is a proof of `K_k`-freeness, and
//! `free == false` carries an explicit clique certificate that any third
//! party can re-check against the adjacency matrix in O(k^2).

use crate::graph::Graph;

/// One record of the search tree. The event stream fully determines the
/// search trajectory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalEvent {
    /// Search began on a graph with `n` vertices looking for `K_k`.
    Start { n: usize, k: usize },
    /// Vertex `vertex` was chosen at `depth` from a candidate list of
    /// `candidates` vertices. Depth is 1 for the first chosen vertex.
    Enter {
        depth: usize,
        vertex: u32,
        candidates: usize,
    },
    /// The candidate list is too small to complete `K_k`; this branch is
    /// pruned. `needed = k - depth`.
    Prune {
        depth: usize,
        candidates: usize,
        needed: usize,
    },
    /// Vertex `vertex` at `depth` was rejected; its subtree is exhausted.
    Backtrack { depth: usize, vertex: u32 },
    /// A `K_k` was found. The search is exhaustive and stops at the first
    /// one, so this happens at most once.
    Found { depth: usize, clique: Vec<u32> },
    /// Search finished; `free` is the verdict.
    End { free: bool },
}

/// A full record of one search. Render it for byte-stable replay files.
#[derive(Debug, Default, Clone)]
pub struct Journal {
    events: Vec<JournalEvent>,
}

impl Journal {
    /// Empty journal.
    pub fn new() -> Journal {
        Journal::default()
    }

    /// The recorded events, in order.
    pub fn events(&self) -> &[JournalEvent] {
        &self.events
    }

    /// Deterministic textual rendering: one event per line.
    pub fn render(&self) -> String {
        let mut s = String::new();
        for e in &self.events {
            match e {
                JournalEvent::Start { n, k } => {
                    s.push_str(&format!("start n={} k={}\n", n, k));
                }
                JournalEvent::Enter {
                    depth,
                    vertex,
                    candidates,
                } => {
                    s.push_str(&format!(
                        "enter d={} v={} cands={}\n",
                        depth, vertex, candidates
                    ));
                }
                JournalEvent::Prune {
                    depth,
                    candidates,
                    needed,
                } => {
                    s.push_str(&format!(
                        "prune d={} cands={} needed={}\n",
                        depth, candidates, needed
                    ));
                }
                JournalEvent::Backtrack { depth, vertex } => {
                    s.push_str(&format!("backtrack d={} v={}\n", depth, vertex));
                }
                JournalEvent::Found { depth, clique } => {
                    let cs: Vec<String> = clique.iter().map(|v| v.to_string()).collect();
                    s.push_str(&format!("found d={} clique={}\n", depth, cs.join(",")));
                }
                JournalEvent::End { free } => {
                    s.push_str(&format!("end free={}\n", free));
                }
            }
        }
        s
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CliqResult {
    /// `true` = the graph contains no `K_k`. Because the search is
    /// exhaustive, this is a proof, not a heuristic.
    pub free: bool,
    /// An explicit `K_k`, present iff `free == false`.
    pub clique: Option<Vec<u32>>,
    /// Vertices chosen across the whole search (count of `Enter` events).
    pub nodes_visited: u64,
    /// Number of pruned branches.
    pub prunes: u64,
}

/// Exhaustive `K_k` check without journaling.
///
/// Total function: `k == 0` reports `free == false` with the empty clique
/// (the empty clique sits in every graph); `k > n` reports `free == true`
/// vacuously.
pub fn is_k_free(g: &Graph, k: usize) -> CliqResult {
    search(g, k, None)
}

/// Exhaustive `K_k` check with a full search-tree journal.
pub fn is_k_free_journaled(g: &Graph, k: usize, journal: &mut Journal) -> CliqResult {
    search(g, k, Some(journal))
}

pub(crate) fn search(g: &Graph, k: usize, mut journal: Option<&mut Journal>) -> CliqResult {
    let n = g.n();
    if k == 0 {
        return CliqResult {
            free: false,
            clique: Some(Vec::new()),
            nodes_visited: 0,
            prunes: 0,
        };
    }
    record(&mut journal, JournalEvent::Start { n, k });
    let mut nodes = 0u64;
    let mut prunes = 0u64;
    let mut chosen: Vec<u32> = Vec::with_capacity(k);
    let all: Vec<u32> = (0..n as u32).collect();
    let found = if k > n {
        None
    } else {
        expand(
            g,
            k,
            &mut chosen,
            &all,
            &mut nodes,
            &mut prunes,
            &mut journal,
        )
    };
    let free = found.is_none();
    record(&mut journal, JournalEvent::End { free });
    CliqResult {
        free,
        clique: found,
        nodes_visited: nodes,
        prunes,
    }
}

#[allow(clippy::too_many_arguments)]
fn expand(
    g: &Graph,
    k: usize,
    chosen: &mut Vec<u32>,
    cand: &[u32],
    nodes: &mut u64,
    prunes: &mut u64,
    journal: &mut Option<&mut Journal>,
) -> Option<Vec<u32>> {
    if chosen.len() == k {
        let clique = chosen.clone();
        record(
            journal,
            JournalEvent::Found {
                depth: k,
                clique: clique.clone(),
            },
        );
        return Some(clique);
    }
    let needed = k - chosen.len();
    if cand.len() < needed {
        *prunes += 1;
        record(
            journal,
            JournalEvent::Prune {
                depth: chosen.len(),
                candidates: cand.len(),
                needed,
            },
        );
        return None;
    }
    for idx in 0..cand.len() {
        let v = cand[idx];
        chosen.push(v);
        *nodes += 1;
        record(
            journal,
            JournalEvent::Enter {
                depth: chosen.len(),
                vertex: v,
                candidates: cand.len(),
            },
        );
        let mut next: Vec<u32> = Vec::new();
        for &w in &cand[idx + 1..] {
            if g.is_adjacent(v, w) {
                next.push(w);
            }
        }
        if let Some(c) = expand(g, k, chosen, &next, nodes, prunes, journal) {
            return Some(c);
        }
        chosen.pop();
        record(
            journal,
            JournalEvent::Backtrack {
                depth: chosen.len() + 1,
                vertex: v,
            },
        );
    }
    None
}

fn record(journal: &mut Option<&mut Journal>, event: JournalEvent) {
    if let Some(j) = journal.as_mut() {
        j.events.push(event);
    }
}
