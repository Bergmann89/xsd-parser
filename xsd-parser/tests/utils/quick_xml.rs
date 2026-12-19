use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use quick_xml::{escape::unescape, events::BytesText, Reader};
use xsd_parser_runtime::quick_xml::{
    DeserializeAsync, DeserializeSync, ErrorReader, Event, IoReader, SerializeHelper,
    SerializeSync, Serializer, SliceReader, WithDeserializer, WithSerializer, Writer, XmlReader,
};

pub fn quick_xml_read_test<T, P>(path: P) -> T
where
    P: AsRef<Path>,
    T: DeserializeSync<'static, ErrorReader<IoReader<BufReader<File>>>>,
    T::Error: Debug,
{
    quick_xml_read_test_result::<T, _>(path).unwrap()
}

#[allow(clippy::missing_errors_doc)]
pub fn quick_xml_read_test_result<T, P>(path: P) -> Result<T, T::Error>
where
    P: AsRef<Path>,
    T: DeserializeSync<'static, ErrorReader<IoReader<BufReader<File>>>>,
    T::Error: Debug,
{
    let reader = File::open(path).unwrap();
    let reader = BufReader::new(reader);
    let mut reader = IoReader::new(reader).with_error_info();

    T::deserialize(&mut reader)
}

pub async fn quick_xml_read_test_async<T, P>(path: P) -> T
where
    P: AsRef<Path>,
    T: DeserializeAsync<'static, ErrorReader<IoReader<tokio::io::BufReader<tokio::fs::File>>>>,
    T::Error: Debug,
{
    let reader = tokio::fs::File::open(path).await.unwrap();
    let reader = tokio::io::BufReader::new(reader);
    let mut reader = IoReader::new(reader).with_error_info();

    T::deserialize_async(&mut reader).await.unwrap()
}

pub fn quick_xml_write_test<T, P>(value: &T, root: &str, path: P)
where
    P: AsRef<Path>,
    T: WithSerializer,
{
    quick_xml_write_test_impl(value, Some(root), SerializeHelper::default(), path);
}

pub fn quick_xml_write_test_with_helper<T, P>(
    value: &T,
    root: &str,
    helper: SerializeHelper,
    path: P,
) where
    P: AsRef<Path>,
    T: WithSerializer,
{
    quick_xml_write_test_impl(value, Some(root), helper, path);
}

pub fn quick_xml_write_test_default_root<T, P>(value: &T, path: P)
where
    P: AsRef<Path>,
    T: WithSerializer,
{
    quick_xml_write_test_impl(value, None, SerializeHelper::default(), path);
}

/// Reads documents that only differ in the names of their child elements.
/// The valid ones are also written and compared with the input.
#[track_caller]
pub fn check_children<T>(root: &str, valid: &[&str], invalid: &[&str])
where
    T: WithDeserializer + WithSerializer,
{
    for children in valid {
        let value = match read_children::<T>(root, children) {
            Ok(value) => value,
            Err(err) => panic!("`{children}` was rejected: {err}"),
        };

        let mut writer = Writer::new(Vec::new());
        value.serialize(root, &mut writer).unwrap();
        let written = String::from_utf8(writer.into_inner()).unwrap();

        assert_eq!(child_names(&written), *children, "written: {written}");
    }

    for children in invalid {
        assert!(
            read_children::<T>(root, children).is_err(),
            "`{children}` was accepted"
        );
    }
}

fn read_children<T>(root: &str, children: &str) -> Result<T, String>
where
    T: WithDeserializer,
{
    let children = children
        .split_whitespace()
        .flat_map(|name| ["<", name, ">1</", name, ">"])
        .collect::<String>();
    let xml = format!(r#"<{root} xmlns="http://example.com">{children}</{root}>"#);

    T::deserialize(&mut SliceReader::new(&xml)).map_err(|err| err.to_string())
}

/// Returns the local names of all elements below the root.
fn child_names(xml: &str) -> String {
    xml.split('<')
        .skip(2)
        .filter(|tag| !tag.starts_with('/'))
        .filter_map(|tag| tag.split(['>', ' ', '/']).next())
        .map(|name| name.rsplit(':').next().unwrap_or(name))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quick_xml_write_test_impl<T, P>(value: &T, root: Option<&str>, helper: SerializeHelper, path: P)
where
    P: AsRef<Path>,
    T: WithSerializer,
{
    let mut content = Vec::new();
    let mut writer = Writer::new(&mut content);

    let mut actual = FilteredIter::new(
        value
            .serializer(root, true)
            .unwrap()
            .into_iter_with(helper)
            .map(|ret| ret.unwrap()),
    );
    let mut expected = FilteredIter::new(IterReader::from_file(path));

    let (actual, expected) = loop {
        let actual = actual.next().unwrap_or(Event::Eof);
        let expected = expected.next().unwrap_or(Event::Eof);

        match quick_xml_event_cmp(&actual, &expected) {
            None => return,
            Some(true) => (),
            Some(false) => break (actual, expected),
        }

        writer.write_event(actual).unwrap();
    };

    println!("=== actual: {actual:?}");
    println!("=== expected: {expected:?}");

    let content = std::str::from_utf8(&content).unwrap();

    println!("=== content: {content}");

    panic!("Unexpected event")
}

/* Misc */

pub(super) struct IterReader<R> {
    reader: Option<Reader<R>>,
    buffer: Vec<u8>,
}

impl IterReader<BufReader<File>> {
    pub(super) fn from_file<P>(path: P) -> Self
    where
        P: AsRef<Path>,
    {
        Self {
            reader: Some(Reader::from_file(path).unwrap()),
            buffer: Vec::new(),
        }
    }
}

impl<'a> IterReader<&'a [u8]> {
    pub(super) fn from_str(s: &'a str) -> Self {
        Self {
            reader: Some(Reader::from_str(s)),
            buffer: Vec::new(),
        }
    }
}

impl<R> Iterator for IterReader<R>
where
    R: BufRead,
{
    type Item = Event<'static>;

    fn next(&mut self) -> Option<Self::Item> {
        let reader = self.reader.as_mut()?;
        let event = reader.read_event_into(&mut self.buffer).unwrap();

        if matches!(&event, Event::Eof) {
            self.reader = None;
        }

        Some(event.into_owned())
    }
}

pub(super) struct FilteredIter<'a, I>
where
    I: IntoIterator<Item = Event<'a>>,
{
    iter: I::IntoIter,
    pending: Option<Event<'static>>,
}

impl<'a, I> FilteredIter<'a, I>
where
    I: IntoIterator<Item = Event<'a>>,
{
    pub(super) fn new(iter: I) -> Self {
        Self {
            iter: iter.into_iter(),
            pending: None,
        }
    }
}

impl<'a, I> Iterator for FilteredIter<'a, I>
where
    I: IntoIterator<Item = Event<'a>>,
{
    type Item = Event<'static>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut text = String::new();

        loop {
            match self.pending.take().or_else(|| self.iter.next()) {
                Some(Event::Decl(_) | Event::Comment(_)) => (),
                Some(Event::Text(x)) => {
                    text.push_str(&x);
                }
                Some(Event::GeneralRef(x)) => {
                    use std::fmt::Write;

                    write!(text, "&{};", &*x).unwrap();
                }
                Some(event) if text.trim().is_empty() => return Some(event.into_owned()),
                Some(event) => {
                    self.pending = Some(event.into_owned());

                    return Some(Event::Text(BytesText::from_escaped(text)));
                }
                None if !text.trim().is_empty() => {
                    return Some(Event::Text(BytesText::from_escaped(text)))
                }
                None => return None,
            }
        }
    }
}

pub(super) fn quick_xml_event_cmp(a: &Event<'_>, b: &Event<'_>) -> Option<bool> {
    match (a, b) {
        (Event::Start(a), Event::Start(b)) | (Event::Empty(a), Event::Empty(b)) => {
            let mut attribs_a = a.attributes().collect::<Result<Vec<_>, _>>().unwrap();
            let mut attribs_b = b.attributes().collect::<Result<Vec<_>, _>>().unwrap();

            attribs_a.sort_by(|a, b| (&a.key, &a.value).cmp(&(&b.key, &b.value)));
            attribs_b.sort_by(|a, b| (&a.key, &a.value).cmp(&(&b.key, &b.value)));

            Some(a.name() == b.name() && attribs_a == attribs_b)
        }
        (Event::End(a), Event::End(b)) => Some(a.name() == b.name()),
        (Event::Text(a), Event::Text(b)) => Some(quick_xml_bytes_text_cmp(a, b)),
        (Event::GeneralRef(a), Event::GeneralRef(b)) => Some(a.trim_ascii() == b.trim_ascii()),
        (Event::Eof, Event::Eof) => None,
        (_, _) => Some(false),
    }
}

fn quick_xml_bytes_text_cmp(a: &BytesText<'_>, b: &BytesText<'_>) -> bool {
    let a = unescape(a).unwrap();
    let b = unescape(b).unwrap();

    a.trim() == b.trim()
}
