use http::Method;

use super::INTENDED;
use crate::context::{Context, Internals};
use crate::http::Redirect;
use crate::routing::RouteHandler;
use crate::session::Session;
use crate::session::SessionInternals as _;
use crate::url::RouteParams;

impl Redirect {
    /// Redirects a guest to a path or URL, such as a login page, remembering the page for
    /// [`Redirect::intended`] as [`Authenticate`](super::Authenticate) does: a `GET` request's own
    /// URL, or else the page the request came from.
    ///
    /// ```no_run
    /// use laravel::http::{Next, Redirect, Request, Response, middleware};
    /// use laravel::http::IntoResponse as _;
    ///
    /// # fn is_staff(_: &Request) -> bool { true }
    /// #[middleware]
    /// async fn require_staff(request: Request, next: Next) -> Response {
    ///     if !is_staff(&request) {
    ///         return Redirect::guest("/staff/login").into_response();
    ///     }
    ///     next.run(request).await
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// Panics outside an application context.
    #[track_caller]
    pub fn guest(uri: impl Into<String>) -> Self {
        remember_intended(&Context::expect("Redirect::guest()"));

        Self::to(uri)
    }

    /// Redirects to the page a guest tried to visit before [`Authenticate`](super::Authenticate)
    /// sent them to log in. Without an intended page, it redirects to `fallback`'s route, with
    /// `parameters` given as [`route`](crate::url::route) takes them. The session forgets the
    /// intended page once a redirect uses it.
    ///
    /// ```no_run
    /// use laravel::http::Redirect;
    ///
    /// # mod dashboard { pub async fn show() {} }
    /// async fn login() -> Redirect {
    ///     // Log the user in...
    ///     Redirect::intended(dashboard::show, ())
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// Panics outside an application context.
    #[track_caller]
    pub fn intended<H, T>(fallback: H, parameters: impl RouteParams) -> Self
    where
        H: RouteHandler<T>,
    {
        let intended =
            Session::of(&Context::expect("Redirect::intended()")).and_then(|session| session.pull::<String>(INTENDED));

        match intended {
            Some(url) => Self::to(url),
            None => Self::route(fallback, parameters),
        }
    }
}

/// Remembers the page for [`Redirect::intended`]: a `GET` request's own URL, or else the page the
/// request came from, as [`Redirect::back`] finds it. A route without a session remembers nothing.
pub(super) fn remember_intended(context: &Context) {
    let (Some(session), Some(request)) = (Session::of(context), context.request()) else {
        return;
    };
    let url = if *request.method() == Method::GET {
        match request.query() {
            "" => format!("{}{}", request.origin(), request.path()),
            query => format!("{}{}?{query}", request.origin(), request.path()),
        }
    } else {
        crate::session::previous_url(context)
    };

    session.put(INTENDED, url);
}
