use super::{paged_path, parse_collections, parse_suggestions};

#[test]
fn paging_keeps_the_query_string_after_the_page_segment() {
    assert_eq!(paged_path("new", 1), "new");
    assert_eq!(paged_path("/announce/", 3), "announce/page/3/");
    assert_eq!(
        paged_path("new?filter=watching", 2),
        "new/page/2/?filter=watching"
    );
}

#[test]
fn parses_unique_suggestions_and_collections() {
    assert_eq!(
        parse_suggestions(
            "<li><span class='enty'>One</span></li><li><span class='enty'>One</span></li>"
        ),
        vec!["One"]
    );
    let collections = parse_collections("<div class='b-content__collections_item' data-url='/collections/a/'><img class='cover' src='a.jpg'><span class='title'>A</span><span class='num'>12</span></div>");
    assert_eq!(collections.len(), 1);
    assert_eq!(collections[0].count, 12);
}
