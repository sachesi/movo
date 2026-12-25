use super::*;

#[test]
fn the_same_country_under_any_of_its_names() {
    assert_eq!(canonical("Россия"), "ru");
    assert_eq!(canonical(" росія "), "ru");
    assert_eq!(canonical("Russia"), "ru");
    assert_eq!(canonical("ru"), "ru");
    assert_eq!(canonical("Корея Южная"), "kr");
    assert_eq!(canonical("Південна Корея"), "kr");
    assert_eq!(canonical("Германия (ФРГ)"), "de");
    assert_eq!(canonical("Малайзия"), "my");
    assert_eq!(canonical("Чехословакия"), "cs");
}

#[test]
fn provider_path_encodes_site_names_with_plus_for_spaces() {
    assert_eq!(
        provider_path("us").as_deref(),
        Some("country/%D0%A1%D0%A8%D0%90/")
    );
    assert_eq!(
        provider_path("kr").as_deref(),
        Some("country/%D0%9A%D0%BE%D1%80%D0%B5%D1%8F+%D0%AE%D0%B6%D0%BD%D0%B0%D1%8F/")
    );
    assert_eq!(provider_path("   "), None);
}

#[test]
fn an_unknown_name_is_kept_as_typed() {
    assert_eq!(canonical(" Атлантида "), "атлантида");
}

#[test]
fn codes_and_names_are_unique() {
    let mut codes = std::collections::HashSet::new();
    let mut names = std::collections::HashSet::new();
    for country in COUNTRIES {
        assert!(codes.insert(country.code), "code {} twice", country.code);
        for name in country.names() {
            assert!(
                names.insert(name.clone()),
                "name {name} under two countries"
            );
        }
    }
    assert_eq!(entries().len(), COUNTRIES.len());
}
