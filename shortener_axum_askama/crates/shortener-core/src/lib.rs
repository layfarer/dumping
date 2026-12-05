//! # shortener-core
//!
//! The **domain layer**: business rules and abstractions, with no knowledge of
//! HTTP or any concrete database
//!
//! * [model] - plain domain types (`User`, `Link`, `Page`, ...). These are
//!   *not* database entities. The DAL converts between the two.
//! * [`repository`] - the repository **traits** the services depend on. The
//!   `shortener-dal` crate implements them with SeaORM.
//! * [`service`] - use-cases (`AuthService`, `LinkService`).
//! * [`validation`], [`code`], [`password`], [`token`] - pure helpers.
//! * [`error`] - the error vocabulary shared by all upper layers.

pub mod code;
pub mod error;
pub mod model;
pub mod password;
pub mod random;
pub mod repository;
pub mod service;
pub mod token;
pub mod validation;

pub use error::{CodeError, CoreResult};
