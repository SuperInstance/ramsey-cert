//! Parsers for the canonical witness formats defined in
//! docs/WITNESS-FORMAT.md.
//!
//! Both formats are strict: exact magic line, exact `n <decimal>` line,
//! LF-only line endings, no blank lines, no comments, no carriage returns,
//! exactly one trailing newline, decimal ASCII integers without leading
//! zeros, and edge lines `<u> <v>` with exactly one space. Structural
//! validity (no loops, no multi-edges, canonical orientation and order)
//! is enforced by [`crate::graph::Graph::new`] and
//! [`crate::graph::TwoColoring::new`], and reported as
//! [`FormatError::Graph`] / [`FormatError::Coloring`].

use crate::graph::{ColorError, Graph, GraphError, TwoColoring, MAX_N};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// Empty input.
    Empty,
    /// The file does not end with a newline.
    NoTrailingNewline,
    /// A carriage return (`\r`) appears anywhere.
    CarriageReturn,
    /// The first line is not the expected magic.
    Magic {
        expected: &'static str,
        found: String,
    },
    /// A blank line inside the file.
    BlankLine { line: usize },
    /// Line 2 is not `n <decimal>`.
    BadVertexCount { line: usize },
    /// `n` exceeds [`MAX_N`].
    VertexCountTooLarge { line: usize, n: usize },
    /// An edge line is malformed.
    BadEdgeLine { line: usize, detail: String },
    /// A required section marker (`c1` / `c2`) is missing.
    MissingSection { expected: &'static str },
    /// A section marker appears more than once.
    DuplicateSection { found: &'static str },
    /// `c2` appears before `c1`.
    SectionOutOfOrder { found: &'static str },
    /// Structural graph violation.
    Graph(GraphError),
    /// Two-coloring violation (overlap or incomplete coverage).
    Coloring(ColorError),
}

const MAGIC_GRAPH: &str = "ramsey-witness 1";
const MAGIC_COLORING: &str = "ramsey-2color 1";

/// Parse a single-graph witness file (magic `ramsey-witness 1`).
pub fn parse_witness(text: &str) -> Result<Graph, FormatError> {
    let lines = tokenize(text)?;
    expect_magic(lines[0], MAGIC_GRAPH)?;
    let (n, _) = parse_n_line(lines[1], 2)?;
    let mut edges = Vec::new();
    for (i, line) in lines[2..].iter().enumerate() {
        edges.push(parse_edge_line(line, i + 3)?);
    }
    Graph::new(n, edges).map_err(FormatError::Graph)
}

/// Parse a two-coloring witness file (magic `ramsey-2color 1`, sections
/// `c1` then `c2`). The coloring must be full: disjoint and covering.
pub fn parse_two_coloring(text: &str) -> Result<TwoColoring, FormatError> {
    let lines = tokenize(text)?;
    expect_magic(lines[0], MAGIC_COLORING)?;
    let (n, _) = parse_n_line(lines[1], 2)?;
    let mut c1_start: Option<usize> = None;
    let mut c2_start: Option<usize> = None;
    for (i, line) in lines[2..].iter().enumerate() {
        let idx = i + 2;
        match *line {
            "c1" => {
                if c1_start.is_some() || c2_start.is_some() {
                    return Err(FormatError::DuplicateSection { found: "c1" });
                }
                c1_start = Some(idx);
            }
            "c2" => {
                if c1_start.is_none() {
                    return Err(FormatError::SectionOutOfOrder { found: "c2" });
                }
                if c2_start.is_some() {
                    return Err(FormatError::DuplicateSection { found: "c2" });
                }
                c2_start = Some(idx);
            }
            _ => {}
        }
    }
    let c1 = c1_start.ok_or(FormatError::MissingSection { expected: "c1" })?;
    let c2 = c2_start.ok_or(FormatError::MissingSection { expected: "c2" })?;
    let color1 = parse_edges_range(&lines, c1 + 1, c2)?;
    let color2 = parse_edges_range(&lines, c2 + 1, lines.len())?;
    TwoColoring::new(n, color1, color2).map_err(FormatError::Coloring)
}

fn tokenize(text: &str) -> Result<Vec<&str>, FormatError> {
    if text.is_empty() {
        return Err(FormatError::Empty);
    }
    if text.contains('\r') {
        return Err(FormatError::CarriageReturn);
    }
    if !text.ends_with('\n') {
        return Err(FormatError::NoTrailingNewline);
    }
    let mut lines: Vec<&str> = text.split('\n').collect();
    lines.pop(); // trailing "" produced by the final LF
    if lines.is_empty() || (lines.len() == 1 && lines[0].is_empty()) {
        // no content lines at all (e.g. a lone newline)
        return Err(FormatError::Empty);
    }
    for (i, l) in lines.iter().enumerate() {
        if l.is_empty() {
            return Err(FormatError::BlankLine { line: i + 1 });
        }
    }
    Ok(lines)
}

fn expect_magic(line: &str, expected: &'static str) -> Result<(), FormatError> {
    if line != expected {
        return Err(FormatError::Magic {
            expected,
            found: line.to_string(),
        });
    }
    Ok(())
}

fn parse_n_line(line: &str, lineno: usize) -> Result<(usize, usize), FormatError> {
    let rest = line
        .strip_prefix("n ")
        .ok_or(FormatError::BadVertexCount { line: lineno })?;
    let n = parse_dec(rest).ok_or(FormatError::BadVertexCount { line: lineno })? as usize;
    if n == 0 {
        return Err(FormatError::BadVertexCount { line: lineno });
    }
    if n > MAX_N {
        return Err(FormatError::VertexCountTooLarge { line: lineno, n });
    }
    Ok((n, lineno))
}

fn parse_edge_line(line: &str, lineno: usize) -> Result<(u32, u32), FormatError> {
    let bad = || FormatError::BadEdgeLine {
        line: lineno,
        detail: line.to_string(),
    };
    let mut it = line.split(' ');
    let a = it.next().ok_or_else(bad)?;
    let b = it.next().ok_or_else(bad)?;
    if it.next().is_some() {
        return Err(bad());
    }
    let u = parse_dec(a).ok_or_else(bad)?;
    let v = parse_dec(b).ok_or_else(bad)?;
    Ok((u, v))
}

fn parse_edges_range(
    lines: &[&str],
    start: usize,
    end: usize,
) -> Result<Vec<(u32, u32)>, FormatError> {
    let mut edges = Vec::new();
    for (k, line) in lines[start..end].iter().enumerate() {
        edges.push(parse_edge_line(line, start + k + 1)?);
    }
    Ok(edges)
}

/// Strict decimal ASCII: digits only, no sign, no leading zeros (the single
/// digit `0` is allowed), `u32` range.
fn parse_dec(s: &str) -> Option<u32> {
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes[0] == b'0' && bytes.len() > 1 {
        return None;
    }
    let mut v: u32 = 0;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        v = v.checked_mul(10)?.checked_add((b - b'0') as u32)?;
    }
    Some(v)
}
