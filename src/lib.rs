pub mod template;

pub fn parse_ints(s: &str) -> Vec<i64> {
    s.lines().filter_map(|t| t.parse().ok()).collect()
}

pub fn parse_chars(s: &str) -> Vec<&str> {
    s.trim().split("").filter(|c| !c.is_empty()).collect()
}
