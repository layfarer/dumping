use graph_theory::cliques::*;
use graph_theory::graph::{Graph, NodeId, UndirectedGraph};

#[test]
fn matches_brute_force() {
    let mut x = 5_u64;
    for round in 0..2000 {
        let mut graph = UndirectedGraph::<f64>::new(7);
        for a in 0..7 {
            for b in a + 1..7 {
                x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                // Every third graph is forced to be bipartite
                let same_side = a % 2 == b % 2;
                if (x >> 40).is_multiple_of(2) && !(round % 3 == 0 && same_side) {
                    graph.insert_edge(a, b, 1.0).unwrap();
                }
            }
        }

        let subsets: Vec<Vec<NodeId>> = (0..1_u32 << 7)
            .map(|mask| (0..7).filter(|&v| mask & (1 << v) != 0).collect())
            .collect();
        let largest = |ok: &dyn Fn(&[NodeId]) -> bool| {
            subsets
                .iter()
                .filter(|s| ok(s))
                .map(Vec::len)
                .max()
                .unwrap()
        };
        let smallest_cover = subsets
            .iter()
            .filter(|s| is_vertex_cover(&graph, s))
            .map(Vec::len)
            .min()
            .unwrap();

        let clique = maximum_clique(&graph);
        assert!(is_clique(&graph, &clique));
        assert_eq!(clique.len(), largest(&|s| is_clique(&graph, s)));

        let independent = maximum_independent_set(&graph);
        assert!(is_independent_set(&graph, &independent));
        assert_eq!(
            independent.len(),
            largest(&|s| is_independent_set(&graph, s))
        );

        let cover = minimum_vertex_cover(&graph);
        assert!(is_vertex_cover(&graph, &cover));
        assert_eq!(cover.len(), smallest_cover);

        let approx = approx_vertex_cover(&graph);
        assert!(is_vertex_cover(&graph, &approx) && approx.len() <= 2 * smallest_cover);

        if let Some(cover) = bipartite_vertex_cover(&graph) {
            assert!(is_vertex_cover(&graph, &cover));
            assert_eq!(cover.len(), smallest_cover);
        }

        // Maximal cliques are distinct and none extends another
        let all = maximal_cliques(&graph);
        for (i, a) in all.iter().enumerate() {
            assert!(is_clique(&graph, a));
            assert!(
                all.iter()
                    .enumerate()
                    .all(|(j, b)| i == j || !a.iter().all(|v| b.contains(v)))
            );
        }
        let expected = subsets
            .iter()
            .filter(|s| !s.is_empty() && is_clique(&graph, s))
            .filter(|s| {
                (0..7).all(|v| s.contains(&v) || !s.iter().all(|&u| graph.contains_edge(u, v)))
            })
            .count();
        assert_eq!(all.len(), expected);
    }
}
