//! Integration tests: real SQLite file + real migrations + real SeaORM.
use chrono::{Duration, Utc};
use shortener_core::{
    model::{ClickEvent, LinkQuery, NewLink, NewSession, NewUser},
    repository::RepoError,
};
use shortener_dal::{Database, DatabaseConfig, Repositories};
use tempfile::TempDir;

async fn setup() -> (TempDir, Database, Repositories) {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("sqlite://{}?mode=rwc", dir.path().join("test.db").display());
    let db = Database::connect(&DatabaseConfig {
        url,
        max_connections: 4,
    })
    .await
    .unwrap();
    db.migrate().await.unwrap();
    let repos = db.repositories();
    (dir, db, repos)
}

async fn user(repos: &Repositories, email: &str) -> i64 {
    repos
        .users
        .create(NewUser {
            email: email.into(),
            password_hash: "hash".into(),
        })
        .await
        .unwrap()
        .id
}

fn new_link(user_id: i64, code: &str, url: &str) -> NewLink {
    NewLink {
        code: code.into(),
        target_url: url.into(),
        user_id,
        expires_at: None,
    }
}

#[tokio::test]
async fn migrations_are_idempotent_and_health_check_works() {
    let (_dir, db, repos) = setup().await;
    db.migrate().await.unwrap(); // second run is a no-op
    repos.health.ping().await.unwrap();
}

#[tokio::test]
async fn users_unique_email_and_lookup() {
    let (_dir, _db, repos) = setup().await;
    let id = user(&repos, "a@example.com").await;

    let dup = repos
        .users
        .create(NewUser {
            email: "a@example.com".into(),
            password_hash: "x".into(),
        })
        .await;
    assert!(matches!(dup, Err(RepoError::Conflict(_))), "got {dup:?}");

    let creds = repos
        .users
        .find_credentials_by_email("a@example.com")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(creds.user.id, id);
    assert_eq!(creds.password_hash, "hash");
    assert!(
        repos
            .users
            .find_credentials_by_email("nobody@example.com")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        repos.users.find_by_id(id).await.unwrap().unwrap().email,
        "a@example.com"
    );
}

#[tokio::test]
async fn links_crud_and_unique_code() {
    let (_dir, _db, repos) = setup().await;
    let uid = user(&repos, "a@example.com").await;

    let link = repos
        .links
        .create(new_link(uid, "abc1234", "https://example.com"))
        .await
        .unwrap();
    assert_eq!(link.click_count, 0);
    assert_eq!(
        repos
            .links
            .find_by_code("abc1234")
            .await
            .unwrap()
            .unwrap()
            .id,
        link.id
    );
    assert!(repos.links.find_by_code("zzz").await.unwrap().is_none());

    let dup = repos
        .links
        .create(new_link(uid, "abc1234", "https://other.com"))
        .await;
    assert!(matches!(dup, Err(RepoError::Conflict(_))));
}

#[tokio::test]
async fn foreign_keys_are_enforced() {
    let (_dir, _db, repos) = setup().await;
    let res = repos
        .links
        .create(new_link(9999, "orphan1", "https://example.com"))
        .await;
    assert!(
        res.is_err(),
        "link for a non-existent user must be rejected"
    );
}

#[tokio::test]
async fn list_search_pagination_and_ownership() {
    let (_dir, _db, repos) = setup().await;
    let alice = user(&repos, "alice@example.com").await;
    let bob = user(&repos, "bob@example.com").await;
    for i in 0..5 {
        repos
            .links
            .create(new_link(
                alice,
                &format!("code{i}"),
                &format!("https://example.com/{i}"),
            ))
            .await
            .unwrap();
    }
    repos
        .links
        .create(new_link(alice, "rustdoc", "https://docs.rs"))
        .await
        .unwrap();
    repos
        .links
        .create(new_link(bob, "bobs", "https://bob.dev"))
        .await
        .unwrap();

    let p1 = repos
        .links
        .list_by_user(
            alice,
            &LinkQuery {
                search: None,
                page: 1,
                per_page: 4,
            },
        )
        .await
        .unwrap();
    assert_eq!((p1.total, p1.items.len()), (6, 4));
    assert!(p1.has_more());
    assert_eq!(p1.items[0].code, "rustdoc", "newest first");

    let p2 = repos
        .links
        .list_by_user(
            alice,
            &LinkQuery {
                search: None,
                page: 2,
                per_page: 4,
            },
        )
        .await
        .unwrap();
    assert_eq!(p2.items.len(), 2);
    assert!(!p2.has_more());

    let hits = repos
        .links
        .list_by_user(
            alice,
            &LinkQuery {
                search: Some("docs".into()),
                page: 1,
                per_page: 10,
            },
        )
        .await
        .unwrap();
    assert_eq!(hits.total, 1);
    assert_eq!(hits.items[0].code, "rustdoc");

    let bobs = repos
        .links
        .list_by_user(
            bob,
            &LinkQuery {
                search: None,
                page: 1,
                per_page: 10,
            },
        )
        .await
        .unwrap();
    assert_eq!(bobs.total, 1);
}

#[tokio::test]
async fn delete_owned_only_deletes_own_links() {
    let (_dir, _db, repos) = setup().await;
    let alice = user(&repos, "alice@example.com").await;
    let bob = user(&repos, "bob@example.com").await;
    let link = repos
        .links
        .create(new_link(alice, "mine123", "https://example.com"))
        .await
        .unwrap();

    assert!(
        repos
            .links
            .delete_owned(bob, link.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(repos.links.find_by_code("mine123").await.unwrap().is_some());

    let deleted = repos
        .links
        .delete_owned(alice, link.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(deleted.code, "mine123");
    assert!(repos.links.find_by_code("mine123").await.unwrap().is_none());
}

#[tokio::test]
async fn click_batches_update_counters_and_skip_deleted_links() {
    let (_dir, _db, repos) = setup().await;
    let uid = user(&repos, "a@example.com").await;
    let a = repos
        .links
        .create(new_link(uid, "linkaaa", "https://a.com"))
        .await
        .unwrap();
    let b = repos
        .links
        .create(new_link(uid, "linkbbb", "https://b.com"))
        .await
        .unwrap();
    let click = |link_id| ClickEvent {
        link_id,
        at: Utc::now(),
        referer: Some("https://ref.example".into()),
        user_agent: None,
    };

    // link id 12345 does not exist (e.g. deleted meanwhile) and must not break the batch.
    repos
        .clicks
        .record_batch(&[click(a.id), click(a.id), click(b.id), click(12345)])
        .await
        .unwrap();
    repos.clicks.record_batch(&[]).await.unwrap();

    assert_eq!(
        repos
            .links
            .find_by_code("linkaaa")
            .await
            .unwrap()
            .unwrap()
            .click_count,
        2
    );
    assert_eq!(
        repos
            .links
            .find_by_code("linkbbb")
            .await
            .unwrap()
            .unwrap()
            .click_count,
        1
    );
}

#[tokio::test]
async fn sessions_lifecycle() {
    let (_dir, _db, repos) = setup().await;
    let uid = user(&repos, "a@example.com").await;
    let now = Utc::now();

    repos
        .sessions
        .create(NewSession {
            token_hash: "live".into(),
            user_id: uid,
            expires_at: now + Duration::hours(1),
        })
        .await
        .unwrap();
    repos
        .sessions
        .create(NewSession {
            token_hash: "dead".into(),
            user_id: uid,
            expires_at: now - Duration::hours(1),
        })
        .await
        .unwrap();

    assert_eq!(
        repos
            .sessions
            .find_user("live", now)
            .await
            .unwrap()
            .unwrap()
            .id,
        uid
    );
    assert!(
        repos
            .sessions
            .find_user("dead", now)
            .await
            .unwrap()
            .is_none(),
        "expired"
    );
    assert!(
        repos
            .sessions
            .find_user("unknown", now)
            .await
            .unwrap()
            .is_none()
    );

    assert_eq!(repos.sessions.delete_expired(now).await.unwrap(), 1);
    repos.sessions.delete("live").await.unwrap();
    assert!(
        repos
            .sessions
            .find_user("live", now)
            .await
            .unwrap()
            .is_none()
    );
}
