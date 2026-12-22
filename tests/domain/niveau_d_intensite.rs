use lazyweek::domain::NiveauDIntensite;

#[test]
fn it_should_be_deduced_from_the_share_of_the_maximum() {
    let cases = [
        ("aucun commit", 0, 30, NiveauDIntensite::None),
        ("grille vide", 0, 0, NiveauDIntensite::None),
        ("un tiers", 10, 30, NiveauDIntensite::Low),
        ("au-dessus du tiers", 11, 30, NiveauDIntensite::Medium),
        ("deux tiers", 20, 30, NiveauDIntensite::Medium),
        ("au-dessus des deux tiers", 21, 30, NiveauDIntensite::High),
        ("le maximum", 30, 30, NiveauDIntensite::High),
    ];

    for (label, commit_count, maximum, expected) in cases {
        assert_eq!(
            expected,
            NiveauDIntensite::from_counts(commit_count, maximum),
            "{label}",
        );
    }
}
