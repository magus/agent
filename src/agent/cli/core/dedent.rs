pub(crate) fn dedent(text: &str) -> String {
    let line_list: Vec<_> = text.lines().collect();
    let Some(first) = line_list.iter().position(|line| !line.trim().is_empty()) else {
        return String::new();
    };
    let last = line_list
        .iter()
        .rposition(|line| !line.trim().is_empty())
        .unwrap();
    let line_list = &line_list[first..=last];

    let indent = line_list
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().take_while(|c| c.is_whitespace()).count())
        .min()
        .unwrap();

    line_list
        .iter()
        .map(|line| {
            if line.trim().is_empty() {
                return "";
            }
            let (start, _) = line.char_indices().nth(indent).unwrap();
            &line[start..]
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::dedent;

    #[test]
    fn keeps_relative_indentation_and_interior_blank_lines() {
        assert_eq!(
            dedent("\n  first\n    second\n  \n  third\n  "),
            "first\n  second\n\nthird"
        );
        assert_eq!(dedent("  one\n\u{2003}two"), " one\ntwo");
        assert_eq!(dedent("\n  \n\t"), "");
    }
}
