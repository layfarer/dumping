use super::solve;

/// A state lists the peg (0, 1, or 2) of each disk, smallest disk first.
/// Move all disks from peg 0 to peg 2.
///
/// # Panics
/// Panic if `disks > 10`, to keep the 3^n state space small.
#[must_use]
pub fn solve_hanoi(disks: usize) -> Option<Vec<Vec<u8>>> {
    assert!(disks <= 10, "too may disks");
    solve(vec![0; disks], &vec![2; disks], |state| moves(state))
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
