//! Entity (DB row) <-> domain model conversions.
use entity::{links, users};
use shortener_core::model::{Link, User, UserCredentials};

pub(crate) fn to_user(m: users::Model) -> User {
    User {
        id: m.id,
        email: m.email,
        created_at: m.created_at.into(),
    }
}

pub(crate) fn to_credentials(m: users::Model) -> UserCredentials {
    let password_hash = m.password_hash.clone();
    UserCredentials {
        user: to_user(m),
        password_hash,
    }
}

pub(crate) fn to_link(m: links::Model) -> Link {
    Link {
        id: m.id,
        code: m.code,
        target_url: m.target_url,
        user_id: m.user_id,
        click_count: m.click_count,
        created_at: m.created_at.into(),
        expires_at: m.expire_at.map(Into::into),
    }
}
