use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let status = request.session()?.get::<String>("status");

        // The admin panel's pages bring their own `panel` and `auth` props.
        Ok(props! {
            name => laravel::config().app.name.clone(),
            status,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
