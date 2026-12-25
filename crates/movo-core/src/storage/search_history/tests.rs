use super::with_query;

#[test]
fn recent_queries_deduplicate_and_cap() {
    let values = with_query(
        (0..20).map(|value| format!("Query {value}")).collect(),
        "query 4",
    );

    assert_eq!(values.first().unwrap(), "query 4");
    assert_eq!(values.len(), 20);
    assert_eq!(
        values
            .iter()
            .filter(|value| value.eq_ignore_ascii_case("query 4"))
            .count(),
        1
    );
}
