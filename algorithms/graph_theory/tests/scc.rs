use graph_theory::graph::{DirectedGraph, Graph};
use graph_theory::search::{bfs, is_strongly_connected, kosaraju, tarjan};

#[test]
fn kosaraju_and_tarjan_match_brute_force() {
    let pairs: Vec<(usize, usize)> = (0..4)
        .flat_map(|a| (0..4).filter(move |&b| a != b).map(move |b| (a, b)))
        .collect();

    for mask in 0..1_u32 << pairs.len() {
        let mut graph = DirectedGraph::<()>::new(4);
        for (i, &(a, b)) in pairs.iter().enumerate() {
            if mask & (1 << i) != 0 {
                graph.insert_edge(a, b, ()).unwrap();
            }
        }

        let first = kosaraju(&graph);
        let mut second = tarjan(&graph);
        // Tarjan uses the opposite component order
        second.reverse();

        for components in [&first, &second] {
            let mut id = [usize::MAX; 4];
            for (i, component) in components.iter().enumerate() {
                assert!(is_strongly_connected(&graph, component));
                for &node in component {
                    id[node] = i;
                }
            }
            // Same component exactly when both reach each other
            for &(a, b) in &pairs {
                let mutual = bfs(&graph, a).contains(&b) && bfs(&graph, b).contains(&a);
                assert_eq!(id[a] == id[b], mutual, "mask {mask}");
            }
            // Topological order: no edge points to an earlier component
            assert!(
                graph.edges().all(|e| id[e.from()] <= id[e.to()]),
                "mask {mask}"
            );
        }
    }
}
