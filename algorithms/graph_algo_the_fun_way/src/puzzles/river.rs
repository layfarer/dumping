use super::solve;

// Each bit is the bank of one passenger: 0 = start bank, 1 = far bank
pub const FARMER: u8 = 1;
pub const WOLF: u8 = 2;
pub const GOAT: u8 = 4;
pub const CABBAGE: u8 = 8;

const ALL: u8 = FARMER | WOLF | GOAT | CABBAGE;

/// Solve the wolf, goat, and cabbage puzzle.
/// Complexity: O(1) time and space for this fixed state space.
#[must_use]
pub fn solve_river() -> Option<Vec<u8>> {
    solve(0, &ALL, |&state| moves(state))
}

fn moves(state: u8) -> impl Iterator<Item = u8> {
    let same_bank = move |a: u8, b: u8| (state & a != 0) == (state & b != 0);

    // The farmer crosses alone (0) or with one item from the same bank
    [0, WOLF, GOAT, CABBAGE]
        .into_iter()
        .filter(move |&item| item == 0 || same_bank(FARMER, item))
        .map(move |item| state ^ (FARMER | item))
        .filter(|&next| is_safe(next))
}

fn is_safe(state: u8) -> bool {
    let bank = |x: u8| state & x != 0;
    let unattended = |a, b| bank(a) == bank(b) && bank(a) != bank(FARMER);
    !unattended(WOLF, GOAT) && !unattended(GOAT, CABBAGE)
}
