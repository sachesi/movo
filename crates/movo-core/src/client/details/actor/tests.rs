use super::parse_actor_html;

#[test]
fn parses_actor_pages() {
    let actor = parse_actor_html(
        r#"<div class="b-post__title"><span class="t1">Name</span><span class="t2">Original</span></div><div class="b-sidecover"><img src="photo.jpg"></div><table class="b-post__info"><tr><td>Дата рождения:</td><td>1 Jan</td></tr><tr><td>Карьера:</td><td><a>Actor</a></td></tr></table>"#,
    );
    assert_eq!(actor.name, "Name");
    assert_eq!(actor.careers, vec!["Actor"]);
}
