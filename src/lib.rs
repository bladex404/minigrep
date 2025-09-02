use std::collections::HashMap;

pub fn search<'a>(query: &str, contents: &'a str) -> HashMap<usize, &'a str> {
    let mut map = HashMap::new();
    for (index, line) in contents.lines().enumerate() {
        if line.contains(query) {
            map.insert(index + 1, line);
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "safe";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(
            search(query, contents).get(&2),
            Some(&"safe, fast, productive.")
        );
    }
}
