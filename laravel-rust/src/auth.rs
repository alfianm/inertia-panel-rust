//! Signing in to the panel and out of it, and keeping guests out.

use std::marker::PhantomData;
use std::time::Duration;

use inertia_panel::{Field, Form, LoginPage, Method, Section};
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::{Middleware, Next, Redirect, Request, Response};
use laravel::inertia::{Inertia, Page};
use laravel::rate_limit::{self, Limit};
use laravel::routing::Router;
use laravel::validation::{InvalidInput, ValidRequest, invalid};
use serde_json::json;

use crate::layout::{dashboard, dashboard_url, render};
use crate::panel::{Panel, Resources};
use crate::resource::path;

/// Where the session keeps the page a guest wanted, until they sign in.
const INTENDED: &str = "inertia_panel.intended";

/// The login form's input. Both are optional here: [`login`] checks that they're filled in, so
/// the messages are in the panel's language rather than the validator's English.
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    pub email: Option<String>,
    pub password: Option<Password>,
    #[serde(default)]
    pub remember: bool,
}

/// Every route of the panel, under [`Panel::PATH`]: the login page, signing in and out, the
/// dashboard, and the pages of each resource in [`Panel::resources`]. Register them in the `web`
/// group, or let [`PanelProvider`](crate::PanelProvider) do it.
pub fn routes<P: Panel>(route: &mut Router) {
    route.prefix(P::PATH).group(|route| {
        route.get("/login", show_login::<P>);
        route.post("/login", login::<P>);
        route.post("/logout", logout::<P>);

        route.middleware(Authenticate::<P>::new()).group(|route| {
            route.get("/", dashboard::<P>);
            Resources::<P>::of().register(route);
        });
    });
}

/// Lets only signed-in users through to the panel's pages, and sends guests to its login page,
/// remembering the page they wanted. A request that expects JSON gets a `401` instead.
///
/// The panel brings its own login page, so the app's `#[laravel::auth::page(login)]`, if it has
/// one, stays the login page of the rest of the app.
pub struct Authenticate<P>(PhantomData<fn() -> P>);

impl<P> Authenticate<P> {
    #[must_use]
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<P> Default for Authenticate<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P> Clone for Authenticate<P> {
    fn clone(&self) -> Self {
        Self::new()
    }
}

impl<P: Panel> Middleware for Authenticate<P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.user::<P::User>().await?.is_some() {
            return Ok(next.run(request).await);
        }
        if request.expects_json() {
            return Err(laravel::abort(401));
        }
        if request.method() == laravel::http::Method::GET {
            request.session()?.put(INTENDED, request.full_url());
        }

        Ok(Response::new(Redirect::to(login_url::<P>()?)))
    }
}

/// `GET {PATH}/login`. Someone already signed in who may use the panel goes to the dashboard.
pub(crate) async fn show_login<P: Panel>(request: Request) -> laravel::Result<Response> {
    if let Some(user) = request.user::<P::User>().await?
        && P::can_access(&user).await?.allowed()
    {
        return Ok(Response::new(Redirect::to(dashboard_url::<P>()?)));
    }

    Ok(Response::new(login_page::<P>(&request).await?))
}

async fn login_page<P: Panel>(request: &Request) -> laravel::Result<Page> {
    let texts = P::texts().login;
    let form = Form::new()
        .section(
            Section::new().fields([
                Field::email("email").label(&texts.email).required(),
                Field::password("password")
                    .label(&texts.password)
                    .required(),
                Field::toggle("remember").label(&texts.remember),
            ]),
        )
        .submit_to(Method::Post, login_url::<P>()?)
        .submit_label(&texts.submit);
    let mut page = LoginPage::new(
        &texts.heading,
        form,
        json!({ "email": "", "password": "", "remember": false }),
    );
    if let Some(description) = &texts.description {
        page = page.description(description);
    }

    render::<P>(request, None, LoginPage::COMPONENT, page).await
}

/// The path of the panel's login page, such as `/admin/login`.
///
/// # Errors
///
/// Fails when the panel's routes aren't registered.
pub fn login_url<P: Panel>() -> laravel::Result<String> {
    Ok(path(&laravel::url::route(show_login::<P>, ())?).to_owned())
}

/// The path that signs out of the panel, for a link of your own.
///
/// # Errors
///
/// Fails when the panel's routes aren't registered.
pub fn logout_url<P: Panel>() -> laravel::Result<String> {
    Ok(path(&laravel::url::route(logout::<P>, ())?).to_owned())
}

pub(crate) async fn login<P: Panel>(
    auth: Auth<P::User>,
    login: ValidRequest<Login>,
) -> laravel::Result<Redirect> {
    let texts = P::texts().login;
    let email = login.email.as_deref().map(str::trim).unwrap_or_default();
    let password = login.password.as_ref().filter(|p| !p.as_str().is_empty());
    let (email, password) = match (email.is_empty(), password) {
        (false, Some(password)) => (email, password),
        (_, password) => {
            let mut missing = InvalidInput::new();
            if email.is_empty() {
                missing.add("email", &texts.email_required);
            }
            if password.is_none() {
                missing.add("password", &texts.password_required);
            }
            return Err(missing.into());
        }
    };

    let limit = Limit::per_minute(5);
    let key = throttle_key(email, login.request());

    if let Err(too_many) = rate_limit::check(&key, limit).await? {
        let seconds = Duration::from(too_many.retry_after()).as_secs().max(1);
        invalid!(email => texts.throttled.replace("{seconds}", &seconds.to_string()));
    }

    let Some(user) = auth.validate(email, password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => texts.failed);
    };
    if !P::can_access(&user).await?.allowed() {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => texts.no_access);
    }

    auth.login(&user).remember(login.remember).await?;
    rate_limit::clear(&key).await?;

    // Back to the page the guest wanted, or else the dashboard.
    let intended = login.request().session()?.pull::<String>(INTENDED);
    Ok(Redirect::to(match intended {
        Some(url) => url,
        None => dashboard_url::<P>()?,
    }))
}

pub(crate) async fn logout<P: Panel>(
    auth: Auth<P::User>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    // The back button can't bring back pages seen while signed in.
    inertia.clear_history();

    Ok(Redirect::to(login_url::<P>()?))
}

fn throttle_key(email: &str, request: &Request) -> String {
    format!("panel-login:{}|{}", email.to_lowercase(), request.ip())
}
