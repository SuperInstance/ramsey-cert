//! Golden pins for the Exoo (5,5) witness fixture.
//!
//! Fixture chain: `fixtures/exoo_g55_42.matrix.txt` is the published Exoo
//! adjacency matrix (sha256
//! 36ba90fb6727c9a876ecc127d8acbe9b9bf07a5b0925364a1b2f46f6e15052aa,
//! matching `witnesses/exoo/SHA256SUMS` in
//! github.com/mayankkejriwal/small-ramsey-lean). `fixtures/exoo_g55_42.witness`
//! is the canonical-format conversion of that matrix (color 1 = matrix '1'
//! entries), re-derived and compared edge-by-edge below.

use ramsey_cert::fnv::fnv1a128_hex;
use ramsey_cert::format::parse_witness;

const WITNESS: &str = include_str!("../fixtures/exoo_g55_42.witness");
const MATRIX: &str = include_str!("../fixtures/exoo_g55_42.matrix.txt");

/// Pinned fingerprint: FNV-1a-128 (non-cryptographic) over the canonical
/// adjacency bytes of the witness color-1 graph.
const GOLDEN_FINGERPRINT: &str = "07812537712a421128404896676f24d7";
/// Pinned fingerprint of the witness file's own bytes.
const GOLDEN_FILE_FINGERPRINT: &str = "a3289b214642b50951c2c5babe2f8cd8";

#[test]
fn exoo_witness_graph_shape() {
    let g = parse_witness(WITNESS).unwrap();
    assert_eq!(g.n(), 42);
    assert_eq!(g.edge_count(), 428);
    assert_eq!(g.canonical_adjacency_bytes().len(), 3 + 42 * 41 / 2); // 864
}

#[test]
fn exoo_witness_fingerprint_is_pinned() {
    let g = parse_witness(WITNESS).unwrap();
    assert_eq!(g.fingerprint_hex(), GOLDEN_FINGERPRINT);
    // determinism: same bytes, same fingerprint
    assert_eq!(g.fingerprint_hex(), g.fingerprint_hex());
    assert_eq!(
        fnv1a128_hex(&g.canonical_adjacency_bytes()),
        GOLDEN_FINGERPRINT
    );
}

#[test]
fn witness_file_fingerprint_is_pinned() {
    assert_eq!(fnv1a128_hex(WITNESS.as_bytes()), GOLDEN_FILE_FINGERPRINT);
}

#[test]
fn witness_file_is_faithful_conversion_of_published_matrix() {
    let g = parse_witness(WITNESS).unwrap();
    let rows: Vec<&str> = MATRIX.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(rows.len(), 42);
    let mut expected = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), 42);
        assert_eq!(row.as_bytes()[i], b'0', "zero diagonal at {}", i);
        for j in (i + 1)..42 {
            if row.as_bytes()[j] == b'1' {
                expected.push((i as u32, j as u32));
            }
        }
    }
    assert_eq!(g.edges(), expected.as_slice());
    // symmetry of the source matrix (integrity of the published file)
    for i in 0..42 {
        for j in 0..42 {
            assert_eq!(
                rows[i].as_bytes()[j],
                rows[j].as_bytes()[i],
                "asymmetric at ({}, {})",
                i,
                j
            );
        }
    }
}
