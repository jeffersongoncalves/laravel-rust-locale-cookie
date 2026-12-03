![Laravel Rust Locale Cookie](banners/laravel-rust-locale-cookie.png)

# Laravel Rust Locale Cookie

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-locale-cookie?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-locale-cookie/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-locale-cookie/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-locale-cookie/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-locale-cookie?style=flat-square)](LICENSE.md)

Cookie-based locale for [Laravel for Rust](https://laravel.com/rust). It provides:

- a middleware that resolves each request's locale (cookie, then fallback; only supported values) into the request context;
- a switch handler that stores the visitor's choice and redirects back safely;
- `locale()` and `short()` helpers.

Rust port of [jeffersongoncalves/laravel-locale-cookie](https://github.com/jeffersongoncalves/laravel-locale-cookie). Laravel for Rust has no translator, so the locale is kept in `laravel::context` (key `locale`) for your views and formatting. The PHP package's URL-prefix mode isn't ported.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-locale-cookie = { git = "https://github.com/jeffersongoncalves/laravel-rust-locale-cookie" }
```

```rust
use laravel_rust_locale_cookie::{LocaleCookieServiceProvider, set_locale, switch_locale};

Application::configure()
    .with_providers(|providers| {
        providers.add(LocaleCookieServiceProvider);
    })
    .with_routing(|route, _| {
        route.web(|route| {
            route.get("/locale/{locale}", switch_locale);
            route.get("/", home).middleware(set_locale);
        });
    })
```

The `web` group encrypts cookies. To keep cookies written by JavaScript readable, exclude the locale cookie: `middleware.replace(EncryptCookies::except(["locale"]))`.

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `LOCALE_COOKIE_SUPPORTED` | `en` | Comma-separated allowed locales |
| `LOCALE_COOKIE_FALLBACK` | `en` | Used when the cookie is missing or unsupported |

The cookie is named `locale` and lasts 365 days. Change it through the `LocaleCookie` config section.

## Usage

```rust
use laravel_rust_locale_cookie::{locale, short};

async fn home() -> String {
    let current = locale().unwrap_or_else(|| "en".into()); // "pt_BR"
    format!("lang={}", short(&current))                    // "pt"
}
```

```html
<a href="/locale/pt_BR">Português</a> · <a href="/locale/en">English</a>
```

`switch_locale` sets the cookie to the requested locale, or the fallback when it isn't supported. It then redirects to the `Referer` only when that points at the same host. Otherwise it redirects to `/`, so it can't be used as an open redirect.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
