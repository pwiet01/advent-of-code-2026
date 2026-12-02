pub mod template;

pub fn parse_ints(s: &str) -> Vec<i64> {
    s.lines().filter_map(|t| t.parse().ok()).collect()
}
