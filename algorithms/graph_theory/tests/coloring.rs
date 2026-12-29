use graph_theory::coloring::*;
use graph_theory::graph::{Graph, UndirectedGraph};

#[test]
fn matches_brute_force() {
    let mut x = 11_u64;
    for _ in 0..1500 {
        let mut graph = UndirectedGraph::<()>::new(6);
        for a in 0..6 {
            for b in a + 1..6 {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                if (x >> 40).is_multiple_of(2) {
                    graph.insert_edge(a, b, ()).unwrap();
                }
            }
        }

        // Smallest k for which some base-k assignment is valid
        let chromatic = (1..=6_usize)
            .find(|&k| {
                (0..k.pow(6)).any(|code| {
                    let colors: Vec<usize> = (0..6).map(|i| code / k.pow(i) % k).collect();
                    is_valid_coloring(&graph, &colors)
                })
            })
            .unwrap();

        assert_eq!(chromatic_number(&graph), Some(chromatic));
        for k in 0..=6 {
            let result = k_coloring(&graph, k);
            assert_eq!(result.is_some(), k >= chromatic);
            assert!(
                result.is_none_or(|c| is_valid_coloring(&graph, &c) && c.iter().all(|&v| v < k))
            );
        }
        assert!(is_valid_coloring(&graph, &greedy_coloring(&graph).unwrap()));
    }
}
