//! The location of the element being read.

use std::collections::HashMap;
use std::fmt::Write;

use xsd_parser_xpath::QName;

/// The path of the open elements in the style of SVRL: `/a:b[1]/c[2]`, names as written, the
/// position counted among the siblings with the same expanded name.
#[derive(Debug)]
pub(super) struct Location {
    /// The document node first, then every open element, innermost last.
    segments: Vec<Segment>,
}

impl Location {
    pub(super) fn new() -> Self {
        Self {
            segments: vec![Segment::default()],
        }
    }

    /// Enters the element `name`, written as `written` in the document.
    pub(super) fn push(&mut self, written: &str, name: &QName) {
        let position = self.segments.last_mut().map_or(1, |parent| {
            let count = parent.children.entry(name.clone()).or_default();
            *count = count.saturating_add(1);

            *count
        });
        self.segments.push(Segment {
            name: written.to_owned(),
            position,
            children: HashMap::new(),
        });
    }

    /// Leaves the innermost element. The stream rejects unbalanced input before it gets here.
    pub(super) fn pop(&mut self) {
        self.segments.pop();
    }

    pub(super) fn path(&self) -> String {
        self.segments
            .iter()
            .skip(1)
            .fold(String::new(), |mut path, segment| {
                let _ = write!(path, "/{}[{}]", segment.name, segment.position);

                path
            })
    }
}

/// One level of the [`Location`].
#[derive(Debug, Default)]
struct Segment {
    /// The name as written, empty for the document node.
    name: String,
    /// The position among the siblings with the same expanded name.
    position: usize,
    /// How often each expanded name occurred among the children so far.
    children: HashMap<QName, usize>,
}

#[cfg(test)]
mod tests {
    use xsd_parser_xpath::QName;

    use super::Location;

    #[test]
    fn positions_count_per_parent_and_expanded_name() {
        let (a, b) = (QName::new("urn:a", "x"), QName::new("urn:b", "x"));
        let mut location = Location::new();
        location.push("r", &QName::local("r"));
        location.push("a:x", &a);
        location.pop();
        location.push("b:x", &b);
        location.pop();
        location.push("a:x", &a);
        location.push("a:x", &a);

        assert_eq!(location.path(), "/r[1]/a:x[2]/a:x[1]");
    }
}
