use graph_theory::graph::{Graph, UndirectedGraph, make_grid_graph};
use graph_theory::mst::{kruskal, prim, randomized_kruskal, single_linkage_clustering};

#[test]
fn prim_and_kruskal_agree() {
    let mut graph = UndirectedGraph::<u32>::new(4);
    for (a, b, w) in [(0, 1, 4), (0, 2, 1), (2, 1, 2), (1, 3, 5), (2, 3, 8)] {
        graph.insert_edge(a, b, w).unwrap();
    }
    let total =
        |tree: Vec<graph_theory::graph::Edge<u32>>| tree.iter().map(|e| e.weight).sum::<u32>();
    assert_eq!(total(prim(&graph).unwrap()), 8);
    assert_eq!(total(kruskal(&graph).unwrap()), 8);

    graph.insert_node();
    assert!(prim(&graph).is_none() && kruskal(&graph).is_none());
}

#[test]
fn maze_and_clustering_span_everything() {
    let maze = randomized_kruskal(&make_grid_graph(5, 4), &mut rand::rng());
    assert_eq!(maze.len(), 19);

    let links = single_linkage_clustering(&[(0.0, 0.0), (10.0, 0.0), (1.0, 0.0)]);
    let pairs: Vec<_> = links.iter().map(|l| (l.from(), l.to())).collect();
    assert_eq!(pairs, [(0, 2), (1, 2)]);
}
