use graph_theory::graph::{DirectedGraph, Graph};
use graph_theory::search::{NegativeCycle, bellman_ford};

#[test]
fn handles_negative_weights_and_cycles() {
    let mut graph = DirectedGraph::<f64>::new(3);
    for (from, to, w) in [(0, 1, 4.0), (0, 2, 5.0), (2, 1, -3.0)] {
        graph.insert_edge(from, to, w).unwrap();
    }
    let result = bellman_ford(&graph, 0).unwrap();
    assert_eq!(result.dist, [Some(0.0), Some(2.0), Some(5.0)]);

    graph.insert_edge(1, 2, 1.0).unwrap();
    assert_eq!(bellman_ford(&graph, 0), Err(NegativeCycle));
}
