use super::parse_comments;

#[test]
fn parses_comment_pages() {
    let comments = parse_comments(
        r#"<div class="comments-tree-item" data-id="c1" data-indent="2"><span class="name">User</span><span class="date">оставлен Today</span><div class="text"><div>Hello <b>world</b></div></div><span class="b-comment__like_it" data-likes_num="7"></span></div>"#,
        r#"<div class="b-navigation"><a>1</a><a>3</a><a>Next</a></div>"#,
        1,
    );
    assert_eq!(comments.items[0].text, "Hello world");
    assert_eq!(comments.total_pages, 3);
}
