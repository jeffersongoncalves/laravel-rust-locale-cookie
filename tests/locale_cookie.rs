use laravel::Application;
use laravel::config::Env;
use laravel::testing::MakesHttpRequests;
use laravel_rust_locale_cookie::{
    LocaleCookie, LocaleCookieServiceProvider, locale, safe_referer, set_locale, short,
    switch_locale,
};

#[test]
fn helpers() {
    assert_eq!(short("pt_BR"), "pt");
    assert_eq!(short("EN-us"), "en");
    assert_eq!(short(""), "en");

    let config = LocaleCookie {
        supported: vec!["en".into(), "pt_BR".into()],
        ..LocaleCookie::default()
    };
    assert_eq!(config.resolve(Some("pt_BR")), "pt_BR");
    assert_eq!(config.resolve(Some("xx")), "en");
    assert_eq!(config.resolve(None), "en");

    assert_eq!(
        safe_referer(Some("https://app.test/a?b"), "app.test"),
        "https://app.test/a?b"
    );
    assert_eq!(safe_referer(Some("https://evil.test/a"), "app.test"), "/");
    assert_eq!(
        safe_referer(Some("https://app.test@evil.test/"), "app.test"),
        "/"
    );
    assert_eq!(safe_referer(None, "app.test"), "/");
}

fn app() -> Application {
    let env = Env::from_iter::<Vec<(String, String)>>(vec![
        (
            "APP_KEY".into(),
            "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".into(),
        ),
        ("LOCALE_COOKIE_SUPPORTED".into(), "en, pt_BR".into()),
    ]);
    Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(LocaleCookieServiceProvider);
        })
        .with_routing(|route, _| {
            route.web(|route| {
                route.get("/locale/{locale}", switch_locale);
                route
                    .get("/", || async { locale().unwrap_or_default() })
                    .middleware(set_locale);
            });
        })
        .create()
}

#[tokio::test]
async fn switch_sets_the_cookie_and_redirects_safely() {
    let app = app();
    let response = app
        .get("http://localhost/locale/pt_BR")
        .header("referer", "http://localhost/docs")
        .await;
    response
        .assert_status(302)
        .assert_header("location", "http://localhost/docs");
    let cookie = response.header("set-cookie").unwrap_or_default().to_owned();
    assert!(cookie.starts_with("locale="), "{cookie}");

    let fallback = app
        .get("http://localhost/locale/xx")
        .header("referer", "https://evil.test/")
        .await;
    fallback.assert_header("location", "/");
}

#[tokio::test]
async fn middleware_falls_back_without_a_cookie() {
    let response = app().get("/").await;
    response.assert_ok();
    assert_eq!(response.text(), "en");
}
