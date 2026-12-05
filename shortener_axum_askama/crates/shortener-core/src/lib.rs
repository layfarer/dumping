//! # shortener-core
//!
//! The **domain layer**: business rules and abstractions, with no knowledge of 
//! HTTP or any concrete database
//!
//! * [`model`] - plain domain types (`User`, `Link`, `Page`, ...). These are
//!   *not* database entities. The DAL converts between the two.
//! * [`repository`] - the repository **traits** the services depend on. The
//!   `shortener-dal` crate implements them with SeaORM.
//! * [`service`] - use-cases (`AuthService`, `LinkService`).
//! * 
