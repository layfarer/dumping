use super::solve;

/// Library version: BFS over the state graph.
/// A state lists the peg (0, 1, or 2) of each disk, smallest disk first.
/// Move all disks from peg 0 to peg 2.
///
/// # Panics
/// Panic if `disks > 10`, to keep the 3^n state space small.
/// Complexity: O(n * 3^n) time and O(3^n) space.
#[must_use]
pub fn solve_hanoi(disks: usize) -> Option<Vec<Vec<u8>>> {
    assert!(disks <= 10, "too may disks");
    solve(vec![0; disks], &vec![2; disks], |state| moves(state))
}

/// Optimal solution.
/// Complexity: O(2^n) time and O(2^n) output space.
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
    let top = |peg| state.iter().position(|&p| p == peg);
    let mut result = Vec::new();

    for from in 0..3 {
        let Some(disk) = top(from) else { continue };
        for to in 0..3 {
            if to != from && top(to).is_none_or(|other| disk < other) {
                let mut next = state.to_vec();
                next[disk] = to;
                result.push(next);
            }
        }
    }
    result
}
