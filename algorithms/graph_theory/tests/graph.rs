use graph_theory::graph::{DirectedGraph, Graph, NodeOutOfRange, UndirectedGraph};
use graph_theory::search::bfs;

#[test]
fn directed() {
    let mut graph = DirectedGraph::new(3);
    graph.insert_edge(0, 1, 5).unwrap();
    graph.insert_edge(2, 1, 7).unwrap();

    let incoming: Vec<_> = graph.in_neighbors(1).collect();
    assert_eq!(incoming, [(0, &5), (2, &7)]);
    assert_eq!(bfs(&graph, 0), [0, 1]);
    assert_eq!(graph.insert_edge(0, 9, 1), Err(NodeOutOfRange(9)));
    assert_eq!(graph.remove_edge(0, 1), Some(5));
    assert_eq!(graph.in_neighbors(1).count(), 1);
}

#[test]
fn undirected() {
    let mut graph = UndirectedGraph::new(3);
    graph.insert_edge(0, 1, 5).unwrap();
    graph.insert_edge(1, 2, 3).unwrap();
    assert_eq!(graph.insert_edge(2, 2, 1), Ok(None));
    assert_eq!(graph.insert_edge(2, 2, 4), Ok(Some(1)));

    assert_eq!(graph.edges().count(), 3);
    assert_eq!(bfs(&graph, 2), [2, 1, 0]);
    assert_eq!(graph.remove_edge(1, 0), Some(5));
    assert!(!graph.contains_edge(0, 1));
}
