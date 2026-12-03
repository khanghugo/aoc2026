pub fn text_to_lines(s: &str) -> Vec<&str> {
    s.trim().split('\n').collect()
}
