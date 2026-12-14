use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{auth, tasks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.post("/login", auth::login);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/tasks", tasks::index);
        route.post("/tasks", tasks::store);
        route.get("/tasks/{task}", tasks::show);
        route.patch("/tasks/{task}", tasks::update);
        route.post("/tasks/{task}/complete", tasks::complete);
        route.delete("/tasks/{task}", tasks::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
