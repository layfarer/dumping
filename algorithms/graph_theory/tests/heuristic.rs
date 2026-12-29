use std::collections::HashSet;

use graph_theory::graph::make_grid_with_obstacles;
use graph_theory::puzzles::solve_prisoners_and_guards_astar;
use graph_theory::search::{astar_search, dijkstra, euclidean_dist, greedy_search};

#[test]
fn astar_matches_dijkstra() {
    let graph = make_grid_with_obstacles(5, 4, &HashSet::from([(0, 2), (1, 2), (2, 2)]));
    let goal = 4;
    let at = |i: usize| ((i % 5) as f64, (i / 5) as f64);
    let h: Vec<f64> = (0..20).map(|i| euclidean_dist(at(i), at(goal))).collect();

    let best = dijkstra(&graph, 0).dist[goal];
    assert_eq!(astar_search(&graph, &h, 0, goal).dist[goal], best);
    assert!(greedy_search(&graph, &h, 0, goal)[goal].is_some());
}

#[test]
fn prisoners_astar() {
    assert_eq!(solve_prisoners_and_guards_astar().unwrap().len(), 12);
}
