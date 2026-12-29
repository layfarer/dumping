use std::collections::HashSet;

use super::{Graph, UndirectedGraph};

/// Builds a `width` x `height` grid with unit weights and 4-way adjacency.
/// The node at row `r`, column `c` has index `r * width + c`.
#[must_use]
pub fn make_grid_graph(width: usize, height: usize) -> UndirectedGraph<f64> {
    make_grid_with_obstacles(width, height, &HashSet::new())
}

/// Same as [`make_grid_graph`], but `(row, column)` cells in `obstacles` get
/// no edges. Their nodes still exist so the indexing stays unchanged.
#[must_use]
pub fn make_grid_with_obstacles(
    width: usize,
    height: usize,
    obstacles: &HashSet<(usize, usize)>,
) -> UndirectedGraph<f64> {
    let num_nodes = width.checked_mul(height).expect("grid too large");
    let mut graph = UndirectedGraph::new(num_nodes);
    let is_free = |r, c| !obstacles.contains(&(r, c));

    for r in 0..height {
        for c in 0..width {
            if !is_free(r, c) {
                continue;
            }
            let index = r * width + c;

            // Right and down neighbors, if inside the grid and not blocked
            let right = (c + 1 < width && is_free(r, c + 1)).then(|| index + 1);
            let down = (r + 1 < height && is_free(r + 1, c)).then(|| index + width);

            for neighbor in [right, down].into_iter().flatten() {
                graph
                    .insert_edge(index, neighbor, 1.0)
                    .expect("grid indices are in range");
            }
        }
    }
    graph
}
