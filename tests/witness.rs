//! The flagship check: Exoo's 1989 (5,5) witness, re-verified.
//!
//! Source: G. Exoo, "A lower bound for r(5,5)", J. Graph Theory 13 (1989)
//! 97-98 — a K5-free two-coloring of K42, establishing 43 as a lower bound
//! for R(5,5). Graph data: fixtures/exoo_g55_42.matrix.txt (see
//! fixtures/SOURCE.md for provenance and checksums).

use ramsey_cert::clique::{is_k_free, is_k_free_journaled, Journal};
use ramsey_cert::format::parse_witness;
use ramsey_cert::graph::TwoColoring;
use ramsey_cert::ramsey::{check_ramsey_witness, check_ramsey_witness_journaled};

const WITNESS: &str = include_str!("../fixtures/exoo_g55_42.witness");

fn exoo_coloring() -> TwoColoring {
    let g1 = parse_witness(WITNESS).unwrap();
    let g2 = g1.complement();
    TwoColoring::new(42, g1.edges().to_vec(), g2.edges().to_vec()).unwrap()
}

#[test]
fn exoo_42_vertex_graph_is_a_valid_5_5_witness() {
    let c = exoo_coloring();
    let v = check_ramsey_witness(&c, 5, 5);
    assert!(v.color1_k_r_free, "color 1 must be K5-free");
    assert!(v.color2_k_s_free, "color 2 must be K5-free");
    assert!(v.is_witness());
    assert_eq!(v.lower_bound(), Some(43)); // R(5,5) >= 43
    println!(
        "exoo witness: n={} c1_edges={} c2_edges={} nodes1={} nodes2={} prunes1={} prunes2={}",
        v.n,
        c.color1().edge_count(),
        c.color2().edge_count(),
        v.color1_nodes,
        v.color2_nodes,
        v.color1_prunes,
        v.color2_prunes
    );
}

#[test]
fn exoo_journals_are_deterministic() {
    let c = exoo_coloring();
    let mut j1 = Journal::new();
    let mut j2 = Journal::new();
    let v1 = check_ramsey_witness_journaled(&c, 5, 5, &mut j1, &mut j2);
    let mut j3 = Journal::new();
    let mut j4 = Journal::new();
    let v2 = check_ramsey_witness_journaled(&c, 5, 5, &mut j3, &mut j4);
    assert_eq!(j1.render(), j3.render());
    assert_eq!(j2.render(), j4.render());
    assert_eq!(v1.color1_nodes, v2.color1_nodes);
    assert_eq!(v1.color2_nodes, v2.color2_nodes);
    assert!(!j1.render().is_empty());
    assert!(!j2.render().is_empty());
}

#[test]
fn exoo_color_classes_have_no_k5_and_measured_k4_status() {
    let c = exoo_coloring();
    let r1 = is_k_free(c.color1(), 5);
    let r2 = is_k_free(c.color2(), 5);
    assert!(r1.free && r2.free);
    // measured context (not pinned): does either color contain a K4?
    let k4_1 = is_k_free(c.color1(), 4);
    let k4_2 = is_k_free(c.color2(), 4);
    println!(
        "K4 status: color1 free={} (nodes={}) color2 free={} (nodes={})",
        k4_1.free, k4_1.nodes_visited, k4_2.free, k4_2.nodes_visited
    );
    // journal sanity on a small k
    let mut j = Journal::new();
    let rj = is_k_free_journaled(c.color1(), 2, &mut j);
    assert!(!rj.free, "428 edges: a K2 exists");
    let cl = rj.clique.unwrap();
    assert_eq!(cl.len(), 2);
    assert!(c.color1().is_adjacent(cl[0], cl[1]));
}
