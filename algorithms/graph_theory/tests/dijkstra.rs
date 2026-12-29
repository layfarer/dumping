use graph_theory::graph::{DirectedGraph, Graph, reconstruct_path};
use graph_theory::search::dijkstra;

#[test]
fn prefers_cheaper_path_over_fewer_edges() {
    let mut graph = DirectedGraph::<u32>::new(4);
    for (from, to, w) in [(0, 2, 10), (0, 1, 3), (1, 2, 4)] {
        graph.insert_edge(from, to, w).unwrap();
    }

    let result = dijkstra(&graph, 0);
    assert_eq!(result.dist, [Some(0.0), Some(3.0), Some(7.0), None]);
    assert_eq!(reconstruct_path(&result.last, 2), Some(vec![0, 1, 2]));
}
