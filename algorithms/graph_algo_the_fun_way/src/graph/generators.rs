use std::collections::HashSet;

use super::{Graph, UndirectedGraph};

/// Build a `width` x `height` grid with unit weights and 4-way adjacency.
/// The node at row `r`, column `c` has index `r * width + c`.
/// Complexity: O(width * height) time and space.
#[must_use]
pub fn make_grid_graph(width: usize, height: usize) -> UndirectedGraph<f32> {
    make_grid_with_obstacles(width, height, &HashSet::new())
}

#[must_use]
/// Complexity: O(width * height + obstacles) expected time and O(width * height)
/// space, assuming constant-time obstacle lookups.
pub fn make_grid_with_obstacles(
    width: usize,
    height: usize,
    obstacles: &HashSet<(usize, usize)>,
) -> UndirectedGraph<f32> {
    let num_nodes = width.checked_mul(height).expect("grid too large");
    let mut graph = UndirectedGraph::new(num_nodes);
    let is_free = |r, c| !obstacles.contains(&(r, c));

    for r in 0..height {
        for c in 0..width {
            if !is_free(r, c) {
                continue;
            }
            let index = r * width + c;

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
