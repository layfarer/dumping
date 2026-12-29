use super::solve;

/// Library version: BFS over the state graph.
/// A state lists the peg (0, 1 or 2) of each disk, smallest disk first.
/// Moves all disks from peg 0 to peg 2.
///
/// # Panics
/// Panics if `disks > 10`, to keep the 3^n state space small.
#[must_use]
pub fn solve_hanoi(disks: usize) -> Option<Vec<Vec<u8>>> {
    assert!(disks <= 10, "too many disks");
    solve(vec![0; disks], &vec![2; disks], |state| moves(state))
}

/// Optimal solution: the classic recursion, returning `(from, to)` peg moves.
/// Takes O(2^n) time, which is the length of the answer, and builds no graph.
///
/// # Panics
/// Panics if `disks > 25`, to keep the output small.
#[must_use]
pub fn solve_hanoi_optimal(disks: u32) -> Vec<(u8, u8)> {
    assert!(disks <= 25, "too many disks");
    let mut result = Vec::with_capacity((1 << disks) - 1);
    recurse(disks, 0, 2, 1, &mut result);
    result
}

fn recurse(n: u32, from: u8, to: u8, via: u8, result: &mut Vec<(u8, u8)>) {
    if n == 0 {
        return;
    }
    recurse(n - 1, from, via, to, result);
    result.push((from, to));
    recurse(n - 1, via, to, from, result);
}

fn moves(state: &[u8]) -> Vec<Vec<u8>> {
    // The top disk of a peg is the smallest disk on it
    let top = |peg| state.iter().position(|&p| p == peg);
    let mut result = Vec::new();

    for from in 0..3 {
        let Some(disk) = top(from) else { continue };
        for to in 0..3 {
            // A disk may only go onto an empty peg or a larger disk
            if to != from && top(to).is_none_or(|other| disk < other) {
                let mut next = state.to_vec();
                next[disk] = to;
                result.push(next);
            }
        }
    }
    result
}
