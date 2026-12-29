use graph_theory::graph::{DirectedGraph, Graph};
use graph_theory::search::{NegativeCycle, bellman_ford, floyd_warshall};

#[test]
fn matches_bellman_ford_from_every_source() {
    let mut graph = DirectedGraph::<f64>::new(5);
    for (from, to, w) in [
        (0, 1, 4.0),
        (0, 2, 5.0),
        (2, 1, -3.0),
        (1, 3, 2.0),
        (3, 0, 1.0),
    ] {
        graph.insert_edge(from, to, w).unwrap();
    }

    let all = floyd_warshall(&graph).unwrap();
    for from in 0..5 {
        let single = bellman_ford(&graph, from).unwrap();
        for to in 0..5 {
            assert_eq!(all.dist(from, to), single.dist[to]);
        }
    }
    assert_eq!(all.path(0, 3), Some(vec![0, 2, 1, 3]));

    graph.insert_edge(1, 2, 1.0).unwrap();
    assert_eq!(floyd_warshall(&graph), Err(NegativeCycle));
}
