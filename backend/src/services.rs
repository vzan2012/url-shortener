pub fn is_valid_url(input: &str) -> bool {
    if input.len() > 2048 {
        return false;
    }

    match url::Url::parse(input) {
        Ok(parsed) => parsed.scheme() == "http" || parsed.scheme() == "https",
        Err(_) => false,
    }
}
