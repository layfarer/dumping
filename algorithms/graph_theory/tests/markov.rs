use graph_theory::graph::{DirectedGraph, Graph};
use graph_theory::markov::*;
use rand::{SeedableRng, rngs::StdRng};

#[test]
fn walk_and_estimate() {
    let mut graph = DirectedGraph::<f64>::new(2);
    for (from, to, p) in [(0, 0, 0.9), (0, 1, 0.1), (1, 0, 0.5), (1, 1, 0.5)] {
        graph.insert_edge(from, to, p).unwrap();
    }

    // The stationary distribution is [5/6, 1/6]
    let mut v = vec![0.0, 1.0];
    for _ in 0..100 {
        v = step_distribution(&graph, &v);
    }
    assert!((v[0] - 5.0 / 6.0).abs() < 1e-9);

    let mut rng = StdRng::seed_from_u64(1);
    let walk = random_walk(&graph, 0, 100_000, &mut rng).unwrap();
    let walks = vec![walk];
    let estimated = estimate_graph(&walks);
    assert!((estimated.weight(0, 1).unwrap() - 0.1).abs() < 0.01);
    assert_eq!(estimate_start(&walks)[0], 1.0);
}
