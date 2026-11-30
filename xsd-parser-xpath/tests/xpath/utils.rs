pub(crate) fn corpus() -> Vec<String> {
    include_str!("../xpaths")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| quick_xml::escape::unescape(line).unwrap().into_owned())
        .collect()
}
