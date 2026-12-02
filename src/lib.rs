//! Cookie-based locale for Laravel for Rust: a middleware that resolves the request locale
//! (cookie → fallback, only supported values) into the request context, a switch handler that
//! stores the choice and redirects back safely, and `locale()` / `short()` helpers.
//!
//! Laravel for Rust has no translator, so the locale lives in `laravel::context` under
//! [`CONTEXT_KEY`] for your own views and formatting.

use laravel::config::{Config, Env};
use laravel::container::{Inject, Registrar};
use laravel::cookie::Cookie;
use laravel::foundation::ServiceProvider;
use laravel::http::{Next, Redirect, Request, Response, middleware};
use laravel::time::ToSpan;

/// Context key holding the resolved locale.
pub const CONTEXT_KEY: &str = "locale";

/// Package config, read from `LOCALE_COOKIE_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleCookie {
    /// Cookie name, default `locale`.
    pub cookie: String,
    /// Allowed locales. `LOCALE_COOKIE_SUPPORTED` (comma-separated), default `en`.
    pub supported: Vec<String>,
    /// Used when the cookie is missing or unsupported. `LOCALE_COOKIE_FALLBACK`, default `en`.
    pub fallback: String,
    /// Cookie lifetime in days, default 365.
    pub lifetime_days: i64,
}

impl Default for LocaleCookie {
    fn default() -> Self {
        Self {
            cookie: "locale".into(),
            supported: vec!["en".into()],
            fallback: "en".into(),
            lifetime_days: 365,
        }
    }
}

impl LocaleCookie {
    /// `candidate` when supported, else the fallback.
    #[must_use]
    pub fn resolve(&self, candidate: Option<&str>) -> String {
        candidate
            .filter(|locale| self.supported.iter().any(|s| s == locale))
            .unwrap_or(&self.fallback)
            .to_owned()
    }
}

/// The locale resolved by [`set_locale`] for this request, if the middleware ran.
#[must_use]
pub fn locale() -> Option<String> {
    laravel::context::get(CONTEXT_KEY)
}

/// Language part of a locale: `pt_BR` / `pt-BR` → `pt`; empty → `en`.
#[must_use]
pub fn short(locale: &str) -> String {
    let base = locale
        .split(['_', '-'])
        .next()
        .unwrap_or_default()
        .to_lowercase();
    if base.is_empty() { "en".into() } else { base }
}

/// Middleware: resolve the locale from the cookie and store it in the request context.
///
/// Add the cookie name to `EncryptCookies::except` so values set by JavaScript are readable.
#[middleware]
pub async fn set_locale(
    config: Inject<LocaleCookie>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let locale = config.resolve(request.cookie(&config.cookie).as_deref());
    laravel::context::add(CONTEXT_KEY, &locale);
    Ok(next.run(request).await)
}

/// Route handler for `GET /locale/{locale}`: store the (supported or fallback) locale in the
/// cookie and redirect to the same-host referer, else `/`.
pub async fn switch_locale(config: Inject<LocaleCookie>, request: Request) -> Redirect {
    let requested = request.path().rsplit('/').next().unwrap_or_default();
    let locale = config.resolve(Some(requested));
    Redirect::to(safe_referer(request.header("referer"), &request.host())).with_cookie(
        Cookie::new(config.cookie.clone(), locale)
            .max_age(config.lifetime_days.days())
            .path("/")
            .http_only(false),
    )
}

/// The referer when it points at `host`, else `/` (no open redirect).
#[must_use]
pub fn safe_referer(referer: Option<&str>, host: &str) -> String {
    let Some(referer) = referer.filter(|r| !r.is_empty()) else {
        return "/".into();
    };
    let referer_host = referer
        .split_once("://")
        .map(|(_, rest)| rest)
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .map(|authority| authority.rsplit('@').next().unwrap_or(authority))
        .map(|authority| authority.split(':').next().unwrap_or(authority));
    let host = host.split(':').next().unwrap_or(host);
    if referer_host.is_some_and(|h| h.eq_ignore_ascii_case(host)) {
        referer.to_owned()
    } else {
        "/".into()
    }
}

/// Reads `LOCALE_COOKIE_*` env vars and registers a shared [`LocaleCookie`].
pub struct LocaleCookieServiceProvider;

impl ServiceProvider for LocaleCookieServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = LocaleCookie::default();
        config.set(LocaleCookie {
            supported: env
                .get::<String>("LOCALE_COOKIE_SUPPORTED")
                .map(|list| {
                    list.split(',')
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or(defaults.supported),
            fallback: env
                .get("LOCALE_COOKIE_FALLBACK")
                .unwrap_or(defaults.fallback),
            ..defaults
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<LocaleCookie>().clone();
        app.instance(config);
    }
}
