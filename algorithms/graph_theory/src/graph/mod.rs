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
pub use metrics::{average_clustering_coefficient, clustering_coefficient};
pub use paths::{is_valid_edge_path, is_valid_last_path, is_valid_path, reconstruct_path};
pub use traits::{Directed, Graph, NodeId, NodeOutOfRange, Undirected};
pub use undirected::{UNode, UndirectedGraph};

/// Shared "no edge" or "unreachable" value.
pub const INF: f64 = f64::INFINITY;
