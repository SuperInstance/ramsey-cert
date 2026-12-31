//! Canonical witness format parser tests: acceptances and rejections.

use ramsey_cert::format::{parse_two_coloring, parse_witness, FormatError};
use ramsey_cert::graph::{ColorError, GraphError};

fn good_graph() -> &'static str {
    "ramsey-witness 1\nn 4\n0 1\n0 2\n1 2\n2 3\n"
}

#[test]
fn parses_minimal_graph() {
    let g = parse_witness("ramsey-witness 1\nn 1\n").unwrap();
    assert_eq!(g.n(), 1);
    assert_eq!(g.edge_count(), 0);
}

#[test]
fn parses_small_graph() {
    let g = parse_witness(good_graph()).unwrap();
    assert_eq!(g.n(), 4);
    assert_eq!(g.edge_count(), 4);
    assert!(g.is_adjacent(0, 1));
    assert!(g.is_adjacent(2, 3));
    assert!(!g.is_adjacent(0, 3));
}

#[test]
fn rejects_wrong_magic() {
    match parse_witness("ramsey-witness 2\nn 1\n") {
        Err(FormatError::Magic { expected, .. }) => assert_eq!(expected, "ramsey-witness 1"),
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_carriage_returns() {
    match parse_witness("ramsey-witness 1\r\nn 1\r\n") {
        Err(FormatError::CarriageReturn) => {}
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_missing_trailing_newline() {
    match parse_witness("ramsey-witness 1\nn 1") {
        Err(FormatError::NoTrailingNewline) => {}
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_blank_line() {
    match parse_witness("ramsey-witness 1\n\nn 1\n") {
        Err(FormatError::BlankLine { line }) => assert_eq!(line, 2),
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_empty_input() {
    assert!(matches!(parse_witness(""), Err(FormatError::Empty)));
    assert!(matches!(parse_witness("\n"), Err(FormatError::Empty)));
}

#[test]
fn rejects_bad_vertex_count() {
    for bad in [
        "ramsey-witness 1\nn 0\n",   // zero vertices
        "ramsey-witness 1\nn 042\n", // leading zero
        "ramsey-witness 1\nn abc\n", // not decimal
        "ramsey-witness 1\nn\n",     // missing value
        "ramsey-witness 1\n42\n",    // missing 'n ' prefix
    ] {
        match parse_witness(bad) {
            Err(FormatError::BadVertexCount { .. }) => {}
            other => panic!("input {:?}: unexpected {:?}", bad, other),
        }
    }
}

#[test]
fn rejects_loop() {
    match parse_witness("ramsey-witness 1\nn 3\n0 0\n") {
        Err(FormatError::Graph(GraphError::Loop(0))) => {}
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_reversed_edge() {
    match parse_witness("ramsey-witness 1\nn 3\n1 0\n") {
        Err(FormatError::Graph(GraphError::Reversed(1, 0))) => {}
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_duplicate_and_unsorted_edges() {
    match parse_witness("ramsey-witness 1\nn 3\n0 1\n0 1\n") {
        Err(FormatError::Graph(GraphError::UnsortedOrDuplicate { .. })) => {}
        other => panic!("duplicate: unexpected {:?}", other),
    }
    match parse_witness("ramsey-witness 1\nn 3\n1 2\n0 1\n") {
        Err(FormatError::Graph(GraphError::UnsortedOrDuplicate { .. })) => {}
        other => panic!("unsorted: unexpected {:?}", other),
    }
}

#[test]
fn rejects_out_of_range_vertices() {
    match parse_witness("ramsey-witness 1\nn 2\n0 5\n") {
        Err(FormatError::Graph(GraphError::OutOfRange { .. })) => {}
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_malformed_edge_lines() {
    for bad in [
        "ramsey-witness 1\nn 3\n0\n",     // one token
        "ramsey-witness 1\nn 3\n0 1 2\n", // three tokens
        "ramsey-witness 1\nn 3\n0  1\n",  // double space
        "ramsey-witness 1\nn 3\n0\t1\n",  // tab separator
        "ramsey-witness 1\nn 3\n01 1\n",  // leading zero
    ] {
        match parse_witness(bad) {
            Err(FormatError::BadEdgeLine { .. }) => {}
            other => panic!("input {:?}: unexpected {:?}", bad, other),
        }
    }
}

#[test]
fn parses_full_two_coloring_of_k3() {
    let c = parse_two_coloring("ramsey-2color 1\nn 3\nc1\n0 1\n0 2\nc2\n1 2\n").unwrap();
    assert_eq!(c.n(), 3);
    assert_eq!(c.color1().edge_count(), 2);
    assert_eq!(c.color2().edge_count(), 1);
}

#[test]
fn rejects_two_coloring_overlap() {
    match parse_two_coloring("ramsey-2color 1\nn 3\nc1\n0 1\nc2\n0 1\n1 2\n") {
        Err(FormatError::Coloring(ColorError::Overlap((0, 1)))) => {}
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_two_coloring_incomplete() {
    // (0,2) uncolored
    match parse_two_coloring("ramsey-2color 1\nn 3\nc1\n0 1\nc2\n1 2\n") {
        Err(FormatError::Coloring(ColorError::Incomplete { colored, expected })) => {
            assert_eq!(colored, 2);
            assert_eq!(expected, 3);
        }
        other => panic!("unexpected: {:?}", other),
    }
}

#[test]
fn rejects_two_coloring_missing_or_misordered_sections() {
    match parse_two_coloring("ramsey-2color 1\nn 3\nc1\n0 1\n0 2\n1 2\n") {
        Err(FormatError::MissingSection { expected }) => assert_eq!(expected, "c2"),
        other => panic!("missing c2: unexpected {:?}", other),
    }
    match parse_two_coloring("ramsey-2color 1\nn 3\nc2\n0 1\nc1\n0 2\n1 2\n") {
        Err(FormatError::SectionOutOfOrder { .. }) => {}
        other => panic!("out of order: unexpected {:?}", other),
    }
    match parse_two_coloring("ramsey-2color 1\nn 3\nc1\n0 1\nc1\n0 2\nc2\n1 2\n") {
        Err(FormatError::DuplicateSection { found }) => assert_eq!(found, "c1"),
        other => panic!("duplicate c1: unexpected {:?}", other),
    }
}

#[test]
fn canonical_adjacency_bytes_shape() {
    let g = parse_witness("ramsey-witness 1\nn 3\n0 1\n1 2\n").unwrap();
    // ascii(n) + LF + upper-triangular bits for (0,1)=1,(0,2)=0,(1,2)=1
    assert_eq!(g.canonical_adjacency_bytes(), b"3\n101".to_vec());
}
