use crate::search::{World, astar_dynamic};

use super::solve;

const TOTAL: u8 = 3;
const MOVES: [(u8, u8); 5] = [(1, 0), (2, 0), (0, 1), (0, 2), (1, 1)]; // (guards, prisoners)
const START: PgState = PgState {
    guards_left: TOTAL,
    prisoners_left: TOTAL,
    boat: Side::Left,
};
const GOAL: PgState = PgState {
    guards_left: 0,
    prisoners_left: 0,
    boat: Side::Right,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

/// Head counts on the left bank plus the side of the boat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PgState {
    pub guards_left: u8,
    pub prisoners_left: u8,
    pub boat: Side,
}

impl std::fmt::Display for PgState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let side = match self.boat {
            Side::Left => 'L',
            Side::Right => 'R',
        };
        write!(f, "{},{},{side}", self.guards_left, self.prisoners_left)
    }
}

impl PgState {
    /// Return the state after the boat carries `(guards, prisoners)` across,
    /// or `None` if not enough people are there or a bank becomes unsafe.
    fn after_move(self, (guards, prisoners): (u8, u8)) -> Option<Self> {
        let (guards_left, prisoners_left, boat) = match self.boat {
            Side::Left => (
                self.guards_left.checked_sub(guards)?,
                self.prisoners_left.checked_sub(prisoners)?,
                Side::Right,
            ),
            Side::Right => (
                self.guards_left + guards,
                self.prisoners_left + prisoners,
                Side::Left,
            ),
        };
        if guards_left > TOTAL || prisoners_left > TOTAL {
            return None;
        }

        // Guards on a bank must never be outnumbered
        let safe = |g: u8, p: u8| g == 0 || g >= p;
        (safe(guards_left, prisoners_left) && safe(TOTAL - guards_left, TOTAL - prisoners_left))
            .then_some(Self {
                guards_left,
                prisoners_left,
                boat,
            })
    }
}

#[must_use]
/// Complexity: O(1) time and space for this fixed state space.
pub fn solve_prisoners_and_guards() -> Option<Vec<PgState>> {
    solve(START, &GOAL, |&state| {
        MOVES.into_iter().filter_map(move |m| state.after_move(m))
    })
}

struct PgWorld;

impl World for PgWorld {
    type State = PgState;

    fn start(&self) -> PgState {
        START
    }

    fn is_goal(&self, state: &PgState) -> bool {
        *state == GOAL
    }

    fn neighbors(&self, &state: &PgState) -> impl IntoIterator<Item = (PgState, f64)> {
        MOVES
            .into_iter()
            .filter_map(move |m| state.after_move(m))
            .map(|next| (next, 1.0))
    }

    /// Lower bound on the remaining crossings, ignoring the safety rule.
    fn heuristic(&self, &state: &PgState) -> f64 {
        let left = state.guards_left + state.prisoners_left;
        let forward = left.div_ceil(2);
        let mut back = forward.saturating_sub(1);
        if state.boat == Side::Right && forward > 0 {
            back += 1;
        }
        f64::from(forward + back)
    }
}

#[must_use]
/// Complexity: O(1) time and space for this fixed state space.
pub fn solve_prisoners_and_guards_astar() -> Option<Vec<PgState>> {
    astar_dynamic(&PgWorld).map(|(_, path)| path)
}
