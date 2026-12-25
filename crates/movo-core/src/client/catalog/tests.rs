use super::parse_catalog_html;

#[test]
fn catalog_uses_secure_lazy_poster_url() {
    let items = parse_catalog_html(
        r#"<div class="b-content__inline_item">
                <div class="b-content__inline_item-cover">
                    <img src="placeholder.gif" data-src="http://statichdrezka.ac/poster.jpg">
                </div>
                <div class="b-content__inline_item-link"><a href="/1-test.html">Test</a></div>
            </div>"#,
    );

    assert_eq!(
        items[0].poster_url.as_deref(),
        Some("https://statichdrezka.ac/poster.jpg")
    );
}
