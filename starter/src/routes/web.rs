use laravel::http::Redirect;
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    // The panel is the whole app for now. Put your own pages here.
    route.get("/", async || Redirect::to("/admin"));

    route.fallback(async || laravel::abort(404));
}
