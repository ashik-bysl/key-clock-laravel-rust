/// Checks a password against a Keycloak policy string such as `length(8) and digits(1)`.
/// Terms this server does not know are ignored.
pub fn check(policy: Option<&str>, username: &str, password: &str) -> Result<(), String> {
    for term in policy.unwrap_or_default().split(" and ") {
        let (name, argument) = parse(term.trim());
        let count = |matches: fn(&char) -> bool| password.chars().filter(matches).count();

        let failure = match (name, argument) {
            ("length", Some(minimum)) if password.chars().count() < minimum => {
                Some(format!("minimum length {minimum}"))
            }
            ("digits", Some(minimum)) if count(|c| c.is_ascii_digit()) < minimum => {
                Some(format!("must contain at least {minimum} numerical digits"))
            }
            ("lowerCase", Some(minimum)) if count(|c| c.is_lowercase()) < minimum => {
                Some(format!("must contain at least {minimum} lower case characters"))
            }
            ("upperCase", Some(minimum)) if count(|c| c.is_uppercase()) < minimum => {
                Some(format!("must contain at least {minimum} upper case characters"))
            }
            ("specialChars", Some(minimum)) if count(is_special) < minimum => {
                Some(format!("must contain at least {minimum} special characters"))
            }
            ("notUsername", _) if password.to_lowercase() == username.to_lowercase() => {
                Some("must not be equal to the username".to_string())
            }
            _ => None,
        };

        if let Some(rule) = failure {
            return Err(format!("Invalid password: {rule}."));
        }
    }

    Ok(())
}

fn parse(term: &str) -> (&str, Option<usize>) {
    match term.split_once('(') {
        Some((name, rest)) => (name.trim(), rest.trim_end_matches(')').trim().parse().ok()),
        None => (term, None),
    }
}

fn is_special(character: &char) -> bool {
    !character.is_alphanumeric() && !character.is_whitespace()
}
