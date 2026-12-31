//! Cross-check against Kejriwal's small-ramsey-lean witness encoding.
//!
//! `fixtures/lean_Exoo_R5_5.lean` is the Lean file from
//! github.com/mayankkejriwal/small-ramsey-lean
//! (SmallRamsey/Witnesses/Exoo_R5_5.lean), which kernel-proves
//! `42 < ramsey 5 5` on a relabeled, color-swapped copy of Exoo's g55.42
//! (per the file header: vertex i of the Lean file is vertex perm[i] of the
//! source matrix, and the two colors are swapped). This test (a) re-derives
//! the graph from the Lean rows, (b) checks entry-by-entry that it equals
//! the Exoo matrix under the stated permutation and color swap, and (c)
//! re-runs the (5,5) verdict on the Lean encoding — agreement with the
//! kernel-checked theorem is required.

use ramsey_cert::format::parse_witness;
use ramsey_cert::graph::{Graph, TwoColoring};
use ramsey_cert::ramsey::check_ramsey_witness;

const LEAN: &str = include_str!("../fixtures/lean_Exoo_R5_5.lean");
const MATRIX: &str = include_str!("../fixtures/exoo_g55_42.matrix.txt");
const WITNESS: &str = include_str!("../fixtures/exoo_g55_42.witness");

fn extract_ints(text: &str, marker: &str) -> Vec<u64> {
    let i = text.find(marker).expect("marker present");
    let after = &text[i + marker.len()..];
    let open = after.find('[').expect("'[' after marker");
    let start = i + marker.len() + open + 1;
    let close = text[start..].find(']').expect("']' in list");
    let seg = &text[start..start + close];
    seg.split([',', ' '])
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u64>().expect("integer in list"))
        .collect()
}

#[test]
fn lean_encoding_matches_exoo_matrix_entry_by_entry() {
    let rows = extract_ints(LEAN, "rows : List");
    let perm = extract_ints(LEAN, "perm = ");
    assert_eq!(rows.len(), 42);
    assert_eq!(perm.len(), 42);
    assert!(
        rows.iter().all(|&r| r < (1u64 << 42)),
        "rows fit 42-bit masks"
    );
    let mut sorted = perm.clone();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        (0..42u64).collect::<Vec<_>>(),
        "perm is a permutation"
    );

    let mrows: Vec<&str> = MATRIX.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(mrows.len(), 42);

    // The Lean encoding is lower-triangular: bit j of rows[i] (j < i) says
    // whether i and j are adjacent, and only bits below the diagonal are
    // read (SmallRamsey/RamseyWitness.lean header: "every list of numbers
    // describes some simple graph; no symmetry check is needed").
    let mut lean_edges = Vec::new();
    for u in 0..42usize {
        for (v, &row) in rows.iter().enumerate().skip(u + 1) {
            if (row >> u) & 1 == 1 {
                lean_edges.push((u as u32, v as u32));
            }
        }
    }
    let mut lean_adj = vec![vec![false; 42]; 42];
    for &(u, v) in &lean_edges {
        lean_adj[u as usize][v as usize] = true;
        lean_adj[v as usize][u as usize] = true;
    }

    // entry-by-entry: lean_edge(i,j) == !matrix[perm[i]][perm[j]]
    // (relabeled by perm, colors swapped)
    let mut agreement = 0usize;
    for i in 0..42usize {
        for j in (i + 1)..42 {
            let pi = perm[i] as usize;
            let pj = perm[j] as usize;
            let src_one = mrows[pi].as_bytes()[pj] == b'1';
            assert_eq!(
                lean_adj[i][j], !src_one,
                "disagreement at lean ({}, {})",
                i, j
            );
            agreement += 1;
        }
    }
    assert_eq!(agreement, 861);
    println!(
        "lean crosscheck: {} pairs agree entry-by-entry under perm + color swap",
        agreement
    );

    // verdict on the Lean encoding must agree with the kernel-checked theorem
    let lean_g1 = Graph::new(42, lean_edges).unwrap();
    let lean_g2 = lean_g1.complement();
    let coloring =
        TwoColoring::new(42, lean_g1.edges().to_vec(), lean_g2.edges().to_vec()).unwrap();
    let v = check_ramsey_witness(&coloring, 5, 5);
    assert!(v.is_witness(), "Lean encoding must also be a (5,5) witness");

    // and the original fixture agrees too
    let orig = parse_witness(WITNESS).unwrap();
    let orig_coloring = TwoColoring::new(
        42,
        orig.edges().to_vec(),
        orig.complement().edges().to_vec(),
    )
    .unwrap();
    let v_orig = check_ramsey_witness(&orig_coloring, 5, 5);
    assert!(v_orig.is_witness());
}

#[test]
fn lean_file_states_the_kernel_checked_theorems() {
    assert!(LEAN.contains("theorem noClique"));
    assert!(LEAN.contains("theorem noIndep"));
    assert!(LEAN.contains("42 < ramsey 5 5"));
    assert!(LEAN.contains("decide +kernel"));
}
