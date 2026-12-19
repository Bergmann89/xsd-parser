use xsd_parser_runtime::{
    misc::{Namespace, NamespacePrefix},
    quick_xml::{ElementNamespace, Error, RootNames, WithDeserializer, WithSerializer},
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub const PREFIX_XS: NamespacePrefix = NamespacePrefix::new_const(b"xs");
pub const PREFIX_XML: NamespacePrefix = NamespacePrefix::new_const(b"xml");
pub const PREFIX_XSI: NamespacePrefix = NamespacePrefix::new_const(b"xsi");
pub type Shiporder = ShiporderType;
#[derive(Debug)]
pub struct ShiporderType {
    pub orderid: String,
    pub orderperson: String,
    pub shipto: ShiporderShiptoType,
    pub item: Vec<ShiporderItemType>,
}
impl WithSerializer for ShiporderType {
    type Serializer<'x> = quick_xml_serialize::ShiporderTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ShiporderTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ShiporderTypeSerializerState::Init__),
            name: name.unwrap_or("shiporder"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ShiporderType {
    type Deserializer = quick_xml_deserialize::ShiporderTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(None, b"shiporder")];
}
#[derive(Debug)]
pub struct ShiporderShiptoType {
    pub name: String,
    pub address: String,
    pub city: String,
    pub country: String,
}
impl WithSerializer for ShiporderShiptoType {
    type Serializer<'x> = quick_xml_serialize::ShiporderShiptoTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ShiporderShiptoTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ShiporderShiptoTypeSerializerState::Init__),
            name: name.unwrap_or("shipto"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ShiporderShiptoType {
    type Deserializer = quick_xml_deserialize::ShiporderShiptoTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(None, b"ShiporderShipto")];
}
#[derive(Debug)]
pub struct ShiporderItemType {
    pub title: String,
    pub note: Option<String>,
    pub quantity: usize,
    pub price: f64,
}
impl WithSerializer for ShiporderItemType {
    type Serializer<'x> = quick_xml_serialize::ShiporderItemTypeSerializer<'x>;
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
        Ok(quick_xml_serialize::ShiporderItemTypeSerializer {
            value: self,
            state: Box::new(quick_xml_serialize::ShiporderItemTypeSerializerState::Init__),
            name: name.unwrap_or("item"),
            namespace,
            is_root,
        })
    }
}
impl WithDeserializer for ShiporderItemType {
    type Deserializer = quick_xml_deserialize::ShiporderItemTypeDeserializer;
    const ROOT_NAMES: RootNames = &[(None, b"ShiporderItem")];
}
pub mod quick_xml_deserialize {
    use core::mem::replace;
    use xsd_parser_runtime::quick_xml::{
        BytesStart, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerEvent,
        DeserializerOutput, DeserializerResult, ElementHandlerOutput, Error, ErrorKind, Event,
        RawByteStr, WithDeserializer,
    };
    #[derive(Debug)]
    pub struct ShiporderTypeDeserializer {
        orderid: String,
        orderperson: Option<String>,
        shipto: Option<super::ShiporderShiptoType>,
        item: Vec<super::ShiporderItemType>,
        state__: Box<ShiporderTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ShiporderTypeDeserializerState {
        Init__,
        Orderperson(Option<<String as WithDeserializer>::Deserializer>),
        Shipto(Option<<super::ShiporderShiptoType as WithDeserializer>::Deserializer>),
        Item(Option<<super::ShiporderItemType as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ShiporderTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            let mut orderid: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if attrib.key.local_name().into_inner().as_bytes() == b"orderid" {
                    helper.read_attrib(&mut orderid, b"orderid", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Self {
                orderid: orderid.ok_or_else(|| ErrorKind::MissingAttribute("orderid".into()))?,
                orderperson: None,
                shipto: None,
                item: Vec::new(),
                state__: Box::new(ShiporderTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ShiporderTypeDeserializerState,
        ) -> Result<(), Error> {
            use ShiporderTypeDeserializerState as S;
            match state {
                S::Orderperson(Some(deserializer)) => {
                    self.store_orderperson(deserializer.finish(helper)?)?
                }
                S::Shipto(Some(deserializer)) => self.store_shipto(deserializer.finish(helper)?)?,
                S::Item(Some(deserializer)) => self.store_item(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_orderperson(&mut self, value: String) -> Result<(), Error> {
            if self.orderperson.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"orderperson",
                )))?;
            }
            self.orderperson = Some(value);
            Ok(())
        }
        fn store_shipto(&mut self, value: super::ShiporderShiptoType) -> Result<(), Error> {
            if self.shipto.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"shipto",
                )))?;
            }
            self.shipto = Some(value);
            Ok(())
        }
        fn store_item(&mut self, value: super::ShiporderItemType) -> Result<(), Error> {
            self.item.push(value);
            Ok(())
        }
        fn handle_orderperson<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ShiporderTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Orderperson(None));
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
                    self.store_orderperson(data)?;
                    *self.state__ = S::Shipto(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Orderperson(Some(deserializer)));
                    *self.state__ = S::Shipto(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_shipto<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ShiporderShiptoType>,
            fallback: &mut Option<ShiporderTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Shipto(None));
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
                    self.store_shipto(data)?;
                    *self.state__ = S::Item(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Shipto(Some(deserializer)));
                    *self.state__ = S::Item(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_item<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ShiporderItemType>,
            fallback: &mut Option<ShiporderTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderTypeDeserializerState as S;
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
                if self.item.len() < 1usize {
                    fallback.get_or_insert(S::Item(None));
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
                    self.store_item(data)?;
                    *self.state__ = S::Item(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Item(Some(deserializer)));
                    *self.state__ = S::Item(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ShiporderType> for ShiporderTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ShiporderType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ShiporderType> {
            use ShiporderTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Orderperson(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_orderperson(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Shipto(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_shipto(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Item(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Orderperson(None);
                        event
                    }
                    (S::Orderperson(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            None,
                            b"orderperson",
                            false,
                        )?;
                        match self.handle_orderperson(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Shipto(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"shipto", false)?;
                        match self.handle_shipto(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Item(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"item", false)?;
                        match self.handle_item(helper, output, &mut fallback)? {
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::ShiporderType, Error> {
            let state = replace(
                &mut *self.state__,
                ShiporderTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ShiporderType {
                orderid: self.orderid,
                orderperson: helper.finish_element("orderperson", self.orderperson)?,
                shipto: helper.finish_element("shipto", self.shipto)?,
                item: helper.finish_vec(1usize, None, self.item)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ShiporderShiptoTypeDeserializer {
        name: Option<String>,
        address: Option<String>,
        city: Option<String>,
        country: Option<String>,
        state__: Box<ShiporderShiptoTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ShiporderShiptoTypeDeserializerState {
        Init__,
        Name(Option<<String as WithDeserializer>::Deserializer>),
        Address(Option<<String as WithDeserializer>::Deserializer>),
        City(Option<<String as WithDeserializer>::Deserializer>),
        Country(Option<<String as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ShiporderShiptoTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                name: None,
                address: None,
                city: None,
                country: None,
                state__: Box::new(ShiporderShiptoTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ShiporderShiptoTypeDeserializerState,
        ) -> Result<(), Error> {
            use ShiporderShiptoTypeDeserializerState as S;
            match state {
                S::Name(Some(deserializer)) => self.store_name(deserializer.finish(helper)?)?,
                S::Address(Some(deserializer)) => {
                    self.store_address(deserializer.finish(helper)?)?
                }
                S::City(Some(deserializer)) => self.store_city(deserializer.finish(helper)?)?,
                S::Country(Some(deserializer)) => {
                    self.store_country(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_name(&mut self, value: String) -> Result<(), Error> {
            if self.name.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"name")))?;
            }
            self.name = Some(value);
            Ok(())
        }
        fn store_address(&mut self, value: String) -> Result<(), Error> {
            if self.address.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"address",
                )))?;
            }
            self.address = Some(value);
            Ok(())
        }
        fn store_city(&mut self, value: String) -> Result<(), Error> {
            if self.city.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"city")))?;
            }
            self.city = Some(value);
            Ok(())
        }
        fn store_country(&mut self, value: String) -> Result<(), Error> {
            if self.country.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"country",
                )))?;
            }
            self.country = Some(value);
            Ok(())
        }
        fn handle_name<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ShiporderShiptoTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderShiptoTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Name(None));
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
                    self.store_name(data)?;
                    *self.state__ = S::Address(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Name(Some(deserializer)));
                    *self.state__ = S::Address(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_address<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ShiporderShiptoTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderShiptoTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Address(None));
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
                    self.store_address(data)?;
                    *self.state__ = S::City(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Address(Some(deserializer)));
                    *self.state__ = S::City(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_city<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ShiporderShiptoTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderShiptoTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::City(None));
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
                    self.store_city(data)?;
                    *self.state__ = S::Country(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::City(Some(deserializer)));
                    *self.state__ = S::Country(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_country<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ShiporderShiptoTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderShiptoTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Country(None));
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
                    self.store_country(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Country(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ShiporderShiptoType> for ShiporderShiptoTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ShiporderShiptoType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ShiporderShiptoType> {
            use ShiporderShiptoTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Name(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_name(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Address(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_address(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::City(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_city(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Country(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_country(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Name(None);
                        event
                    }
                    (S::Name(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"name", false)?;
                        match self.handle_name(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Address(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"address", false)?;
                        match self.handle_address(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::City(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"city", false)?;
                        match self.handle_city(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Country(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"country", false)?;
                        match self.handle_country(helper, output, &mut fallback)? {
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
        ) -> Result<super::ShiporderShiptoType, Error> {
            let state = replace(
                &mut *self.state__,
                ShiporderShiptoTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ShiporderShiptoType {
                name: helper.finish_element("name", self.name)?,
                address: helper.finish_element("address", self.address)?,
                city: helper.finish_element("city", self.city)?,
                country: helper.finish_element("country", self.country)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct ShiporderItemTypeDeserializer {
        title: Option<String>,
        note: Option<String>,
        quantity: Option<usize>,
        price: Option<f64>,
        state__: Box<ShiporderItemTypeDeserializerState>,
    }
    #[derive(Debug)]
    enum ShiporderItemTypeDeserializerState {
        Init__,
        Title(Option<<String as WithDeserializer>::Deserializer>),
        Note(Option<<String as WithDeserializer>::Deserializer>),
        Quantity(Option<<usize as WithDeserializer>::Deserializer>),
        Price(Option<<f64 as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ShiporderItemTypeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Self, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Self {
                title: None,
                note: None,
                quantity: None,
                price: None,
                state__: Box::new(ShiporderItemTypeDeserializerState::Init__),
            })
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ShiporderItemTypeDeserializerState,
        ) -> Result<(), Error> {
            use ShiporderItemTypeDeserializerState as S;
            match state {
                S::Title(Some(deserializer)) => self.store_title(deserializer.finish(helper)?)?,
                S::Note(Some(deserializer)) => self.store_note(deserializer.finish(helper)?)?,
                S::Quantity(Some(deserializer)) => {
                    self.store_quantity(deserializer.finish(helper)?)?
                }
                S::Price(Some(deserializer)) => self.store_price(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_title(&mut self, value: String) -> Result<(), Error> {
            if self.title.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"title",
                )))?;
            }
            self.title = Some(value);
            Ok(())
        }
        fn store_note(&mut self, value: String) -> Result<(), Error> {
            if self.note.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"note")))?;
            }
            self.note = Some(value);
            Ok(())
        }
        fn store_quantity(&mut self, value: usize) -> Result<(), Error> {
            if self.quantity.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"quantity",
                )))?;
            }
            self.quantity = Some(value);
            Ok(())
        }
        fn store_price(&mut self, value: f64) -> Result<(), Error> {
            if self.price.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"price",
                )))?;
            }
            self.price = Some(value);
            Ok(())
        }
        fn handle_title<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ShiporderItemTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderItemTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Title(None));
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
                    self.store_title(data)?;
                    *self.state__ = S::Note(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Title(Some(deserializer)));
                    *self.state__ = S::Note(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_note<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, String>,
            fallback: &mut Option<ShiporderItemTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderItemTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Quantity(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_note(data)?;
                    *self.state__ = S::Quantity(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Note(Some(deserializer)));
                    *self.state__ = S::Quantity(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_quantity<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, usize>,
            fallback: &mut Option<ShiporderItemTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderItemTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Quantity(None));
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
                    self.store_quantity(data)?;
                    *self.state__ = S::Price(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Quantity(Some(deserializer)));
                    *self.state__ = S::Price(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_price<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, f64>,
            fallback: &mut Option<ShiporderItemTypeDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ShiporderItemTypeDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                fallback.get_or_insert(S::Price(None));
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
                    self.store_price(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Price(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ShiporderItemType> for ShiporderItemTypeDeserializer {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ShiporderItemType> {
            helper.init_deserializer_from_start_event(event, Self::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ShiporderItemType> {
            use ShiporderItemTypeDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Title(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_title(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Note(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_note(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Quantity(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_quantity(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Price(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_price(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Title(None);
                        event
                    }
                    (S::Title(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"title", false)?;
                        match self.handle_title(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Note(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"note", false)?;
                        match self.handle_note(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Quantity(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"quantity", false)?;
                        match self.handle_quantity(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any || allow_any_element)
                            }
                        }
                    }
                    (S::Price(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            helper.init_start_tag_deserializer(event, None, b"price", false)?;
                        match self.handle_price(helper, output, &mut fallback)? {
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
        ) -> Result<super::ShiporderItemType, Error> {
            let state = replace(
                &mut *self.state__,
                ShiporderItemTypeDeserializerState::Unknown__,
            );
            self.finish_state(helper, state)?;
            Ok(super::ShiporderItemType {
                title: helper.finish_element("title", self.title)?,
                note: self.note,
                quantity: helper.finish_element("quantity", self.quantity)?,
                price: helper.finish_element("price", self.price)?,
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
    pub struct ShiporderTypeSerializer<'ser> {
        pub(super) value: &'ser super::ShiporderType,
        pub(super) state: Box<ShiporderTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ShiporderTypeSerializerState<'ser> {
        Init__,
        Orderperson(<String as WithSerializer>::Serializer<'ser>),
        Shipto(<super::ShiporderShiptoType as WithSerializer>::Serializer<'ser>),
        Item(IterSerializer<'ser, &'ser [super::ShiporderItemType], super::ShiporderItemType>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ShiporderTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ShiporderTypeSerializerState::Init__ => {
                        *self.state = ShiporderTypeSerializerState::Orderperson(
                            WithSerializer::serializer_with_namespace(
                                &self.value.orderperson,
                                Some("orderperson"),
                                ElementNamespace::None,
                                false,
                            )?,
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Unknown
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
                        helper.write_attrib(&mut bytes, "orderid", &self.value.orderid)?;
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ShiporderTypeSerializerState::Orderperson(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ShiporderTypeSerializerState::Shipto(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.shipto,
                                        Some("shipto"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ShiporderTypeSerializerState::Shipto(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = ShiporderTypeSerializerState::Item(
                                IterSerializer::new(&self.value.item[..], Some("item"), false)
                                    .with_namespace(ElementNamespace::None),
                            )
                        }
                    },
                    ShiporderTypeSerializerState::Item(x) => match x.next(helper).transpose()? {
                        Some(event) => return Ok(Some(event)),
                        None => *self.state = ShiporderTypeSerializerState::End__,
                    },
                    ShiporderTypeSerializerState::End__ => {
                        *self.state = ShiporderTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ShiporderTypeSerializerState::Done__ => return Ok(None),
                    ShiporderTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ShiporderTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ShiporderTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ShiporderShiptoTypeSerializer<'ser> {
        pub(super) value: &'ser super::ShiporderShiptoType,
        pub(super) state: Box<ShiporderShiptoTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ShiporderShiptoTypeSerializerState<'ser> {
        Init__,
        Name(<String as WithSerializer>::Serializer<'ser>),
        Address(<String as WithSerializer>::Serializer<'ser>),
        City(<String as WithSerializer>::Serializer<'ser>),
        Country(<String as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ShiporderShiptoTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ShiporderShiptoTypeSerializerState::Init__ => {
                        *self.state = ShiporderShiptoTypeSerializerState::Name(
                            WithSerializer::serializer_with_namespace(
                                &self.value.name,
                                Some("name"),
                                ElementNamespace::None,
                                false,
                            )?,
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Unknown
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ShiporderShiptoTypeSerializerState::Name(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ShiporderShiptoTypeSerializerState::Address(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.address,
                                        Some("address"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ShiporderShiptoTypeSerializerState::Address(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ShiporderShiptoTypeSerializerState::City(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.city,
                                        Some("city"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ShiporderShiptoTypeSerializerState::City(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ShiporderShiptoTypeSerializerState::Country(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.country,
                                        Some("country"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ShiporderShiptoTypeSerializerState::Country(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ShiporderShiptoTypeSerializerState::End__,
                        }
                    }
                    ShiporderShiptoTypeSerializerState::End__ => {
                        *self.state = ShiporderShiptoTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ShiporderShiptoTypeSerializerState::Done__ => return Ok(None),
                    ShiporderShiptoTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ShiporderShiptoTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ShiporderShiptoTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
    #[derive(Debug)]
    pub struct ShiporderItemTypeSerializer<'ser> {
        pub(super) value: &'ser super::ShiporderItemType,
        pub(super) state: Box<ShiporderItemTypeSerializerState<'ser>>,
        pub(super) name: &'ser str,
        pub(super) namespace: ElementNamespace,
        pub(super) is_root: bool,
    }
    #[derive(Debug)]
    pub(super) enum ShiporderItemTypeSerializerState<'ser> {
        Init__,
        Title(<String as WithSerializer>::Serializer<'ser>),
        Note(IterSerializer<'ser, Option<&'ser String>, String>),
        Quantity(<usize as WithSerializer>::Serializer<'ser>),
        Price(<f64 as WithSerializer>::Serializer<'ser>),
        End__,
        Done__,
        Phantom__(&'ser ()),
    }
    impl<'ser> ShiporderItemTypeSerializer<'ser> {
        fn next_event(
            &mut self,
            helper: &mut SerializeHelper,
        ) -> Result<Option<Event<'ser>>, Error> {
            loop {
                match &mut *self.state {
                    ShiporderItemTypeSerializerState::Init__ => {
                        *self.state = ShiporderItemTypeSerializerState::Title(
                            WithSerializer::serializer_with_namespace(
                                &self.value.title,
                                Some("title"),
                                ElementNamespace::None,
                                false,
                            )?,
                        );
                        let namespace = if self.is_root {
                            ElementNamespace::Unknown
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
                        return Ok(Some(Event::Start(bytes)));
                    }
                    ShiporderItemTypeSerializerState::Title(x) => match x
                        .next(helper)
                        .transpose()?
                    {
                        Some(event) => return Ok(Some(event)),
                        None => {
                            *self.state = ShiporderItemTypeSerializerState::Note(
                                IterSerializer::new(self.value.note.as_ref(), Some("note"), false)
                                    .with_namespace(ElementNamespace::None),
                            )
                        }
                    },
                    ShiporderItemTypeSerializerState::Note(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ShiporderItemTypeSerializerState::Quantity(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.quantity,
                                        Some("quantity"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ShiporderItemTypeSerializerState::Quantity(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => {
                                *self.state = ShiporderItemTypeSerializerState::Price(
                                    WithSerializer::serializer_with_namespace(
                                        &self.value.price,
                                        Some("price"),
                                        ElementNamespace::None,
                                        false,
                                    )?,
                                )
                            }
                        }
                    }
                    ShiporderItemTypeSerializerState::Price(x) => {
                        match x.next(helper).transpose()? {
                            Some(event) => return Ok(Some(event)),
                            None => *self.state = ShiporderItemTypeSerializerState::End__,
                        }
                    }
                    ShiporderItemTypeSerializerState::End__ => {
                        *self.state = ShiporderItemTypeSerializerState::Done__;
                        helper.end_ns_scope();
                        return Ok(Some(Event::End(BytesEnd::new(self.name))));
                    }
                    ShiporderItemTypeSerializerState::Done__ => return Ok(None),
                    ShiporderItemTypeSerializerState::Phantom__(_) => unreachable!(),
                }
            }
        }
    }
    impl<'ser> Serializer<'ser> for ShiporderItemTypeSerializer<'ser> {
        fn next(&mut self, helper: &mut SerializeHelper) -> Option<Result<Event<'ser>, Error>> {
            match self.next_event(helper) {
                Ok(Some(event)) => Some(Ok(event)),
                Ok(None) => None,
                Err(error) => {
                    *self.state = ShiporderItemTypeSerializerState::Done__;
                    Some(Err(error))
                }
            }
        }
    }
}
