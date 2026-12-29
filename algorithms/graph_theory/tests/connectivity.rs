use graph_theory::graph::{Graph, UndirectedGraph};
use graph_theory::search::{connected_components, find_articulation_points, find_bridges};

fn count<G: graph_theory::graph::Undirected>(graph: &G) -> usize {
    connected_components(graph)
        .iter()
        .max()
        .map_or(0, |&id| id + 1)
}

#[test]
fn matches_brute_force_on_all_five_node_graphs() {
    let pairs: Vec<(usize, usize)> = (0..5)
        .flat_map(|a| (a + 1..5).map(move |b| (a, b)))
        .collect();

    for mask in 0..1_u32 << pairs.len() {
        let mut graph = UndirectedGraph::<()>::new(5);
        for (i, &(a, b)) in pairs.iter().enumerate() {
            if mask & (1 << i) != 0 {
                graph.insert_edge(a, b, ()).unwrap();
            }
        }
        let base = count(&graph);

        let bridges = find_bridges(&graph);
        for &(a, b) in &pairs {
            if !graph.contains_edge(a, b) {
                continue;
            }
            let mut copy = graph.clone();
            copy.remove_edge(a, b);
            let found = bridges.contains(&(a, b)) || bridges.contains(&(b, a));
            assert_eq!(found, count(&copy) > base, "mask {mask}, edge {a}-{b}");
        }

        let cuts = find_articulation_points(&graph);
        for node in 0..5 {
            let mut copy = graph.clone();
            for other in 0..5 {
                copy.remove_edge(node, other);
            }
            // The removed node stays behind as its own extra component
            let expected = count(&copy) - 1 > base;
            assert_eq!(cuts.contains(&node), expected, "mask {mask}, node {node}");
        }
    }
}
