use graph_theory::graph::{DirectedGraph, Graph, INF, UndirectedGraph};
use graph_theory::tours::*;

fn permutations(n: usize) -> Vec<Vec<usize>> {
    (0..n.pow(n as u32))
        .map(|code| {
            (0..n)
                .map(|i| code / n.pow(i as u32) % n)
                .collect::<Vec<_>>()
        })
        .filter(|p| (0..n).all(|v| p.contains(&v)))
        .collect()
}

/// Brute force: can all edges be used once, starting anywhere?
fn has_trail(edges: &mut Vec<(usize, usize)>, at: Option<usize>, directed: bool) -> bool {
    if edges.is_empty() {
        return true;
    }
    (0..edges.len()).any(|i| {
        let (a, b) = edges.remove(i);
        let mut found = at.is_none_or(|v| v == a) && has_trail(edges, Some(b), directed);
        if !found && !directed {
            found = at.is_none_or(|v| v == b) && has_trail(edges, Some(a), directed);
        }
        edges.insert(i, (a, b));
        found
    })
}

#[test]
fn matches_brute_force() {
    let mut x = 9_u64;
    let mut random = move || {
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        x >> 33
    };
    let orders = permutations(5);

    for _ in 0..1000 {
        let mut directed = DirectedGraph::<f64>::new(5);
        let mut undirected = UndirectedGraph::<f64>::new(5);
        for a in 0..5 {
            for b in 0..5 {
                if a != b && random() % 3 == 0 {
                    directed.insert_edge(a, b, (random() % 9) as f64).unwrap();
                }
                if a < b && random() % 2 == 0 {
                    undirected.insert_edge(a, b, 1.0).unwrap();
                }
            }
        }

        let follows = |p: &[usize]| p.windows(2).all(|w| directed.contains_edge(w[0], w[1]));
        assert_eq!(
            hamiltonian_path(&directed).is_some(),
            orders.iter().any(|p| follows(p))
        );
        if let Some(path) = hamiltonian_path(&directed) {
            assert!(follows(&path));
        }

        let best = orders
            .iter()
            .map(|p| {
                (0..5)
                    .map(|i| {
                        directed
                            .weight(p[i], p[(i + 1) % 5])
                            .copied()
                            .unwrap_or(INF)
                    })
                    .sum::<f64>()
            })
            .fold(INF, f64::min);
        let exact = tsp_exact(&directed);
        assert_eq!(exact.as_ref().map_or(INF, |t| t.0), best);
        assert_eq!(hamiltonian_cycle(&directed).is_some(), best < INF);

        let pairs = |g: &mut dyn Iterator<Item = (usize, usize)>| g.collect::<Vec<_>>();
        let mut d = pairs(&mut directed.edges().map(|e| (e.from(), e.to())));
        let mut u = pairs(&mut undirected.edges().map(|e| (e.from(), e.to())));
        let walk = eulerian_path_directed(&directed);
        assert_eq!(walk.is_some(), has_trail(&mut d, None, true));
        let walk = eulerian_path_undirected(&undirected);
        assert_eq!(walk.is_some(), has_trail(&mut u, None, false));
        if let Some(walk) = walk.filter(|w| !w.is_empty()) {
            assert_eq!(walk.len(), u.len() + 1);
            assert!(
                walk.windows(2)
                    .all(|w| undirected.contains_edge(w[0], w[1]))
            );
        }
    }
}

#[test]
fn heuristic_untangles_a_square() {
    let tour = tsp_heuristic(&[(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)]);
    assert_eq!(tour, [0, 2, 1, 3]);
}
