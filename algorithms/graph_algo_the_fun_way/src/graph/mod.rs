mod directed;
mod edge;
mod generators;
mod matrix;
mod metrics;
mod paths;
mod traits;
mod undirected;

pub use directed::{DNode, DirectedGraph};
pub use edge::Edge;
pub use generators::{make_grid_graph, make_grid_with_obstacles};
pub use matrix::{DirectedMatrixGraph, MatrixGraph, UndirectedMatrixGraph};
pub use metrics::{average_clustering_coefficient, clustering_coefficient, diameter};
pub use paths::{reconstruct_path, valid_edge_path, valid_last_path, valid_path};
pub use traits::{Directed, Graph, NodeOutOfRange, Undirected};
pub use undirected::{UNode, UndirectedGraph};

/// Shared "no edge" or "unreachable" sentinel value.
pub const INF: f64 = f64::INFINITY;
pub type NodeId = usize;
