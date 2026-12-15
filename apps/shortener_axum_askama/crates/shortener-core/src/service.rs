//! Use-cases. Each service owns `Arc<dyn Repository>` handles.
pub mod auth;
pub mod links;

pub use auth::AuthService;
pub use links::{CreateLink, LinkService, LinkServiceConfig};

#[cfg(test)]
pub(crate) mod fakes;
