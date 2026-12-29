//! Maximum flow and minimum cut with Dinic's algorithm.

use std::collections::VecDeque;

use crate::graph::{Edge, Graph, INF, NodeId};

/// Residual capacities at or below this are treated as zero.
const EPS: f64 = 1e-9;

#[derive(Debug, Clone, PartialEq)]
pub struct MaxFlow {
    /// Total flow, `INF` if it is unbounded.
    pub value: f64,
    /// Edges carrying positive flow, weighted by that flow. Empty if unbounded.
    pub flows: Vec<Edge<f64>>,
    /// Source side of a minimum cut. Empty if unbounded.
    pub source_side: Vec<NodeId>,
    /// Edges crossing the cut, weighted by capacity. Empty if unbounded.
    pub cut_edges: Vec<Edge<f64>>,
}

struct Arc {
    to: NodeId,
    cap: f64,   // remaining capacity
    rev: usize, // index of the paired arc in `arcs[to]`
}

struct Residual {
    arcs: Vec<Vec<Arc>>,
    level: Vec<Option<usize>>, // BFS distance from the source
    next: Vec<usize>,          // first arc still worth trying
}

impl Residual {
    fn add_edge(&mut self, from: NodeId, to: NodeId, cap: f64) {
        let forward = self.arcs[from].len();
        let backward = self.arcs[to].len();
        self.arcs[from].push(Arc {
            to,
            cap,
            rev: backward,
        });
        // The reverse arc lets a later path undo this flow
        self.arcs[to].push(Arc {
            to: from,
            cap: 0.0,
            rev: forward,
        });
    }

    /// BFS over arcs accepted by `usable`, recording levels.
    fn bfs(&mut self, source: NodeId, usable: impl Fn(f64) -> bool) {
        self.level.fill(None);
        self.level[source] = Some(0);
        let mut queue = VecDeque::from([(source, 0)]);

        while let Some((node, depth)) = queue.pop_front() {
            for arc in &self.arcs[node] {
                if usable(arc.cap) && self.level[arc.to].is_none() {
                    self.level[arc.to] = Some(depth + 1);
                    queue.push_back((arc.to, depth + 1));
                }
            }
        }
    }

    /// Pushes up to `limit` along level-increasing arcs. Returns the amount.
    fn dfs(&mut self, node: NodeId, sink: NodeId, limit: f64) -> f64 {
        if node == sink {
            return limit;
        }
        while self.next[node] < self.arcs[node].len() {
            let i = self.next[node];
            let Arc { to, cap, rev } = self.arcs[node][i];
            if cap > EPS && self.level[to] == self.level[node].map(|d| d + 1) {
                let pushed = self.dfs(to, sink, limit.min(cap));
                if pushed > EPS {
                    self.arcs[node][i].cap -= pushed;
                    self.arcs[to][rev].cap += pushed;
                    return pushed;
                }
            }
            // Dead end: never try this arc again in the current phase
            self.next[node] += 1;
        }
        0.0
    }
}

/// Dinic's algorithm, O(V^2 * E). Edge weights are capacities.
///
/// # Panics
/// Panics if `source == sink`, either is out of range, or a capacity is
/// negative or NaN.
#[must_use]
pub fn dinic<G>(graph: &G, source: NodeId, sink: NodeId) -> MaxFlow
where
    G: Graph,
    G::Weight: Copy + Into<f64>,
{
    let n = graph.num_nodes();
    assert!(
        source < n && sink < n && source != sink,
        "invalid source or sink"
    );

    let mut net = Residual {
        arcs: (0..n).map(|_| Vec::new()).collect(),
        level: vec![None; n],
        next: vec![0; n],
    };
    // (from, arc index, capacity) of every input edge
    let mut originals = Vec::new();
    for from in 0..n {
        for (to, &weight) in graph.neighbors(from) {
            let cap: f64 = weight.into();
            assert!(cap >= 0.0, "capacities must be non-negative");
            originals.push((from, net.arcs[from].len(), cap));
            net.add_edge(from, to, cap);
        }
    }

    // A path made only of infinite edges means the flow is unbounded
    net.bfs(source, |cap| cap == INF);
    if net.level[sink].is_some() {
        return MaxFlow {
            value: INF,
            flows: Vec::new(),
            source_side: Vec::new(),
            cut_edges: Vec::new(),
        };
    }

    let mut value = 0.0;
    loop {
        // Phase: build the level graph, then saturate it
        net.bfs(source, |cap| cap > EPS);
        if net.level[sink].is_none() {
            break;
        }
        net.next.fill(0);
        loop {
            let pushed = net.dfs(source, sink, INF);
            if pushed <= EPS {
                break;
            }
            value += pushed;
        }
    }

    // Nodes still reachable from the source form one side of the cut
    let reachable = |v: NodeId| net.level[v].is_some();
    let mut flows = Vec::new();
    let mut cut_edges = Vec::new();
    for (from, i, cap) in originals {
        let arc = &net.arcs[from][i];
        // The reverse arc holds exactly the flow sent forward
        let flow = net.arcs[arc.to][arc.rev].cap;
        if flow > EPS {
            flows.push(Edge::new(from, arc.to, flow));
        }
        if reachable(from) && !reachable(arc.to) && cap > EPS {
            cut_edges.push(Edge::new(from, arc.to, cap));
        }
    }

    MaxFlow {
        value,
        flows,
        source_side: (0..n).filter(|&v| reachable(v)).collect(),
        cut_edges,
    }
}

/// Adds a super source with infinite edges to every source.
///
/// # Panics
/// Panics if a source is out of range.
pub fn augment_multisource_graph<G>(graph: &mut G, sources: &[NodeId]) -> NodeId
where
    G: Graph<Weight = f64>,
{
    let super_source = graph.insert_node();
    for &source in sources {
        graph
            .insert_edge(super_source, source, INF)
            .expect("source out of range");
    }
    super_source
}

/// Adds a super sink with infinite edges from every sink.
///
/// # Panics
/// Panics if a sink is out of range.
pub fn augment_multisink_graph<G>(graph: &mut G, sinks: &[NodeId]) -> NodeId
where
    G: Graph<Weight = f64>,
{
    let super_sink = graph.insert_node();
    for &sink in sinks {
        graph
            .insert_edge(sink, super_sink, INF)
            .expect("sink out of range");
    }
    super_sink
}

/// Max flow from all `sources` to all `sinks`, leaving `graph` untouched.
/// The super nodes may appear in the result with indices `>= num_nodes`.
#[must_use]
pub fn dinic_multi<G>(graph: &G, sources: &[NodeId], sinks: &[NodeId]) -> MaxFlow
where
    G: Graph<Weight = f64> + Clone,
{
    let mut augmented = graph.clone();
    let source = augment_multisource_graph(&mut augmented, sources);
    let sink = augment_multisink_graph(&mut augmented, sinks);
    dinic(&augmented, source, sink)
}
