use std:fmt;

use crate::search::{World, astar_dynamic};

use super::solve;

const TOTAL: u8 = 3;
const MOVES: [(u8, u8); 5] = [(1, 0), (2, 0), (0, 1), (0, 2), (1, 1)]; // (guards, prisoners)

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
pub fn solve_prisoners_and_guards() -> Option<Vec<PgState>> {
    let start = PgState {
        guards_left: TOTAL,
        prisoners_left: TOTAL,
        boat: Side::Left,
    };
    let goal = PgState {
        guards_left: 0,
        prisoners_left: 0,
        boat: Side::Right,
    };

    solve(start, &goal, |&state| {
        MOVES.into_iter().filter_map(move |m| state.after_move(m))
    })
}
