use app::actions::auth::password_policy::check;

#[test]
fn no_policy_accepts_anything() {
    assert!(check(None, "jo", "").is_ok());
    assert!(check(Some(""), "jo", "x").is_ok());
    assert!(check(Some("   "), "jo", "x").is_ok());
}

#[test]
fn length_counts_characters() {
    let error = check(Some("length(8)"), "jo", "short").expect_err("too short");
    assert!(error.contains("length"), "{error}");
    assert!(check(Some("length(8)"), "jo", "long-enough").is_ok());
    assert!(check(Some("length(3)"), "jo", "äöü").is_ok());
}

#[test]
fn character_classes_are_counted() {
    assert!(check(Some("digits(2)"), "jo", "a1b").is_err());
    assert!(check(Some("digits(2)"), "jo", "a1b2").is_ok());
    assert!(check(Some("lowerCase(1)"), "jo", "ABC").is_err());
    assert!(check(Some("lowerCase(1)"), "jo", "ABc").is_ok());
    assert!(check(Some("upperCase(1)"), "jo", "abc").is_err());
    assert!(check(Some("upperCase(1)"), "jo", "abC").is_ok());
    assert!(check(Some("specialChars(1)"), "jo", "abc1").is_err());
    assert!(check(Some("specialChars(1)"), "jo", "abc!").is_ok());
}

#[test]
fn not_username_rejects_the_username_in_any_case() {
    assert!(check(Some("notUsername"), "jo", "JO").is_err());
    assert!(check(Some("notUsername"), "jo", "other").is_ok());
    assert!(check(Some("notUsername(undefined)"), "jo", "jo").is_err());
}

#[test]
fn terms_combine_and_every_one_must_hold() {
    let policy = Some("length(8) and digits(1)");

    assert!(check(policy, "jo", "abcdefgh").is_err());
    assert!(check(policy, "jo", "abc1").is_err());
    assert!(check(policy, "jo", "abcdefg1").is_ok());
}

#[test]
fn unknown_terms_are_ignored() {
    assert!(check(Some("hashIterations(27500) and length(2)"), "jo", "ab").is_ok());
    assert!(check(Some("length(abc)"), "jo", "x").is_ok());
}
