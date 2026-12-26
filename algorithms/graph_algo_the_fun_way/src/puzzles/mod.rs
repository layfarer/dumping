mod hanoi;
mod prisoners;
mod river;
mod slider;
mod solver;

pub use hanoi::{solve_hanoi, solve_hanoi_optimal};
pub use prisoners::{PgState, Side, solve_prisoners_and_guards, solve_prisoners_and_guards_astar};
pub use river::{CABBAGE, FARMER, GOAT, WOLF, solve_river};
pub use slider::{solve_slider, solve_slider_optimal};
pub use solver::solve;
