use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::{Deserialize, Serialize};
use xsd_parser_runtime::quick_xml::Event;

use super::quick_xml::{quick_xml_event_cmp, FilteredIter, IterReader};

pub fn serde_quick_xml_read_test<T, P>(path: P) -> T
where
    P: AsRef<Path>,
    T: for<'de> Deserialize<'de>,
{
    let reader = File::open(path).unwrap();
    let reader = BufReader::new(reader);

    quick_xml::de::from_reader::<_, T>(reader).unwrap()
}

pub fn serde_xml_rs_read_test<T, P>(path: P) -> T
where
    P: AsRef<Path>,
    T: for<'de> Deserialize<'de>,
{
    let reader = File::open(path).unwrap();

    serde_xml_rs::from_reader::<T, _>(reader).unwrap()
}

pub fn serde_xml_rs_v7_read_test<T, P>(path: P) -> T
where
    P: AsRef<Path>,
    T: for<'de> Deserialize<'de>,
{
    let reader = File::open(path).unwrap();

    serde_xml_rs_v7::from_reader::<_, T>(reader).unwrap()
}

pub fn serde_xml_rs_write_test<T, P>(value: &T, path: P)
where
    P: AsRef<Path>,
    T: Serialize,
{
    let mut content = Vec::new();
    serde_xml_rs::to_writer(&mut content, value).unwrap();

    serde_xml_rs_compare(&content, path);
}

pub fn serde_xml_rs_v7_write_test<T, P>(value: &T, path: P)
where
    P: AsRef<Path>,
    T: Serialize,
{
    let mut content = Vec::new();
    serde_xml_rs_v7::to_writer(&mut content, value).unwrap();

    serde_xml_rs_compare(&content, path);
}

fn serde_xml_rs_compare<P>(actual: &[u8], expected: P)
where
    P: AsRef<Path>,
{
    let content = std::str::from_utf8(actual).unwrap();

    let mut actual = FilteredIter::new(IterReader::from_str(content));
    let mut expected = FilteredIter::new(IterReader::from_file(expected));

    let (actual, expected) = loop {
        let expected = expected.next().unwrap_or(Event::Eof);
        let actual = actual.next().unwrap_or(Event::Eof);

        match quick_xml_event_cmp(&actual, &expected) {
            None => return,
            Some(true) => (),
            Some(false) => break (actual, expected),
        }
    };

    println!("=== actual: {actual:?}");
    println!("=== expected: {expected:?}");
    println!("=== content: {content}");

    panic!("Unexpected event")
}
