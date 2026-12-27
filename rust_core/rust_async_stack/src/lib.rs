//! A single-threaded async runtime, one module per layer of the stack.

pub mod executor; // schedule and poll tasks
pub mod net;      // leaf futures for TCP I/O
pub mod reactor;  // epoll/kqueue event loop (via mio)
pub mod time;     // leaf futures for timers

pub use executor::{JoinHandle, Runtime};
