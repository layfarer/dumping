mod api;

use topcoat::{
    cookie::CookieLayer,
    router::{Router, module_router},
};

pub fn router(db: toasty::Db) -> Router {
    module_router!().layer(CookieLayer::new()).with(db).build()
}
