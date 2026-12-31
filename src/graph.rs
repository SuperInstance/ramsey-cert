//! Graph model: canonical undirected simple graphs and full two-colorings.
//!
//! A [`Graph`] is an undirected simple graph on `n` vertices labeled
//! `0..n`, stored as a canonically ordered edge list plus an adjacency
//! matrix. Canonical form (enforced by [`Graph::new`]):
//!
//! - `1 <= n <= MAX_N`;
//! - every edge is a pair `(u, v)` with `u < v` (canonical orientation);
//! - no loops (`u == v`), no multi-edges;
//! - the edge list is strictly increasing in lexicographic order.

use crate::fnv::fnv1a128_hex;

/// Maximum vertex count accepted by this crate. The searches are exponential
/// in `k`, but the adjacency storage is `O(n^2)`; 4096 keeps "small witness"
/// graphs (the published ones have at most a few hundred vertices) bounded
/// and the worst-case adjacency memory near 16 MiB.
pub const MAX_N: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// No vertices.
    ZeroVertices,
    /// More than [`MAX_N`] vertices.
    TooManyVertices(usize),
    /// Edge `(u, u)`: loops are forbidden.
    Loop(u32),
    /// Edge `(u, v)` with `u > v`: canonical orientation is `u < v`.
    Reversed(u32, u32),
    /// Edge list not strictly increasing lexicographically: a duplicate edge
    /// or an unsorted list.
    UnsortedOrDuplicate {
        previous: (u32, u32),
        current: (u32, u32),
    },
    /// Vertex index outside `0..n`.
    OutOfRange { vertex: u32, limit: usize },
}

#[derive(Debug, Clone)]
pub struct Graph {
    n: usize,
    edges: Vec<(u32, u32)>,
    adj: Vec<Vec<bool>>,
}

impl Graph {
    /// Build a graph, enforcing the canonical form. See the module docs.
    pub fn new(n: usize, edges: Vec<(u32, u32)>) -> Result<Graph, GraphError> {
        if n == 0 {
            return Err(GraphError::ZeroVertices);
        }
        if n > MAX_N {
            return Err(GraphError::TooManyVertices(n));
        }
        for w in edges.windows(2) {
            if w[1] <= w[0] {
                return Err(GraphError::UnsortedOrDuplicate {
                    previous: w[0],
                    current: w[1],
                });
            }
        }
        let mut adj = vec![vec![false; n]; n];
        for &(u, v) in &edges {
            if u == v {
                return Err(GraphError::Loop(u));
            }
            if u > v {
                return Err(GraphError::Reversed(u, v));
            }
            if u as usize >= n {
                return Err(GraphError::OutOfRange {
                    vertex: u,
                    limit: n,
                });
            }
            if v as usize >= n {
                return Err(GraphError::OutOfRange {
                    vertex: v,
                    limit: n,
                });
            }
            adj[u as usize][v as usize] = true;
            adj[v as usize][u as usize] = true;
        }
        Ok(Graph { n, edges, adj })
    }

    /// Vertex count.
    pub fn n(&self) -> usize {
        self.n
    }

    /// The canonical edge list (strictly increasing, `u < v`).
    pub fn edges(&self) -> &[(u32, u32)] {
        &self.edges
    }

    /// Number of edges.
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Adjacency test. Panics if `u` or `v` is outside `0..n` — that is a
    /// programming error, not a data error, and the search internals never
    /// do it.
    pub fn is_adjacent(&self, u: u32, v: u32) -> bool {
        self.adj[u as usize][v as usize]
    }

    /// Neighbors of `v` strictly greater than `v`, ascending.
    pub fn neighbors_above(&self, v: u32) -> Vec<u32> {
        let mut out = Vec::new();
        for w in (v + 1)..(self.n as u32) {
            if self.adj[v as usize][w as usize] {
                out.push(w);
            }
        }
        out
    }

    /// The complement within `K_n`: every non-edge becomes an edge, and the
    /// result is canonical by construction (generated in lexicographic
    /// order).
    pub fn complement(&self) -> Graph {
        let mut edges = Vec::with_capacity(self.n * (self.n - 1) / 2 - self.edges.len());
        for u in 0..self.n as u32 {
            for v in (u + 1)..(self.n as u32) {
                if !self.adj[u as usize][v as usize] {
                    edges.push((u, v));
                }
            }
        }
        Graph::new(self.n, edges)
            .expect("complement of a canonical graph is canonical by construction")
    }

    /// Canonical adjacency bytes, per docs/WITNESS-FORMAT.md section 4:
    /// ASCII decimal `n`, one LF, then `C(n,2)` bits `0`/`1` for the pairs
    /// `(i, j)` with `i < j`, row-major. No separators, no trailing LF.
    /// Length = len(ascii(n)) + 1 + C(n, 2).
    pub fn canonical_adjacency_bytes(&self) -> Vec<u8> {
        let mut out = format!("{}\n", self.n).into_bytes();
        for i in 0..self.n as u32 {
            for j in (i + 1)..(self.n as u32) {
                out.push(if self.adj[i as usize][j as usize] {
                    b'1'
                } else {
                    b'0'
                });
            }
        }
        out
    }

    /// FNV-1a-128 fingerprint (non-cryptographic) of the canonical adjacency
    /// bytes — the pinned-golden form used in tests and reports.
    pub fn fingerprint_hex(&self) -> String {
        fnv1a128_hex(&self.canonical_adjacency_bytes())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorError {
    /// One of the color classes is not a canonical graph.
    Graph(GraphError),
    /// An edge carries both colors.
    Overlap((u32, u32)),
    /// The coloring does not cover every edge of `K_n`.
    Incomplete { colored: usize, expected: usize },
}

/// A full two-coloring of `K_n`: color 1 and color 2 are edge-disjoint and
/// together they carry every edge of `K_n`. This is exactly the input a
/// Ramsey lower-bound witness needs.
#[derive(Debug, Clone)]
pub struct TwoColoring {
    n: usize,
    color1: Graph,
    color2: Graph,
}

impl TwoColoring {
    /// Build a full two-coloring, validating disjointness and completeness.
    pub fn new(
        n: usize,
        color1: Vec<(u32, u32)>,
        color2: Vec<(u32, u32)>,
    ) -> Result<TwoColoring, ColorError> {
        let g1 = Graph::new(n, color1).map_err(ColorError::Graph)?;
        let g2 = Graph::new(n, color2).map_err(ColorError::Graph)?;
        use std::cmp::Ordering;
        let (e1, e2) = (g1.edges(), g2.edges());
        let mut i = 0usize;
        let mut j = 0usize;
        let mut colored = 0usize;
        let mut overlap: Option<(u32, u32)> = None;
        while i < e1.len() && j < e2.len() {
            match e1[i].cmp(&e2[j]) {
                Ordering::Less => {
                    i += 1;
                    colored += 1;
                }
                Ordering::Greater => {
                    j += 1;
                    colored += 1;
                }
                Ordering::Equal => {
                    if overlap.is_none() {
                        overlap = Some(e1[i]);
                    }
                    i += 1;
                    j += 1;
                }
            }
        }
        colored += (e1.len() - i) + (e2.len() - j);
        if let Some(o) = overlap {
            return Err(ColorError::Overlap(o));
        }
        let expected = n * (n - 1) / 2;
        if colored != expected {
            return Err(ColorError::Incomplete { colored, expected });
        }
        Ok(TwoColoring {
            n,
            color1: g1,
            color2: g2,
        })
    }

    /// Vertex count.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Color-1 graph.
    pub fn color1(&self) -> &Graph {
        &self.color1
    }

    /// Color-2 graph.
    pub fn color2(&self) -> &Graph {
        &self.color2
    }
}
