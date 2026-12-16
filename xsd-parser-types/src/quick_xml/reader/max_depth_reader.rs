use quick_xml::events::Event;

use crate::quick_xml::{Error, ErrorKind};

use super::{XmlReader, XmlReaderSync};

/// Implements a [`XmlReader`] that limits the number of nested elements.
///
/// The generated deserializers call each other once per nested element, so a
/// small but deeply nested document can overflow the stack, which aborts the
/// process. Use this reader for documents from untrusted sources, it returns
/// [`ErrorKind::MaxDepthExceeded`] instead.
///
/// How much stack one level needs depends on the schema and the build. It
/// ranges from a few KiB to more than 100 KiB for recursive types with many
/// elements in a debug build.
#[derive(Debug)]
pub struct MaxDepthReader<TInner> {
    inner: TInner,
    depth: Depth,
}

impl<TInner> MaxDepthReader<TInner>
where
    TInner: XmlReader,
{
    /// Create a new [`MaxDepthReader`] instance from the passed reader.
    ///
    /// `max_depth` is the number of elements that may be open at the same time,
    /// including the root element.
    pub fn new(inner: TInner, max_depth: usize) -> Self {
        Self {
            inner,
            depth: Depth {
                current: 0,
                max: max_depth,
            },
        }
    }

    /// Extracts the internal reader from the instance.
    pub fn into_inner(self) -> TInner {
        self.inner
    }
}

impl<TInner> XmlReader for MaxDepthReader<TInner>
where
    TInner: XmlReader,
{
    fn extend_error(&self, error: Error) -> Error {
        self.inner.extend_error(error)
    }
}

impl<'a, TInner> XmlReaderSync<'a> for MaxDepthReader<TInner>
where
    TInner: XmlReaderSync<'a>,
{
    fn read_event(&mut self) -> Result<Event<'a>, Error> {
        let event = self.inner.read_event()?;

        self.depth.update(&event)?;

        Ok(event)
    }
}

#[cfg(feature = "async")]
impl<'a, TInner> super::XmlReaderAsync<'a> for MaxDepthReader<TInner>
where
    TInner: super::XmlReaderAsync<'a>,
{
    type ReadEventFut<'x>
        = ReadEventFut<'a, 'x, TInner>
    where
        TInner: 'x;

    fn read_event_async(&mut self) -> Self::ReadEventFut<'_> {
        ReadEventFut {
            inner: self.inner.read_event_async(),
            depth: &mut self.depth,
        }
    }
}

/// Implements a [`Future`] that is emitted by the [`XmlReaderAsync::read_event_async`]
/// implementation of the [`MaxDepthReader`].
#[derive(Debug)]
#[cfg(feature = "async")]
pub struct ReadEventFut<'a, 'x, TInner>
where
    TInner: super::XmlReaderAsync<'a> + 'x,
{
    inner: TInner::ReadEventFut<'x>,
    depth: &'x mut Depth,
}

#[cfg(feature = "async")]
impl<'a, 'x, TInner> std::future::Future for ReadEventFut<'a, 'x, TInner>
where
    TInner: super::XmlReaderAsync<'a> + 'x,
{
    type Output = Result<Event<'a>, Error>;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        use futures::ready;
        use std::pin::Pin;
        use std::task::Poll;

        let this = self.get_mut();
        let event = ready!(Pin::new(&mut this.inner).poll(cx))?;

        this.depth.update(&event)?;

        Poll::Ready(Ok(event))
    }
}

#[derive(Debug)]
struct Depth {
    current: usize,
    max: usize,
}

impl Depth {
    fn update(&mut self, event: &Event<'_>) -> Result<(), Error> {
        match event {
            Event::Start(_) | Event::Empty(_) if self.current >= self.max => {
                return Err(ErrorKind::MaxDepthExceeded(self.max).into());
            }
            Event::Start(_) => self.current += 1,
            Event::End(_) => self.current = self.current.saturating_sub(1),
            _ => (),
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use quick_xml::events::Event;

    use crate::quick_xml::{Error, ErrorKind, SliceReader};

    use super::{MaxDepthReader, XmlReaderSync};

    macro_rules! assert_max_depth {
        ($result:expr, $max:literal $(,)?) => {{
            let err = $result.unwrap_err();

            assert!(
                matches!(err.kind, ErrorKind::MaxDepthExceeded($max)),
                "unexpected error: {err:?}"
            );
        }};
    }

    #[test]
    fn limits_open_elements() {
        read("<a><b/><b></b><b/></a><a><b/></a>", 2).unwrap();
        assert_max_depth!(read("<a><b><c></c></b></a>", 2), 2);
        assert_max_depth!(read("<a><b><c/></b></a>", 2), 2);
    }

    #[test]
    #[cfg(feature = "async")]
    fn limits_open_elements_async() {
        use futures::executor::block_on;

        block_on(read_async("<a><b/><b></b><b/></a><a><b/></a>", 2)).unwrap();
        assert_max_depth!(block_on(read_async("<a><b><c></c></b></a>", 2)), 2);
        assert_max_depth!(block_on(read_async("<a><b><c/></b></a>", 2)), 2);
    }

    fn read(xml: &str, max_depth: usize) -> Result<(), Error> {
        let mut reader = MaxDepthReader::new(SliceReader::new(xml), max_depth);

        while !matches!(reader.read_event()?, Event::Eof) {}

        Ok(())
    }

    #[cfg(feature = "async")]
    async fn read_async(xml: &str, max_depth: usize) -> Result<(), Error> {
        use crate::quick_xml::XmlReaderAsync;

        let mut reader = MaxDepthReader::new(SliceReader::new(xml), max_depth);

        while !matches!(reader.read_event_async().await?, Event::Eof) {}

        Ok(())
    }
}
