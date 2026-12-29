use graph_theory::graph::{DirectedGraph, Graph};
use graph_theory::search::{is_topo_ordered, sort_forward_pointers, topological_dfs};

#[test]
fn orders_dag_and_rejects_cycle() {
    let mut graph = DirectedGraph::<()>::new(4);
    for (from, to) in [(3, 1), (1, 0), (3, 2), (2, 0)] {
        graph.insert_edge(from, to, ()).unwrap();
    }
    assert!(is_topo_ordered(&graph, &topological_dfs(&graph).unwrap()));

    graph.insert_edge(0, 3, ()).unwrap();
    assert_eq!(topological_dfs(&graph), None);
    assert_eq!(
        sort_forward_pointers(&[vec![Some(1)], vec![None]]),
        Some(vec![0, 1])
    );
    assert_eq!(sort_forward_pointers(&[vec![Some(1)], vec![Some(0)]]), None);
}
