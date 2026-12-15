use std::sync::Arc;

use chrono::{Duration, Utc};

use crate::{
    CoreError, CoreResult, code,
    model::{Link, LinkQuery, NewLink, Page, ResolvedLink},
    repository::{LinkRepository, RepoError},
    validation,
};

const MAX_TTL_DAYS: u32 = 3650;
const MAX_PER_PAGE: u64 = 50;
const GENERATION_ATTEMPTS: usize = 8;

#[derive(Debug, Clone)]
pub struct LinkServiceConfig {
    pub own_host: Option<String>,
    pub code_len: usize,
}

impl Default for LinkServiceConfig {
    fn default() -> Self {
        Self {
            own_host: None,
            code_len: 7,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CreateLink {
    pub target_url: String,
    pub alias: Option<String>,
    pub ttl_days: Option<u32>,
}

pub struct LinkService {
    links: Arc<dyn LinkRepository>,
    config: LinkServiceConfig,
}

impl LinkService {
    pub fn new(links: Arc<dyn LinkRepository>, config: LinkServiceConfig) -> Self {
        Self { links, config }
    }

    pub async fn create(&self, user_id: i64, input: CreateLink) -> CoreResult<Link> {
        let url =
            validation::validate_target_url(&input.target_url, self.config.own_host.as_deref())?;
        let expires_at = match input.ttl_days {
            None => None,
            Some(0) => return Err(CoreError::validation("Expiry must be at least 1 day")),
            Some(d) if d > MAX_TTL_DAYS => {
                return Err(CoreError::validation(format!(
                    "expiry must be at most {MAX_TTL_DAYS} days"
                )));
            }
            Some(d) => Some(Utc::now() + Duration::days(i64::from(d))),
        };
        let alias = input
            .alias
            .map(|a| a.trim().to_owned())
            .filter(|a| !a.is_empty());
        let new = |code: String| NewLink {
            code,
            target_url: url.to_string(),
            user_id,
            expires_at,
        };

        if let Some(alias) = alias {
            validation::validate_alias(&alias)?;
            return match self.links.create(new(alias)).await {
                Ok(link) => Ok(link),
                Err(RepoError::Conflict(_)) => {
                    Err(CoreError::Conflict("that alias is already taken".into()))
                }
                Err(e) => Err(e.into()),
            };
        }

        // Random code: retry if there is a collision
        for _ in 0..GENERATION_ATTEMPTS {
            let candidate = code::generate(self.config.code_len);
            if validation::validate_alias(&candidate).is_err()
                && self.config.code_len >= validation::MIN_ALIAS_LEN
            {
                continue;
            }
            match self.links.create(new(candidate)).await {
                Ok(link) => return Ok(link),
                Err(RepoError::Conflict(_)) => continue,
                Err(e) => return Err(e.into()),
            }
        }

        Err(CoreError::Internal(
            "could not allocate a unique short code".into(),
        ))
    }

    /// Looks a code up for redirecting. `NotFound` / `Gone` map to 404 / 410.
    pub async fn resolve(&self, code: &str) -> CoreResult<ResolvedLink> {
        let link = self
            .links
            .find_by_code(code)
            .await?
            .ok_or(CoreError::NotFound)?;
        if link.is_expired_at(Utc::now()) {
            return Err(CoreError::Gone);
        }
        Ok(ResolvedLink {
            link_id: link.id,
            target_url: link.target_url,
            expires_at: link.expires_at,
        })
    }

    pub async fn list(&self, user_id: i64, mut query: LinkQuery) -> CoreResult<Page<Link>> {
        query.page = query.page.max(1);
        query.per_page = query.per_page.clamp(1, MAX_PER_PAGE);
        query.search = query
            .search
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        Ok(self.links.list_by_user(user_id, &query).await?)
    }

    pub async fn delete(&self, user_id: i64, link_id: i64) -> CoreResult<Link> {
        self.links
            .delete_owned(user_id, link_id)
            .await?
            .ok_or(CoreError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::fakes::MemLinks;

    fn service() -> LinkService {
        LinkService::new(
            Arc::new(MemLinks::default()),
            LinkServiceConfig {
                own_host: Some("sho.rt".into()),
                code_len: 7,
            },
        )
    }

    fn input(url: &str) -> CreateLink {
        CreateLink {
            target_url: url.into(),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn creates_and_resolves_generated_code() {
        let svc = service();
        let link = svc
            .create(1, input("https://example.com/page"))
            .await
            .unwrap();
        assert_eq!(link.code.len(), 7);
        let resolved = svc.resolve(&link.code).await.unwrap();
        assert_eq!(resolved.target_url, "https://example.com/page");
    }

    #[tokio::test]
    async fn custom_alias_and_conflict() {
        let svc = service();
        let mut req = input("https://example.com");
        req.alias = Some("my-alias".into());
        svc.create(1, req.clone()).await.unwrap();
        assert!(matches!(
            svc.create(2, req).await,
            Err(CoreError::Conflict(_))
        ));
    }

    #[tokio::test]
    async fn reserved_alias_and_bad_url_are_rejected() {
        let svc = service();
        let mut req = input("https://example.com");
        req.alias = Some("login".into());
        assert!(matches!(
            svc.create(1, req).await,
            Err(CoreError::Validation(_))
        ));
        assert!(matches!(
            svc.create(1, input("ftp://x.y")).await,
            Err(CoreError::Validation(_))
        ));
        assert!(matches!(
            svc.create(1, input("https://sho.rt/abc")).await,
            Err(CoreError::Validation(_))
        ));
    }

    #[tokio::test]
    async fn unknown_and_expired_codes() {
        let svc = service();
        assert!(matches!(
            svc.resolve("nope").await,
            Err(CoreError::NotFound)
        ));

        let link = svc
            .create(
                1,
                CreateLink {
                    target_url: "https://example.com".into(),
                    alias: Some("soon".into()),
                    ttl_days: Some(1),
                },
            )
            .await
            .unwrap();
        assert!(link.expires_at.is_some());
        assert!(svc.resolve("soon").await.is_ok());

        // Force expiry in the fake store.
        let past = Utc::now() - Duration::seconds(1);
        let links = Arc::new(MemLinks::default());
        links.insert_raw(Link {
            expires_at: Some(past),
            ..link.clone()
        });
        let svc = LinkService::new(links, LinkServiceConfig::default());
        assert!(matches!(svc.resolve("soon").await, Err(CoreError::Gone)));
    }

    #[tokio::test]
    async fn ttl_bounds() {
        let svc = service();
        for bad in [0, MAX_TTL_DAYS + 1] {
            let req = CreateLink {
                target_url: "https://example.com".into(),
                alias: None,
                ttl_days: Some(bad),
            };
            assert!(matches!(
                svc.create(1, req).await,
                Err(CoreError::Validation(_))
            ));
        }
    }

    #[tokio::test]
    async fn delete_is_scoped_to_owner() {
        let svc = service();
        let link = svc.create(1, input("https://example.com")).await.unwrap();
        assert!(matches!(
            svc.delete(2, link.id).await,
            Err(CoreError::NotFound)
        ));
        assert_eq!(svc.delete(1, link.id).await.unwrap().id, link.id);
        assert!(matches!(
            svc.resolve(&link.code).await,
            Err(CoreError::NotFound)
        ));
    }

    #[tokio::test]
    async fn list_filters_and_paginates() {
        let svc = service();
        for i in 0..5 {
            svc.create(1, input(&format!("https://example.com/{i}")))
                .await
                .unwrap();
        }
        svc.create(2, input("https://other.com")).await.unwrap();
        let page = svc
            .list(
                1,
                LinkQuery {
                    search: None,
                    page: 0,
                    per_page: 2,
                },
            )
            .await
            .unwrap();
        assert_eq!((page.total, page.items.len(), page.page), (5, 2, 1));
        assert!(page.has_more());
        let found = svc
            .list(
                1,
                LinkQuery {
                    search: Some(" /3 ".into()),
                    page: 1,
                    per_page: 10,
                },
            )
            .await
            .unwrap();
        assert_eq!(found.total, 1);
    }
}
