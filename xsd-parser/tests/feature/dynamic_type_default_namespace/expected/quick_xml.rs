use core::fmt::Debug;
use xsd_parser_runtime::{
    misc::{Namespace, NamespacePrefix},
    quick_xml::{
        BoxedSerializer, ElementNamespace, Error, RootNames, WithBoxedSerializer, WithDeserializer,
        WithSerializer, XsiTypeSerializer,
    },
    AsAny,
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub const NS_TNS: Namespace = Namespace::new_const(b"http://example.com");
pub const NS_S: Namespace = Namespace::new_const(b"http://example.com/shapes");
pub const PREFIX_XS: NamespacePrefix = NamespacePrefix::new_const(b"xs");
pub const PREFIX_XML: NamespacePrefix = NamespacePrefix::new_const(b"xml");
pub const PREFIX_XSI: NamespacePrefix = NamespacePrefix::new_const(b"xsi");
pub const PREFIX_TNS: NamespacePrefix = NamespacePrefix::new_const(b"tns");
pub const PREFIX_S: NamespacePrefix = NamespacePrefix::new_const(b"s");
pub type Drawing = DrawingType;
#[derive(Debug)]
pub struct DrawingType {
    pub point: Vec<PointType>,
}
impl WithSerializer for DrawingType {
    type Serializer<'x> = quick_xml_serialize::DrawingTypeSerializer<'x>;
    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        WithSerializer::serializer_with_namespace(self, name, ElementNamespace::Unknown, is_root)
    }
    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        Ok(quick_xml_serialize::DrawingTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::DrawingTypeSerializerState::Init__),
            name: name.unwrap_or("tns:Drawing"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for DrawingType {
    type Deserializer = quick_xml_deserialize::DrawingTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(Some(b"http://example.com"), b"Drawing")];
}
#[derive(Debug)]
pub struct PointType(pub Box<dyn PointTypeTrait>);
pub trait PointTypeTrait: Debug + AsAny + WithBoxedSerializer {}
impl PointType {
    pub fn new<T: PointTypeTrait + 'static>(value: T) -> Self {
        Self(Box::new(value))
    }
}
impl WithSerializer for PointType {
    type Serializer<'x> = BoxedSerializer<'x>;
    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        WithSerializer::serializer_with_namespace(self, name, ElementNamespace::Unknown, is_root)
    }
    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        if (*self.0).as_any().is::<ColoredPointType>() {
            return Ok(Box::new(
                XsiTypeSerializer::new(
                    self.0.serializer(Some("s:ColoredPoint"), is_root)?,
                    name.unwrap_or("s:Point"),
                    is_root,
                )
                .with_namespace(namespace)
                .with_type_namespace(NS_S),
            ));
        }
        self.0.serializer_with_namespace(name, namespace, is_root)
    }
}
impl WithDeserializer for PointType {
    type Deserializer = quick_xml_deserialize::PointTypeDeserializer;
}
#[derive(Debug)]
pub struct PointDyn {
    pub x: i32,
}
impl PointTypeTrait for PointDyn {}
impl WithSerializer for PointDyn {
    type Serializer<'x> = quick_xml_serialize::PointDynSerializer<'x>;
    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        WithSerializer::serializer_with_namespace(self, name, ElementNamespace::Unknown, is_root)
    }
    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        Ok(quick_xml_serialize::PointDynSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::PointDynSerializerState::Init__),
            name: name.unwrap_or("s:Point"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for PointDyn {
    type Deserializer = quick_xml_deserialize::PointDynDeserializer;
}
#[derive(Debug)]
pub struct ColoredPointType {
    pub x: i32,
    pub color: String,
}
impl PointTypeTrait for ColoredPointType {}
impl WithSerializer for ColoredPointType {
    type Serializer<'x> = quick_xml_serialize::ColoredPointTypeSerializer<'x>;
    fn serializer<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        WithSerializer::serializer_with_namespace(self, name, ElementNamespace::Unknown, is_root)
    }
    fn serializer_with_namespace<'ser>(
        &'ser self,
        name: Option<&'ser str>,
        namespace: ElementNamespace,
        is_root: bool,
    ) -> Result<Self::Serializer<'ser>, Error> {
        Ok(quick_xml_serialize::ColoredPointTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ColoredPointTypeSerializerState::Init__),
            name: name.unwrap_or("s:ColoredPoint"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ColoredPointType {
    type Deserializer = quick_xml_deserialize::ColoredPointTypeDeserializer;
}
pub mod quick_xml_deserialize {
    use core::mem::replace;
    use xsd_parser_runtime::quick_xml::{
        BytesStart, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerEvent,
        DeserializerOutput, DeserializerResult, ElementHandlerOutput, Error, ErrorKind, Event,
        QName, RawByteStr, WithDeserializer,
    };
    #[derive(Debug)]
    pub struct DrawingTypeDeserializer {
        point: Vec<super::PointType>,
        state__: Box<DrawingTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum DrawingTypeDeserializerState {
        Init__,
        Point(Option<<super::PointType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl DrawingTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                point: Vec::new(),
                state__: Box::new(DrawingTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: DrawingTypeDeserializerState,
        ) -> Result<(), Error> {
            use DrawingTypeDeserializerState as S;
            match state {
                S::Point(Some(deserializer)) => self.store_point(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_point(&mut self, value: super::PointType) -> Result<(), Error> {
            self.point.push(value);
            Ok(())
        }
        fn handle_point<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::PointType>,
            fallback: &mut Option<DrawingTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DrawingTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                }
                if let Some(fallback) = fallback.take() {
                    self.finish_state(helper, fallback)?;
                }
                if self.point.len() < 1usize {
                    fallback.get_or_insert(S::Point(None));
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                } else {
                    *self.state__ = S::Done__;
                    return Ok(ElementHandlerOutput::from_event(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_point(data)?;
                    *self.state__ = S::Point(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Point(Some(deserializer)));
                    *self.state__ = S::Point(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::DrawingType> for DrawingTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DrawingType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DrawingType> {
            use DrawingTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Point(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_point(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::Point(None);
                        event
                    }
                    (S::Point(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::PointType as WithDeserializer>::init_with_name(
                            helper,
                            event,
                            Some(&super::NS_TNS),
                            b"point",
                        )?;
                        match self.handle_point(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::DrawingType, Error> {
            let state = replace(&mut *self.state__, DrawingTypeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::DrawingType {
                point: helper.finish_vec(1usize, None, self.point)?,
            })
        }
    }
    #[derive(Debug)]
    pub enum PointTypeDeserializer {
        Point(<super::PointDyn as WithDeserializer>::Deserializer),
        ColoredPoint(<super::ColoredPointType as WithDeserializer>::Deserializer),
    }
    impl<'de> Deserializer<'de, super::PointType> for PointTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PointType> {
            Self::init_with_name(helper, event, Some(&super::NS_S), b"Point")
        }
        fn init_with_name(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
            ns: Option<&[u8]>,
            name: &[u8],
        ) -> DeserializerResult<'de, super::PointType> {
            let Some(type_name) = helper.get_dynamic_type_from_tag(&event) else {
                return Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::None,
                    event: DeserializerEvent::None,
                    allow_any: false,
                });
            };
            let type_name = type_name.into_owned();
            if helper.check_start_tag_name(&event, ns, name) {
                let Some(type_name) = helper
                    .get_dynamic_type_from_attrib(&event)?
                    .map(|x| x.into_owned())
                else {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = <super::PointDyn as WithDeserializer>::init(helper, event)?;
                    return Ok(DeserializerOutput {
                        artifact: artifact
                            .map(|x| super::PointType(Box::new(x)), |x| Self::Point(x)),
                        event,
                        allow_any,
                    });
                };
                if matches!(
                    helper.resolve_element_local_name(QName(&type_name), &super::NS_S),
                    Some(b"Point")
                ) {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = <super::PointDyn as WithDeserializer>::init(helper, event)?;
                    return Ok(DeserializerOutput {
                        artifact: artifact
                            .map(|x| super::PointType(Box::new(x)), |x| Self::Point(x)),
                        event,
                        allow_any,
                    });
                }
                if matches!(
                    helper.resolve_element_local_name(QName(&type_name), &super::NS_S),
                    Some(b"ColoredPoint")
                ) {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = <super::ColoredPointType as WithDeserializer>::init(helper, event)?;
                    return Ok(DeserializerOutput {
                        artifact: artifact
                            .map(|x| super::PointType(Box::new(x)), |x| Self::ColoredPoint(x)),
                        event,
                        allow_any,
                    });
                }
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::None,
                event: DeserializerEvent::Continue(event),
                allow_any: false,
            })
        }
        fn next(
            self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PointType> {
            match self {
                Self::Point(x) => {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = x.next(helper, event)?;
                    Ok(DeserializerOutput {
                        artifact: artifact
                            .map(|x| super::PointType(Box::new(x)), |x| Self::Point(x)),
                        event,
                        allow_any,
                    })
                }
                Self::ColoredPoint(x) => {
                    let DeserializerOutput {
                        artifact,
                        event,
                        allow_any,
                    } = x.next(helper, event)?;
                    Ok(DeserializerOutput {
                        artifact: artifact
                            .map(|x| super::PointType(Box::new(x)), |x| Self::ColoredPoint(x)),
                        event,
                        allow_any,
                    })
                }
            }
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::PointType, Error> {
            match self {
                Self::Point(x) => Ok(super::PointType(Box::new(x.finish(helper)?))),
                Self::ColoredPoint(x) => Ok(super::PointType(Box::new(x.finish(helper)?))),
            }
        }
    }
    #[derive(Debug)]
    pub struct PointDynDeserializer {
        x: Option<i32>,
        state__: Box<PointDynDeserializerState>,
    }
    #[derive(Debug)]
    enum PointDynDeserializerState {
        Init__,
        X(Option<<i32 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl PointDynDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                x: None,
                state__: Box::new(PointDynDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: PointDynDeserializerState,
        ) -> Result<(), Error> {
            use PointDynDeserializerState as S;
            match state {
                S::X(Some(deserializer)) => self.store_x(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_x(&mut self, value: i32) -> Result<(), Error> {
            if self.x.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"x")))?;
            }
            self.x = Some(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<PointDynDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PointDynDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::X(None));
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                } else {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_x(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::X(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::PointDyn> for PointDynDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PointDyn> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PointDyn> {
            use PointDynDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::X(None);
                        event
                    }
                    (S::X(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_S),
                            b"x",
                            false,
                        )?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::PointDyn, Error> {
            let state = replace(&mut *self.state__, PointDynDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::PointDyn {
                x: helper.finish_element("x", self.x)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ColoredPointTypeDeserializer {
        x: Option<i32>,
        color: Option<String>,
        state__: Box<ColoredPointTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ColoredPointTypeDeserializerState {
        Init__,
        X(Option<<i32 as WithDeserializer>::Deserializer>),
        Color(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ColoredPointTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                x: None,
                color: None,
                state__: Box::new(ColoredPointTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ColoredPointTypeDeserializerState,
        ) -> Result<(), Error> {
            use ColoredPointTypeDeserializerState as S;
            match state {
                S::X(Some(deserializer)) => self.store_x(deserializer.finish(helper)?)?,
                S::Color(Some(deserializer)) => self.store_color(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_x(&mut self, value: i32) -> Result<(), Error> {
            if self.x.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"x")))?;
            }
            self.x = Some(value);
            Ok(())
        }
        fn store_color(&mut self, value: String) -> Result<(), Error> {
            if self.color.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"color",
                )))?;
            }
            self.color = Some(value);
            Ok(())
        }
        fn handle_x<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, i32>,
            fallback: &mut Option<ColoredPointTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ColoredPointTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::X(None));
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                } else {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_x(data)?;
                    *self.state__ = S::Color(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::X(Some(deserializer)));
                    *self.state__ = S::Color(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_color<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ColoredPointTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ColoredPointTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Color(None));
                if matches!(&fallback, Some(S::Init__)) {
                    return Ok(ElementHandlerOutput::break_(event, allow_any));
                } else {
                    return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
                }
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_color(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Color(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ColoredPointType> for ColoredPointTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ColoredPointType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ColoredPointType> {
            use ColoredPointTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::X(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Color(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_color(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (_, Event::End(_)) => {
                        if let Some(fallback) = fallback.take() {
                            self.finish_state(helper, fallback)?;
                        }
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => {
                        fallback.get_or_insert(S::Init__);
                        *self.state__ = S::X(None);
                        event
                    }
                    (S::X(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_S),
                            b"x",
                            false,
                        )?;
                        match self.handle_x(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Color(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_S),
                            b"color",
                            false,
                        )?;
                        match self.handle_color(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Break(event), false);
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            Ok(DeserializerOutput {
                artifact: DeserializerArtifact::Deserializer(self),
                event,
                allow_any,
            })
        }
        fn finish(
            mut self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::ColoredPointType, Error> {
            let state = replace(
                &mut *self.state__,
                ColoredPointTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ColoredPointType {
                x: helper.finish_element("x", self.x)?,
                color: helper.finish_element("color", self.color)?,
            })
        }
    }
}
pub mod quick_xml_serialize {
    use xsd_parser_runtime::quick_xml::{
        BytesEnd, BytesStart, ElementNamespace, Error, Event, IterSerializer, SerializeHelper,
        Serializer, WithSerializer,
    };
    #[derive(Debug)]
    pub struct DrawingTypeSerializer<'ser> {
        pub(super) value: &'ser super::DrawingType,
        pub(super) state: Box<DrawingTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum DrawingTypeSerializerState<'ser> {
        Init__,
        Point(IterSerializer<'ser, &'ser [super::PointType], super::PointType>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> DrawingTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    DrawingTypeSerializerState::Init__ => {
                        *self.state = DrawingTypeSerializerState::Point(
                            IterSerializer::new(&self.value.point[..], Some("tns:point"), false)
                                .with_namespace(ElementNamespace::Namespace(super::NS_TNS)),
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Namespace(super::NS_TNS)
                        } else {
                            self.namespace.clone()
                        };
                        self.name = helper.element_name(self.name, &namespace);
                        let mut bytes = BytesStart::new(self.name);
                        helper.begin_ns_scope();
                        helper.write_xmlns_for_element(&mut bytes, self.name, &namespace);
                        if self.is_root {
                            helper.write_default_namespace(&mut bytes, self.name, &namespace);
                        }
                        if self.is_root {
                            helper.write_xmlns(
                                &mut bytes,
                                Some(&super::PREFIX_XSI),
                                &super::NS_XSI,
                            );
                            helper.write_xmlns_unless_default(
                                &mut bytes,
                                Some(&super::PREFIX_TNS),
                                &super::NS_TNS,
                            );
                            helper.write_xmlns(&mut bytes, Some(&super::PREFIX_S), &super::NS_S);
                        }
                        return Ok(Some(Event::Start(bytes)));
                    }
                    DrawingTypeSerializerState::Point(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = DrawingTypeSerializerState::End__,
                    },
                    DrawingTypeSerializerState::End__ => {
                        *self.state = DrawingTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    DrawingTypeSerializerState::Done__ => return Ok(None),
                    DrawingTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for DrawingTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = DrawingTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct PointDynSerializer<'ser> {
        pub(super) value: &'ser super::PointDyn,
        pub(super) state: Box<PointDynSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum PointDynSerializerState<'ser> {
        Init__,
        X(<i32 as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> PointDynSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    PointDynSerializerState::Init__ => {
                        *self.state =
                            PointDynSerializerState::X(WithSerializer::serializer_with_namespace(
                                &self.value.x,
                                Some("s:x"),
                                ElementNamespace::Namespace(super::NS_S),
                                false,
                            )?);
                        let namespace = if self.is_root {
                            ElementNamespace::Namespace(super::NS_S)
                        } else {
                            self.namespace.clone()
                        };
                        self.name = helper.element_name(self.name, &namespace);
                        let mut bytes = BytesStart::new(self.name);
                        helper.begin_ns_scope();
                        helper.write_xmlns_for_element(&mut bytes, self.name, &namespace);
                        if self.is_root {
                            helper.write_default_namespace(&mut bytes, self.name, &namespace);
                        }
                        if self.is_root {
                            helper.write_xmlns_unless_default(
                                &mut bytes,
                                Some(&super::PREFIX_S),
                                &super::NS_S,
                            );
                        }
                        return Ok(Some(Event::Start(bytes)));
                    }
                    PointDynSerializerState::X(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = PointDynSerializerState::End__,
                    },
                    PointDynSerializerState::End__ => {
                        *self.state = PointDynSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    PointDynSerializerState::Done__ => return Ok(None),
                    PointDynSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for PointDynSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = PointDynSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ColoredPointTypeSerializer<'ser> {
        pub(super) value: &'ser super::ColoredPointType,
        pub(super) state: Box<ColoredPointTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ColoredPointTypeSerializerState<'ser> {
        Init__,
        X(<i32 as WithSerializer>::Serializer<'ser>),
        Color(<String as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ColoredPointTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ColoredPointTypeSerializerState::Init__ => {
                        *self.state = ColoredPointTypeSerializerState::X(
                            WithSerializer::serializer_with_namespace(
                                &self.value.x,
                                Some("s:x"),
                                ElementNamespace::Namespace(super::NS_S),
                                false,
                            )?,
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Namespace(super::NS_S)
                        } else {
                            self.namespace.clone()
                        };
                        self.name = helper.element_name(self.name, &namespace);
                        let mut bytes = BytesStart::new(self.name);
                        helper.begin_ns_scope();
                        helper.write_xmlns_for_element(&mut bytes, self.name, &namespace);
                        if self.is_root {
                            helper.write_default_namespace(&mut bytes, self.name, &namespace);
                        }
                        if self.is_root {
                            helper.write_xmlns_unless_default(
                                &mut bytes,
                                Some(&super::PREFIX_S),
                                &super::NS_S,
                            );
                        }
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ColoredPointTypeSerializerState::X(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = ColoredPointTypeSerializerState::Color(
                                WithSerializer::serializer_with_namespace(
                                    &self.value.color,
                                    Some("s:color"),
                                    ElementNamespace::Namespace(super::NS_S),
                                    false,
                                )?,
                            )
                        }
                    },
                    ColoredPointTypeSerializerState::Color(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ColoredPointTypeSerializerState::End__,
                        }
                    }
                    ColoredPointTypeSerializerState::End__ => {
                        *self.state = ColoredPointTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ColoredPointTypeSerializerState::Done__ => return Ok(None),
                    ColoredPointTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ColoredPointTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ColoredPointTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
}
