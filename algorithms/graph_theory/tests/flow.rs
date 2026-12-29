use graph_theory::flow::{dinic, dinic_multi};
use graph_theory::graph::{DirectedGraph, Graph, INF};

#[test]
fn max_flow_equals_brute_force_min_cut() {
    let mut x = 7_u64;
    for _ in 0..3000 {
        let mut graph = DirectedGraph::<f64>::new(5);
        for a in 0..5 {
            for b in 0..5 {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                if a != b && (x >> 40).is_multiple_of(2) {
                    graph.insert_edge(a, b, ((x >> 20) % 10) as f64).unwrap();
                }
            }
        }
        let result = dinic(&graph, 0, 4);

        // Every subset holding the source but not the sink is a cut
        let best = (0..8_u32)
            .map(|mask| {
                let inside = |v: usize| v == 0 || (v < 4 && mask & (1 << (v - 1)) != 0);
                graph
                    .edges()
                    .filter(|e| inside(e.from()) && !inside(e.to()))
                    .map(|e| *e.weight)
                    .sum::<f64>()
            })
            .fold(INF, f64::min);
        assert_eq!(result.value, best);
        assert_eq!(result.cut_edges.iter().map(|e| e.weight).sum::<f64>(), best);

        // Flow is conserved at inner nodes and never exceeds capacity
        for v in 1..4 {
            let net: f64 = result
                .flows
                .iter()
                .map(|e| match () {
                    () if e.to() == v => e.weight,
                    () if e.from() == v => -e.weight,
                    () => 0.0,
                })
                .sum();
            assert_eq!(net, 0.0);
        }
        assert!(
            result
                .flows
                .iter()
                .all(|e| e.weight <= *graph.weight(e.from(), e.to()).unwrap())
        );
    }
}

#[test]
fn multi_source_multi_sink() {
    let mut graph = DirectedGraph::<f64>::new(4);
    graph.insert_edge(0, 2, 3.0).unwrap();
    graph.insert_edge(1, 2, 4.0).unwrap();
    graph.insert_edge(2, 3, 5.0).unwrap();

    assert_eq!(dinic_multi(&graph, &[0, 1], &[3]).value, 5.0);
    assert_eq!(dinic_multi(&graph, &[0, 1], &[2, 3]).value, 7.0);
    assert_eq!(dinic_multi(&graph, &[0], &[0]).value, INF);
}
