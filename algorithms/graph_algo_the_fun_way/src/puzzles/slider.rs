use crate::graph::{Graph, make_grid_graph};

use super::solve;

/// Library version: BFS over the state graph.
/// Solves a `width` x `height` sliding puzzle, listing tiles row by row
/// with 0 as the blank. Returns `None` if `goal` is unreachable.
///
/// # Panics
/// Panics if the sizes do not match or the board has more than 9 cells.
/// Complexity: O(S + T) time and space, where S is the number of reached
/// boards (at most (width * height)!) and T the generated moves.
#[must_use]
pub fn solve_slider(
    width: usize,
    height: usize,
    start: &[u8],
    goal: &[u8],
) -> Option<Vec<Vec<u8>>> {
    let cells = width * height;
    assert!(cells <= 9, "state space too large for exhaustive search");
    assert!(
        start.len() == cells && goal.len() == cells,
        "wrong board size"
    );

    // The blank moves along the edges of a grid graph
    let board = make_grid_graph(width, height);

    solve(start.to_vec(), &goal.to_vec(), |state: &Vec<u8>| {
        let blank = state.iter().position(|&tile| tile == 0);
        blank
            .into_iter()
            .flat_map(|blank| {
                board.neighbors(blank).map(move |(cell, _)| {
                    let mut next = state.clone();
                    next.swap(blank, cell);
                    next
                })
            })
            .collect::<Vec<_>>()
    })
}

/// Optimal solution: IDA* with the Manhattan distance heuristic.
/// Returns a shortest solution using memory linear in its length, or `None`
/// if `goal` is unreachable.
///
/// # Panics
/// Panics if a side is shorter than 2, the board has more than 256 cells,
/// or `start` or `goal` is not a permutation of `0..width * height`.
/// Complexity: exponential time in the solution depth in the worst case and
/// O(d) search space, where d is the solution depth; returned boards use O(dV)
/// space, where V = width * height.
#[must_use]
pub fn solve_slider_optimal(
    width: usize,
    height: usize,
    start: &[u8],
    goal: &[u8],
) -> Option<Vec<Vec<u8>>> {
    let cells = width * height;
    assert!(
        width >= 2 && height >= 2 && cells <= 256,
        "unsupported board size"
    );
    assert!(is_permutation(start, cells), "invalid start board");
    assert!(is_permutation(goal, cells), "invalid goal board");

    let mut goal_cell = vec![0; cells];
    for (cell, &tile) in goal.iter().enumerate() {
        goal_cell[usize::from(tile)] = cell;
    }

    let graph = make_grid_graph(width, height);
    let mut search = Search {
        width,
        adjacent: (0..cells)
            .map(|cell| graph.neighbors(cell).map(|(next, _)| next).collect())
            .collect(),
        goal_cell,
        board: start.to_vec(),
        blanks: vec![start.iter().position(|&tile| tile == 0)?],
    };

    // IDA* never terminates on an unsolvable board, so reject it up front
    if !search.solvable() {
        return None;
    }

    let estimate: usize = (0..cells)
        .filter(|&cell| start[cell] != 0)
        .map(|cell| search.distance(cell, search.goal_cell[usize::from(start[cell])]))
        .sum();

    // Raise the cost limit to the smallest value that was cut off last round
    let mut bound = estimate;
    while let Some(next_bound) = search.dfs(0, estimate, bound) {
        bound = next_bound;
    }

    // Replay the blank positions to rebuild every board
    let mut board = start.to_vec();
    let mut path = vec![board.clone()];
    for step in search.blanks.windows(2) {
        board.swap(step[0], step[1]);
        path.push(board.clone());
    }
    Some(path)
}

fn is_permutation(board: &[u8], cells: usize) -> bool {
    let mut seen = vec![false; cells];
    board.len() == cells
        && board.iter().all(|&tile| {
            seen.get_mut(usize::from(tile))
                .is_some_and(|s| !std::mem::replace(s, true))
        })
}

struct Search {
    width: usize,
    adjacent: Vec<Vec<usize>>, // cell -> neighboring cells
    goal_cell: Vec<usize>,     // tile -> target cell
    board: Vec<u8>,
    blanks: Vec<usize>, // blank position after each move
}

impl Search {
    fn distance(&self, a: usize, b: usize) -> usize {
        let w = self.width;
        (a / w).abs_diff(b / w) + (a % w).abs_diff(b % w)
    }

    /// Each move is one transposition and moves the blank by one cell, so
    /// both parities must match.
    fn solvable(&self) -> bool {
        let target: Vec<usize> = self
            .board
            .iter()
            .map(|&tile| self.goal_cell[usize::from(tile)])
            .collect();

        let mut seen = vec![false; target.len()];
        let mut cycles = 0;
        for mut cell in 0..target.len() {
            if !seen[cell] {
                cycles += 1;
                while !std::mem::replace(&mut seen[cell], true) {
                    cell = target[cell];
                }
            }
        }

        let blank_distance = self.distance(self.blanks[0], self.goal_cell[0]);
        (target.len() - cycles) % 2 == blank_distance % 2
    }

    /// Depth-first search limited by `bound`. Returns `None` once solved,
    /// otherwise the smallest estimated cost that exceeded `bound`.
    fn dfs(&mut self, depth: usize, estimate: usize, bound: usize) -> Option<usize> {
        let cost = depth + estimate;
        if cost > bound {
            return Some(cost);
        }
        if estimate == 0 {
            return None;
        }

        let blank = self.blanks[depth];
        let previous = depth.checked_sub(1).map(|i| self.blanks[i]);
        let mut smallest = usize::MAX;

        for i in 0..self.adjacent[blank].len() {
            let cell = self.adjacent[blank][i];
            // Never undo the move that was just made
            if Some(cell) == previous {
                continue;
            }
            let target = self.goal_cell[usize::from(self.board[cell])];
            // Only the moved tile changes the heuristic
            let next = estimate + self.distance(blank, target) - self.distance(cell, target);

            self.board.swap(blank, cell);
            self.blanks.push(cell);
            // On success, keep the moves recorded in `blanks`
            smallest = smallest.min(self.dfs(depth + 1, next, bound)?);
            self.blanks.pop();
            self.board.swap(blank, cell);
        }
        Some(smallest)
    }
}
