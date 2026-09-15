use google_search_console_api::SearchConsoleApi;
use yup_oauth2::AccessToken;

async fn test_token() -> AccessToken {
    // 認証
    let secret = yup_oauth2::read_service_account_key("./test.json")
        .await
        .expect("test.json");
    let auth = yup_oauth2::ServiceAccountAuthenticator::builder(secret)
        .build()
        .await
        .unwrap();
    let scopes = &["https://www.googleapis.com/auth/webmasters"];

    let token = auth.token(scopes).await;
    assert!(token.is_ok(), "{}", token.err().unwrap().to_string());
    token.unwrap()
}

#[tokio::test]
async fn test_sitemaps() {
    let test_site =
        std::env::var("TEST_SITE_URL").expect("TEST_SITE_URL environment variable is required");
    let test_sitemap = std::env::var("TEST_SITEMAP_URL")
        .expect("TEST_SITEMAP_URL environment variable is required");
    let token = test_token().await;
    println!("{:?}", token);
    let res = SearchConsoleApi::sitemaps()
        .submit(
            token.token().expect("access token"),
            &test_site,
            &test_sitemap,
        )
        .await;
    assert!(res.is_ok(), "{:?}", res.err().unwrap().to_string());

    let res = SearchConsoleApi::sitemaps()
        .list(token.token().expect("access token"), &test_site)
        .await;
    assert!(res.is_ok(), "{:?}", res.err());

    let sitemap = res.unwrap();
    assert_ne!(sitemap.sitemap.len(), 0);

    for row in sitemap.sitemap {
        let path = row.path.unwrap_or_default();
        let res = SearchConsoleApi::sitemaps()
            .get(
                token.token().expect("access token"),
                &test_site,
                path.as_str(),
            )
            .await;
        assert!(res.is_ok(), "{:?}", res.err());
        println!("{:?}", res.unwrap())
    }
    let res = SearchConsoleApi::sitemaps()
        .delete(
            token.token().expect("access token"),
            &test_site,
            &test_sitemap,
        )
        .await;
    assert!(res.is_ok(), "{:?}", res.err());
}
