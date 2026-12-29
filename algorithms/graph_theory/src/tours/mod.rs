//! Tours: Eulerian (every edge once), Hamiltonian (every node once) and the
//! traveling salesperson problem (cheapest Hamiltonian cycle).

mod euler;
mod hamiltonian;
mod tsp;

pub use euler::{eulerian_path_directed, eulerian_path_undirected};
pub use hamiltonian::{hamiltonian_cycle, hamiltonian_path};
pub use tsp::{tsp_exact, tsp_heuristic};
