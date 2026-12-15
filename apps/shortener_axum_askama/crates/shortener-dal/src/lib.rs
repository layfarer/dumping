//! # shortener-dal
//!
//! The **data access layer**: SeaORM implementations of the repository traits
//! declared in `shortener-core`.
//!
//! ```text
//! domain model  <--- mapping.rs --->  SeaORM entity (entity crate)  <--> SQLite
//! ```
//!
//! Nothing outside this crate (and `entity` / `migration`) knows SeaORM exists.

mod click_repo;
mod database;
mod error;
mod link_repo;
mod mapping;
mod session_repo;
mod user_repo;

pub use click_repo::SeaClickRepository;
pub use database::{Database, DatabaseConfig, Repositories};
pub use error::DalError;
pub use link_repo::SeaLinkRepository;
pub use session_repo::SeaSessionRepository;
pub use user_repo::SeaUserRepository;

