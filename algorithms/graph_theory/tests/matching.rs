use graph_theory::graph::{Graph, UndirectedGraph};
use graph_theory::matching::*;

#[test]
fn agrees_with_exhaustive_search() {
    let mut x = 3_u64;
    let mut random = move || {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        x >> 33
    };

    for _ in 0..3000 {
        let mut weighted = UndirectedGraph::<f64>::new(8);
        let mut unit = UndirectedGraph::<f64>::new(8);
        for left in 0..4 {
            for right in 4..8 {
                if random() % 2 == 0 {
                    let w = (random() % 20) as f64 / 10.0;
                    weighted.insert_edge(left, right, w).unwrap();
                    unit.insert_edge(left, right, 1.0).unwrap();
                }
            }
        }

        let best = matching_exhaustive(&weighted).unwrap().score;
        assert!((max_weight_matching(&weighted).unwrap().score - best).abs() < 1e-9);

        let most = matching_exhaustive(&unit).unwrap().len();
        assert_eq!(max_cardinality_matching(&unit).unwrap().len(), most);
    }
}

#[test]
fn rejects_odd_cycle() {
    let mut graph = UndirectedGraph::<f64>::new(3);
    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        graph.insert_edge(a, b, 1.0).unwrap();
    }
    assert_eq!(bipartite_labeling(&graph), None);
}
