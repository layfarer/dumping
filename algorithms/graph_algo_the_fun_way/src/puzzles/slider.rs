use super::solve;
use crate::graph::{Graph, make_grid_graph};

/// Solve a `width` x `height` sliding puzzle, listing tiles row by row
/// with 0 as the blank. Return `None` if `goal` is unreachable.
///
/// # Panics
/// Panic if the sizes do not match or the board has more than 9 cells.
