use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::{model::*, repository::*};

#[derive(Default)]
pub struct MemUsers {
    rows: Mutex<Vec<UserCredentials>>,
}

#[async_trait]
impl UserRepository for MemUsers {
    async fn create(&self, new: NewUser) -> RepoResult<User> {
        let mut rows = self.rows.lock().unwrap();
        if rows.iter().any(|r| r.user.email == new.email) {
            return Err(RepoError::Conflict("email".into()));
        }
        let user = User {
            id: rows.len() as i64 + 1,
            email: new.email,
            created_at: Utc::now(),
        };
        rows.push(UserCredentials {
            user: user.clone(),
            password_hash: new.password_hash,
        });
        Ok(user)
    }

    async fn find_credentials_by_email(&self, email: &str) -> RepoResult<Option<UserCredentials>> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .find(|r| r.user.email == email)
            .cloned())
    }

    async fn find_by_id(&self, id: i64) -> RepoResult<Option<User>> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .find(|r| r.user.id == id)
            .map(|r| r.user.clone()))
    }
}

#[derive(Default)]
pub struct MemSessions {
    // (token_hash, user_id, expires_at)
    rows: Mutex<Vec<(String, i64, DateTime<Utc>)>>,
}

#[async_trait]
impl SessionRepository for MemSessions {
    async fn create(&self, new: NewSession) -> RepoResult<()> {
        self.rows
            .lock()
            .unwrap()
            .push((new.token_hash, new.user_id, new.expires_at));
        Ok(())
    }

    async fn find_user(&self, token_hash: &str, now: DateTime<Utc>) -> RepoResult<Option<User>> {
        let rows = self.rows.lock().unwrap();
        Ok(rows
            .iter()
            .find(|(h, _, exp)| h == token_hash && *exp > now)
            .map(|(_, uid, _)| User {
                id: *uid,
                email: format!("user{uid}@test"),
                created_at: now,
            }))
    }

    async fn delete(&self, token_hash: &str) -> RepoResult<()> {
        self.rows
            .lock()
            .unwrap()
            .retain(|(h, _, _)| h != token_hash);
        Ok(())
    }

    async fn delete_expired(&self, now: DateTime<Utc>) -> RepoResult<u64> {
        let mut rows = self.rows.lock().unwrap();
        let before = rows.len();
        rows.retain(|(_, _, exp)| *exp > now);
        Ok((before - rows.len()) as u64)
    }
}

#[derive(Default)]
pub struct MemLinks {
    rows: Mutex<Vec<Link>>,
}

impl MemLinks {
    pub fn insert_raw(&self, link: Link) {
        self.rows.lock().unwrap().push(link);
    }
}

#[async_trait]
impl LinkRepository for MemLinks {
    async fn create(&self, new: NewLink) -> RepoResult<Link> {
        let mut rows = self.rows.lock().unwrap();
        if rows.iter().any(|l| l.code == new.code) {
            return Err(RepoError::Conflict("code".into()));
        }
        let link = Link {
            id: rows.len() as i64 + 1,
            code: new.code,
            target_url: new.target_url,
            user_id: new.user_id,
            click_count: 0,
            created_at: Utc::now(),
            expires_at: new.expires_at,
        };
        rows.push(link.clone());
        Ok(link)
    }

    async fn find_by_code(&self, code: &str) -> RepoResult<Option<Link>> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .find(|l| l.code == code)
            .cloned())
    }

    async fn list_by_user(&self, user_id: i64, q: &LinkQuery) -> RepoResult<Page<Link>> {
        let rows = self.rows.lock().unwrap();
        let mut mine: Vec<Link> = rows
            .iter()
            .filter(|l| l.user_id == user_id)
            .filter(|l| {
                q.search
                    .as_deref()
                    .is_none_or(|s| l.code.contains(s) || l.target_url.contains(s))
            })
            .cloned()
            .collect();
        mine.sort_by_key(|l| std::cmp::Reverse(l.id));
        let total = mine.len() as u64;
        let items = mine
            .into_iter()
            .skip(((q.page - 1) * q.per_page) as usize)
            .take(q.per_page as usize)
            .collect();
        Ok(Page {
            items,
            total,
            page: q.page,
            per_page: q.per_page,
        })
    }

    async fn delete_owned(&self, user_id: i64, link_id: i64) -> RepoResult<Option<Link>> {
        let mut rows = self.rows.lock().unwrap();
        let pos = rows
            .iter()
            .position(|l| l.id == link_id && l.user_id == user_id);
        Ok(pos.map(|p| rows.remove(p)))
    }
}
