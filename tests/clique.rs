//! Clique-search tests: certificates, brute-force cross-checks, determinism.

use ramsey_cert::clique::{is_k_free, is_k_free_journaled, Journal, JournalEvent};
use ramsey_cert::graph::Graph;

fn complete(n: usize) -> Graph {
    let mut edges = Vec::new();
    for u in 0..n as u32 {
        for v in (u + 1)..(n as u32) {
            edges.push((u, v));
        }
    }
    Graph::new(n, edges).unwrap()
}

fn k5_minus_edge() -> Graph {
    let mut edges = Vec::new();
    for u in 0..5u32 {
        for v in (u + 1)..5u32 {
            if (u, v) != (0, 1) {
                edges.push((u, v));
            }
        }
    }
    Graph::new(5, edges).unwrap()
}

fn path(n: usize) -> Graph {
    let edges: Vec<(u32, u32)> = (0..n as u32 - 1).map(|i| (i, i + 1)).collect();
    Graph::new(n, edges).unwrap()
}

#[test]
fn complete_k5_contains_k5() {
    let g = complete(5);
    let r = is_k_free(&g, 5);
    assert!(!r.free);
    assert_eq!(r.clique.as_deref(), Some(&[0u32, 1, 2, 3, 4][..]));
    assert_eq!(r.nodes_visited, 5);
}

#[test]
fn k5_minus_edge_has_k4s_but_no_k5() {
    let g = k5_minus_edge();
    let r5 = is_k_free(&g, 5);
    assert!(r5.free, "K5 minus an edge has no K5");
    let r4 = is_k_free(&g, 4);
    assert!(!r4.free);
    let cl = r4.clique.clone().unwrap();
    assert_eq!(cl.len(), 4);
    for i in 0..4 {
        for j in (i + 1)..4 {
            assert!(
                g.is_adjacent(cl[i], cl[j]),
                "certificate pair ({}, {})",
                cl[i],
                cl[j]
            );
        }
    }
}

#[test]
fn vacuous_and_degenerate_k() {
    let g = complete(4);
    assert!(is_k_free(&g, 5).free, "k > n is vacuously free");
    let r0 = is_k_free(&g, 0);
    assert!(!r0.free, "K_0 sits in every graph");
    assert_eq!(r0.clique, Some(Vec::new()));
    let empty = Graph::new(5, vec![]).unwrap();
    assert!(is_k_free(&empty, 2).free, "no edges: no K_2");
}

#[test]
fn path_graphs_have_no_small_cliques() {
    let g = path(10);
    assert!(is_k_free(&g, 3).free);
    assert!(!is_k_free(&g, 2).free);
}

// --- brute-force cross-check on seeded pseudo-random graphs (fixed seed,
// --- zero dependencies: a plain LCG).

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn brute_force_has_kk(g: &Graph, k: usize) -> Option<Vec<u32>> {
    if k == 0 {
        return Some(Vec::new());
    }
    if k > g.n() {
        return None;
    }
    fn rec(g: &Graph, k: usize, start: usize, chosen: &mut Vec<u32>, found: &mut Option<Vec<u32>>) {
        if found.is_some() {
            return;
        }
        if chosen.len() == k {
            *found = Some(chosen.clone());
            return;
        }
        for v in start..g.n() {
            if chosen.iter().all(|&u| g.is_adjacent(u, v as u32)) {
                chosen.push(v as u32);
                rec(g, k, v + 1, chosen, found);
                chosen.pop();
                if found.is_some() {
                    return;
                }
            }
        }
    }
    let mut found = None;
    rec(g, k, 0, &mut Vec::new(), &mut found);
    found
}

#[test]
fn cross_check_against_brute_force() {
    let mut rng = Lcg(0x5eed_2026_1230_0001);
    for trial in 0..40 {
        let n = 4 + rng.below(7) as usize; // 4..=10
        let mut edges = Vec::new();
        for u in 0..n as u32 {
            for v in (u + 1)..(n as u32) {
                if rng.below(3) != 0 {
                    edges.push((u, v));
                }
            }
        }
        let g = Graph::new(n, edges).unwrap();
        for k in 2..=4 {
            let mine = is_k_free(&g, k);
            let bf = brute_force_has_kk(&g, k);
            assert_eq!(
                mine.free,
                bf.is_none(),
                "trial {} n={} k={} free mismatch",
                trial,
                n,
                k
            );
            if let Some(ref c) = mine.clique {
                assert_eq!(
                    c.as_slice(),
                    bf.as_ref().unwrap().as_slice(),
                    "trial {} k={} clique mismatch",
                    trial,
                    k
                );
                for i in 0..k {
                    for j in (i + 1)..k {
                        assert!(g.is_adjacent(c[i], c[j]));
                    }
                }
            }
        }
    }
}

#[test]
fn journal_is_deterministic_and_complete() {
    let g = k5_minus_edge();
    let mut j1 = Journal::new();
    let r1 = is_k_free_journaled(&g, 5, &mut j1);
    let mut j2 = Journal::new();
    let r2 = is_k_free_journaled(&g, 5, &mut j2);
    assert_eq!(j1.render(), j2.render());
    assert_eq!(r1, r2);
    let ev = j1.events();
    assert!(matches!(ev[0], JournalEvent::Start { n: 5, k: 5 }));
    assert!(matches!(ev[ev.len() - 1], JournalEvent::End { free: true }));
    let enters = ev
        .iter()
        .filter(|e| matches!(e, JournalEvent::Enter { .. }))
        .count() as u64;
    let prunes = ev
        .iter()
        .filter(|e| matches!(e, JournalEvent::Prune { .. }))
        .count() as u64;
    let backtracks = ev
        .iter()
        .filter(|e| matches!(e, JournalEvent::Backtrack { .. }))
        .count() as u64;
    assert_eq!(enters, r1.nodes_visited);
    assert_eq!(prunes, r1.prunes);
    assert_eq!(
        backtracks, r1.nodes_visited,
        "free search: every Enter is backtracked, no Found"
    );
    assert_eq!(
        ev.len() as u64,
        2 + r1.nodes_visited + r1.prunes + backtracks,
        "journal = Start + Enter*nodes + Prune*prunes + Backtrack*backtracks + End"
    );
    assert!(
        !ev.iter().any(|e| matches!(e, JournalEvent::Found { .. })),
        "free verdict: no Found event"
    );
}

#[test]
fn journal_found_event_carries_verified_clique() {
    let g = complete(6);
    let mut j = Journal::new();
    let r = is_k_free_journaled(&g, 3, &mut j);
    assert!(!r.free);
    let found = j
        .events()
        .iter()
        .find_map(|e| match e {
            JournalEvent::Found { clique, .. } => Some(clique.clone()),
            _ => None,
        })
        .expect("Found event present");
    assert_eq!(found.len(), 3);
    for i in 0..3 {
        for jj in (i + 1)..3 {
            assert!(g.is_adjacent(found[i], found[jj]));
        }
    }
    assert!(matches!(
        j.events()[j.events().len() - 1],
        JournalEvent::End { free: false }
    ));
}
