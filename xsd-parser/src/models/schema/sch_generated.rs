use xsd_parser_types::{
    misc::Namespace,
    quick_xml::{
        DeserializeBytes, DeserializeHelper, Error, ErrorKind, RawByteStr, WithDeserializer,
        WithDeserializerFromBytes,
    },
    xml::{AnyAttributes, AnyElement, Mixed, Text},
};
pub const NS_XS: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema");
pub const NS_XML: Namespace = Namespace::new_const(b"http://www.w3.org/XML/1998/namespace");
pub const NS_XSI: Namespace = Namespace::new_const(b"http://www.w3.org/2001/XMLSchema-instance");
pub const NS_SCH: Namespace = Namespace::new_const(b"http://purl.oclc.org/dsdl/schematron");
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Schema {
    pub id: Option<String>,
    pub icon: Option<String>,
    pub see: Option<String>,
    pub fpi: Option<String>,
    pub lang: Option<String>,
    pub space: Option<Space>,
    pub schema_version: Option<String>,
    pub default_phase: Option<String>,
    pub query_binding: Option<String>,
    pub any_attribute: AnyAttributes,
    pub content: Vec<SchemaContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SchemaContent {
    Any0(AnyElement),
    Any1(AnyElement),
    Include(Include),
    Title(Title),
    Ns(Ns),
    P(P),
    Let(Let),
    Phase(Phase),
    Pattern(Pattern),
    Diagnostics(Diagnostics),
    Properties(Properties),
}
impl WithDeserializer for Schema {
    type Deserializer = Box<quick_xml_deserialize::SchemaDeserializer>;
}
impl WithDeserializer for SchemaContent {
    type Deserializer = Box<quick_xml_deserialize::SchemaContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Space {
    Default,
    Preserve,
}
impl DeserializeBytes for Space {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        match bytes {
            b"default" => Ok(Self::Default),
            b"preserve" => Ok(Self::Preserve),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for Space {}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Include {
    pub href: String,
    pub any_attribute: AnyAttributes,
}
impl WithDeserializer for Include {
    type Deserializer = Box<quick_xml_deserialize::IncludeDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Title {
    pub text_before: Option<Text>,
    pub dir: Vec<Mixed<Dir>>,
}
impl WithDeserializer for Title {
    type Deserializer = Box<quick_xml_deserialize::TitleDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ns {
    pub uri: String,
    pub prefix: String,
    pub any_attribute: AnyAttributes,
}
impl WithDeserializer for Ns {
    type Deserializer = Box<quick_xml_deserialize::NsDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct P {
    pub id: Option<String>,
    pub class: Option<String>,
    pub icon: Option<String>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<PContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
    Dir(Mixed<Dir>),
    Emph(Mixed<Emph>),
    Span(Mixed<Span>),
}
impl WithDeserializer for P {
    type Deserializer = Box<quick_xml_deserialize::PDeserializer>;
}
impl WithDeserializer for PContent {
    type Deserializer = Box<quick_xml_deserialize::PContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Let {
    pub name: String,
    pub value: Option<String>,
    pub content: Vec<LetContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LetContent {
    Any0(AnyElement),
    Any1(AnyElement),
}
impl WithDeserializer for Let {
    type Deserializer = Box<quick_xml_deserialize::LetDeserializer>;
}
impl WithDeserializer for LetContent {
    type Deserializer = Box<quick_xml_deserialize::LetContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Phase {
    pub id: String,
    pub icon: Option<String>,
    pub see: Option<String>,
    pub fpi: Option<String>,
    pub lang: Option<String>,
    pub space: Option<Space>,
    pub any_attribute: AnyAttributes,
    pub content: Vec<PhaseContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PhaseContent {
    Any0(AnyElement),
    Any1(AnyElement),
    Include(Include),
    P(P),
    Let(Let),
    Active(Active),
}
impl WithDeserializer for Phase {
    type Deserializer = Box<quick_xml_deserialize::PhaseDeserializer>;
}
impl WithDeserializer for PhaseContent {
    type Deserializer = Box<quick_xml_deserialize::PhaseContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pattern {
    pub documents: Option<String>,
    pub icon: Option<String>,
    pub see: Option<String>,
    pub fpi: Option<String>,
    pub lang: Option<String>,
    pub space: Option<Space>,
    pub any_attribute: AnyAttributes,
    pub abstract_: Option<PatternAbstractType>,
    pub id: Option<String>,
    pub is_a: Option<String>,
    pub content: Vec<PatternContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternContent {
    Any0(AnyElement),
    Any1(AnyElement),
    Include(Include),
    Title(Title),
    P(P),
    Param(Param),
    Let(Let),
    Rule(Rule),
}
impl WithDeserializer for Pattern {
    type Deserializer = Box<quick_xml_deserialize::PatternDeserializer>;
}
impl WithDeserializer for PatternContent {
    type Deserializer = Box<quick_xml_deserialize::PatternContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostics {
    pub any_attribute: AnyAttributes,
    pub content: Vec<DiagnosticsContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DiagnosticsContent {
    Any0(AnyElement),
    Any1(AnyElement),
    Include(Include),
    Diagnostic(Diagnostic),
}
impl WithDeserializer for Diagnostics {
    type Deserializer = Box<quick_xml_deserialize::DiagnosticsDeserializer>;
}
impl WithDeserializer for DiagnosticsContent {
    type Deserializer = Box<quick_xml_deserialize::DiagnosticsContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Properties {
    pub property: Vec<Property>,
}
impl WithDeserializer for Properties {
    type Deserializer = Box<quick_xml_deserialize::PropertiesDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dir {
    pub value: Option<DirValueType>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<DirContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DirContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
}
impl WithDeserializer for Dir {
    type Deserializer = Box<quick_xml_deserialize::DirDeserializer>;
}
impl WithDeserializer for DirContent {
    type Deserializer = Box<quick_xml_deserialize::DirContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Emph {
    pub text: Option<Text>,
}
impl WithDeserializer for Emph {
    type Deserializer = Box<quick_xml_deserialize::EmphDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Span {
    pub class: String,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<SpanContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpanContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
}
impl WithDeserializer for Span {
    type Deserializer = Box<quick_xml_deserialize::SpanDeserializer>;
}
impl WithDeserializer for SpanContent {
    type Deserializer = Box<quick_xml_deserialize::SpanContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Active {
    pub pattern: String,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<ActiveContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActiveContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
    Dir(Mixed<Dir>),
    Emph(Mixed<Emph>),
    Span(Mixed<Span>),
}
impl WithDeserializer for Active {
    type Deserializer = Box<quick_xml_deserialize::ActiveDeserializer>;
}
impl WithDeserializer for ActiveContent {
    type Deserializer = Box<quick_xml_deserialize::ActiveContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternAbstractType {
    True,
    False,
}
impl DeserializeBytes for PatternAbstractType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        match bytes {
            b"true" => Ok(Self::True),
            b"false" => Ok(Self::False),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for PatternAbstractType {}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Param {
    pub name: String,
    pub value: String,
}
impl WithDeserializer for Param {
    type Deserializer = Box<quick_xml_deserialize::ParamDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    pub flag: Option<String>,
    pub icon: Option<String>,
    pub see: Option<String>,
    pub fpi: Option<String>,
    pub lang: Option<String>,
    pub space: Option<Space>,
    pub role: Option<String>,
    pub subject: Option<String>,
    pub any_attribute: AnyAttributes,
    pub abstract_: Option<PatternAbstractType>,
    pub id: Option<String>,
    pub context: Option<String>,
    pub content: Vec<RuleContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleContent {
    Any0(AnyElement),
    Any1(AnyElement),
    Include(Include),
    Let(Let),
    Assert(Assert),
    Report(Report),
    Extends(Extends),
}
impl WithDeserializer for Rule {
    type Deserializer = Box<quick_xml_deserialize::RuleDeserializer>;
}
impl WithDeserializer for RuleContent {
    type Deserializer = Box<quick_xml_deserialize::RuleContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub id: String,
    pub icon: Option<String>,
    pub see: Option<String>,
    pub fpi: Option<String>,
    pub lang: Option<String>,
    pub space: Option<Space>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<DiagnosticContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DiagnosticContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
    ValueOf(Mixed<ValueOf>),
    Emph(Mixed<Emph>),
    Dir(Mixed<Dir>),
    Span(Mixed<Span>),
}
impl WithDeserializer for Diagnostic {
    type Deserializer = Box<quick_xml_deserialize::DiagnosticDeserializer>;
}
impl WithDeserializer for DiagnosticContent {
    type Deserializer = Box<quick_xml_deserialize::DiagnosticContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Property {
    pub id: String,
    pub role: Option<String>,
    pub scheme: Option<String>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<PropertyContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PropertyContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
    Name(Mixed<Name>),
    ValueOf(Mixed<ValueOf>),
    Emph(Mixed<Emph>),
    Dir(Mixed<Dir>),
    Span(Mixed<Span>),
}
impl WithDeserializer for Property {
    type Deserializer = Box<quick_xml_deserialize::PropertyDeserializer>;
}
impl WithDeserializer for PropertyContent {
    type Deserializer = Box<quick_xml_deserialize::PropertyContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DirValueType {
    Ltr,
    Rtl,
}
impl DeserializeBytes for DirValueType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        match bytes {
            b"ltr" => Ok(Self::Ltr),
            b"rtl" => Ok(Self::Rtl),
            x => Err(Error::from(ErrorKind::UnknownOrInvalidValue(
                RawByteStr::from_slice(x),
            ))),
        }
    }
}
impl WithDeserializerFromBytes for DirValueType {}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Assert {
    pub test: String,
    pub flag: Option<String>,
    pub id: Option<String>,
    pub diagnostics: Option<EntitiesType>,
    pub properties: Option<EntitiesType>,
    pub icon: Option<String>,
    pub see: Option<String>,
    pub fpi: Option<String>,
    pub lang: Option<String>,
    pub space: Option<Space>,
    pub role: Option<String>,
    pub subject: Option<String>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<AssertContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssertContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
    Name(Mixed<Name>),
    ValueOf(Mixed<ValueOf>),
    Emph(Mixed<Emph>),
    Dir(Mixed<Dir>),
    Span(Mixed<Span>),
}
impl WithDeserializer for Assert {
    type Deserializer = Box<quick_xml_deserialize::AssertDeserializer>;
}
impl WithDeserializer for AssertContent {
    type Deserializer = Box<quick_xml_deserialize::AssertContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub test: String,
    pub flag: Option<String>,
    pub id: Option<String>,
    pub diagnostics: Option<EntitiesType>,
    pub properties: Option<EntitiesType>,
    pub icon: Option<String>,
    pub see: Option<String>,
    pub fpi: Option<String>,
    pub lang: Option<String>,
    pub space: Option<Space>,
    pub role: Option<String>,
    pub subject: Option<String>,
    pub any_attribute: AnyAttributes,
    pub text_before: Option<Text>,
    pub content: Vec<ReportContent>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReportContent {
    Any0(Mixed<AnyElement>),
    Any1(Mixed<AnyElement>),
    Name(Mixed<Name>),
    ValueOf(Mixed<ValueOf>),
    Emph(Mixed<Emph>),
    Dir(Mixed<Dir>),
    Span(Mixed<Span>),
}
impl WithDeserializer for Report {
    type Deserializer = Box<quick_xml_deserialize::ReportDeserializer>;
}
impl WithDeserializer for ReportContent {
    type Deserializer = Box<quick_xml_deserialize::ReportContentDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Extends {
    pub rule: Option<String>,
    pub href: Option<String>,
    pub any_attribute: AnyAttributes,
}
impl WithDeserializer for Extends {
    type Deserializer = Box<quick_xml_deserialize::ExtendsDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValueOf {
    pub select: String,
    pub any_attribute: AnyAttributes,
}
impl WithDeserializer for ValueOf {
    type Deserializer = Box<quick_xml_deserialize::ValueOfDeserializer>;
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Name {
    pub path: Option<String>,
    pub any_attribute: AnyAttributes,
}
impl WithDeserializer for Name {
    type Deserializer = Box<quick_xml_deserialize::NameDeserializer>;
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EntitiesType(pub Vec<String>);
impl DeserializeBytes for EntitiesType {
    fn deserialize_bytes(helper: &mut DeserializeHelper, bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(helper.deserialize_list(bytes)?))
    }
}
impl WithDeserializerFromBytes for EntitiesType {}
pub mod quick_xml_deserialize {
    use core::mem::replace;
    use xsd_parser_types::{
        quick_xml::{
            BytesStart, DeserializeHelper, Deserializer, DeserializerArtifact, DeserializerEvent,
            DeserializerOutput, DeserializerResult, ElementHandlerOutput, Error, ErrorKind, Event,
            RawByteStr, WithDeserializer,
        },
        xml::{AnyAttributes, AnyElement, Mixed, Text},
    };
    #[derive(Debug)]
    pub struct SchemaDeserializer {
        id: Option<String>,
        icon: Option<String>,
        see: Option<String>,
        fpi: Option<String>,
        lang: Option<String>,
        space: Option<super::Space>,
        schema_version: Option<String>,
        default_phase: Option<String>,
        query_binding: Option<String>,
        any_attribute: AnyAttributes,
        content: Vec<super::SchemaContent>,
        state__: Box<SchemaDeserializerState>,
    }
    #[derive(Debug)]
    enum SchemaDeserializerState {
        Init__,
        Next__,
        Content__(<super::SchemaContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl SchemaDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut id: Option<String> = None;
            let mut icon: Option<String> = None;
            let mut see: Option<String> = None;
            let mut fpi: Option<String> = None;
            let mut lang: Option<String> = None;
            let mut space: Option<super::Space> = None;
            let mut schema_version: Option<String> = None;
            let mut default_phase: Option<String> = None;
            let mut query_binding: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"see")
                ) {
                    helper.read_attrib(&mut see, b"see", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"fpi")
                ) {
                    helper.read_attrib(&mut fpi, b"fpi", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"space")
                ) {
                    helper.read_attrib(&mut space, b"space", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"schemaVersion")
                ) {
                    helper.read_attrib(&mut schema_version, b"schemaVersion", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"defaultPhase")
                ) {
                    helper.read_attrib(&mut default_phase, b"defaultPhase", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"queryBinding")
                ) {
                    helper.read_attrib(&mut query_binding, b"queryBinding", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                id: id,
                icon: icon,
                see: see,
                fpi: fpi,
                lang: lang,
                space: space,
                schema_version: schema_version,
                default_phase: default_phase,
                query_binding: query_binding,
                any_attribute: any_attribute,
                content: Vec::new(),
                state__: Box::new(SchemaDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SchemaDeserializerState,
        ) -> Result<(), Error> {
            if let SchemaDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::SchemaContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SchemaContent>,
            fallback: &mut Option<SchemaDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Schema> for Box<SchemaDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Schema> {
            helper.init_deserializer_from_start_event(event, SchemaDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Schema> {
            use SchemaDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::SchemaContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Schema, Error> {
            let state = replace(&mut *self.state__, SchemaDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Schema {
                id: self.id,
                icon: self.icon,
                see: self.see,
                fpi: self.fpi,
                lang: self.lang,
                space: self.space,
                schema_version: self.schema_version,
                default_phase: self.default_phase,
                query_binding: self.query_binding,
                any_attribute: self.any_attribute,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct SchemaContentDeserializer {
        state__: Box<SchemaContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum SchemaContentDeserializerState {
        Init__,
        Any0(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Include(
            Option<super::Include>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
        ),
        Title(
            Option<super::Title>,
            Option<<super::Title as WithDeserializer>::Deserializer>,
            Option<<super::Title as WithDeserializer>::Deserializer>,
        ),
        Ns(
            Option<super::Ns>,
            Option<<super::Ns as WithDeserializer>::Deserializer>,
            Option<<super::Ns as WithDeserializer>::Deserializer>,
        ),
        P(
            Option<super::P>,
            Option<<super::P as WithDeserializer>::Deserializer>,
            Option<<super::P as WithDeserializer>::Deserializer>,
        ),
        Let(
            Option<super::Let>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
        ),
        Phase(
            Option<super::Phase>,
            Option<<super::Phase as WithDeserializer>::Deserializer>,
            Option<<super::Phase as WithDeserializer>::Deserializer>,
        ),
        Pattern(
            Option<super::Pattern>,
            Option<<super::Pattern as WithDeserializer>::Deserializer>,
            Option<<super::Pattern as WithDeserializer>::Deserializer>,
        ),
        Diagnostics(
            Option<super::Diagnostics>,
            Option<<super::Diagnostics as WithDeserializer>::Deserializer>,
            Option<<super::Diagnostics as WithDeserializer>::Deserializer>,
        ),
        Properties(
            Option<super::Properties>,
            Option<<super::Properties as WithDeserializer>::Deserializer>,
            Option<<super::Properties as WithDeserializer>::Deserializer>,
        ),
        Done__(super::SchemaContent),
        Unknown__,
    }
    impl SchemaContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"include")
                ) {
                    let output = <super::Include as WithDeserializer>::init(helper, event)?;
                    return self.handle_include(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"title")
                ) {
                    let output = <super::Title as WithDeserializer>::init(helper, event)?;
                    return self.handle_title(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"ns")
                ) {
                    let output = <super::Ns as WithDeserializer>::init(helper, event)?;
                    return self.handle_ns(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"p")
                ) {
                    let output = <super::P as WithDeserializer>::init(helper, event)?;
                    return self.handle_p(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"let")
                ) {
                    let output = <super::Let as WithDeserializer>::init(helper, event)?;
                    return self.handle_let_(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"phase")
                ) {
                    let output = <super::Phase as WithDeserializer>::init(helper, event)?;
                    return self.handle_phase(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"pattern")
                ) {
                    let output = <super::Pattern as WithDeserializer>::init(helper, event)?;
                    return self.handle_pattern(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"diagnostics")
                ) {
                    let output = <super::Diagnostics as WithDeserializer>::init(helper, event)?;
                    return self.handle_diagnostics(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"properties")
                ) {
                    let output = <super::Properties as WithDeserializer>::init(helper, event)?;
                    return self.handle_properties(helper, Default::default(), None, output);
                }
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = SchemaContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: SchemaContentDeserializerState,
        ) -> Result<super::SchemaContent, Error> {
            use SchemaContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Any0(
                        helper.finish_element("any4", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Any1(
                        helper.finish_element("any5", values)?,
                    ))
                }
                S::Include(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_include(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Include(
                        helper.finish_element("include", values)?,
                    ))
                }
                S::Title(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_title(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Title(
                        helper.finish_element("title", values)?,
                    ))
                }
                S::Ns(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_ns(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Ns(
                        helper.finish_element("ns", values)?,
                    ))
                }
                S::P(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_p(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::P(helper.finish_element("p", values)?))
                }
                S::Let(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_let_(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Let(
                        helper.finish_element("let", values)?,
                    ))
                }
                S::Phase(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_phase(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Phase(
                        helper.finish_element("phase", values)?,
                    ))
                }
                S::Pattern(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_pattern(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Pattern(
                        helper.finish_element("pattern", values)?,
                    ))
                }
                S::Diagnostics(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_diagnostics(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Diagnostics(
                        helper.finish_element("diagnostics", values)?,
                    ))
                }
                S::Properties(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SchemaContentDeserializer::store_properties(&mut values, value)?;
                    }
                    Ok(super::SchemaContent::Properties(
                        helper.finish_element("properties", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"any4")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"any5")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_include(
            values: &mut Option<super::Include>,
            value: super::Include,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"include",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_title(
            values: &mut Option<super::Title>,
            value: super::Title,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"title",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_ns(values: &mut Option<super::Ns>, value: super::Ns) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"ns")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_p(values: &mut Option<super::P>, value: super::P) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"p")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_let_(values: &mut Option<super::Let>, value: super::Let) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"let")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_phase(
            values: &mut Option<super::Phase>,
            value: super::Phase,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"phase",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_pattern(
            values: &mut Option<super::Pattern>,
            value: super::Pattern,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"pattern",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_diagnostics(
            values: &mut Option<super::Diagnostics>,
            value: super::Diagnostics,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"diagnostics",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_properties(
            values: &mut Option<super::Properties>,
            value: super::Properties,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"properties",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_any_0(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_any_1(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_include<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Include>,
            fallback: Option<<super::Include as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Include>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_include(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_include(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Include(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Include(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_title<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Title>,
            fallback: Option<<super::Title as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Title>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_title(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_title(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Title(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Title(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_ns<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Ns>,
            fallback: Option<<super::Ns as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Ns>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_ns(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_ns(&mut values, data)?;
                    let data =
                        SchemaContentDeserializer::finish_state(helper, S::Ns(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Ns(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_p<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::P>,
            fallback: Option<<super::P as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::P>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_p(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_p(&mut values, data)?;
                    let data =
                        SchemaContentDeserializer::finish_state(helper, S::P(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::P(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_let_<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Let>,
            fallback: Option<<super::Let as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Let>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_let_(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_let_(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Let(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Let(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_phase<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Phase>,
            fallback: Option<<super::Phase as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Phase>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_phase(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_phase(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Phase(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Phase(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_pattern<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Pattern>,
            fallback: Option<<super::Pattern as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Pattern>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_pattern(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_pattern(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Pattern(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Pattern(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_diagnostics<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Diagnostics>,
            fallback: Option<<super::Diagnostics as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Diagnostics>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_diagnostics(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_diagnostics(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Diagnostics(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Diagnostics(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_properties<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Properties>,
            fallback: Option<<super::Properties as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Properties>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SchemaContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SchemaContentDeserializer::store_properties(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SchemaContentDeserializer::store_properties(&mut values, data)?;
                    let data = SchemaContentDeserializer::finish_state(
                        helper,
                        S::Properties(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Properties(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SchemaContent> for Box<SchemaContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SchemaContent> {
            let deserializer = Box::new(SchemaContentDeserializer {
                state__: Box::new(SchemaContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, SchemaContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SchemaContent> {
            use SchemaContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Include(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Title(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_title(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Ns(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_ns(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::P(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_p(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Let(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Phase(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_phase(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Pattern(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_pattern(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Diagnostics(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_diagnostics(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Properties(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_properties(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                SchemaContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Include(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"include",
                            false,
                        )?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Title(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"title",
                            true,
                        )?;
                        match self.handle_title(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Ns(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"ns",
                            false,
                        )?;
                        match self.handle_ns(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::P(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"p",
                            true,
                        )?;
                        match self.handle_p(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Let(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"let",
                            true,
                        )?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Phase(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"phase",
                            true,
                        )?;
                        match self.handle_phase(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Pattern(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"pattern",
                            true,
                        )?;
                        match self.handle_pattern(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Diagnostics(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"diagnostics",
                            true,
                        )?;
                        match self.handle_diagnostics(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Properties(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"properties",
                            true,
                        )?;
                        match self.handle_properties(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::SchemaContent, Error> {
            SchemaContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct IncludeDeserializer {
        href: String,
        any_attribute: AnyAttributes,
        state__: Box<IncludeDeserializerState>,
    }
    #[derive(Debug)]
    enum IncludeDeserializerState {
        Init__,
        Unknown__,
    }
    impl IncludeDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut href: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"href")
                ) {
                    helper.read_attrib(&mut href, b"href", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                href: href.ok_or_else(|| ErrorKind::MissingAttribute("href".into()))?,
                any_attribute: any_attribute,
                state__: Box::new(IncludeDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: IncludeDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::Include> for Box<IncludeDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Include> {
            helper.init_deserializer_from_start_event(event, IncludeDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Include> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Include, Error> {
            let state = replace(&mut *self.state__, IncludeDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Include {
                href: self.href,
                any_attribute: self.any_attribute,
            })
        }
    }
    #[derive(Debug)]
    pub struct TitleDeserializer {
        text_before: Option<Text>,
        dir: Vec<Mixed<super::Dir>>,
        state__: Box<TitleDeserializerState>,
    }
    #[derive(Debug)]
    enum TitleDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Dir(Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl TitleDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Box::new(Self {
                text_before: None,
                dir: Vec::new(),
                state__: Box::new(TitleDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: TitleDeserializerState,
        ) -> Result<(), Error> {
            use TitleDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Dir(Some(deserializer)) => self.store_dir(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_dir(&mut self, value: Mixed<super::Dir>) -> Result<(), Error> {
            self.dir.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<TitleDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use TitleDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Dir(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Dir(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Dir(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_dir<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Mixed<super::Dir>>,
            fallback: &mut Option<TitleDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use TitleDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_dir(data)?;
                    *self.state__ = S::Dir(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Dir(Some(deserializer)));
                    *self.state__ = S::Dir(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Title> for Box<TitleDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Title> {
            helper.init_deserializer_from_start_event(event, TitleDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Title> {
            use TitleDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Dir(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_dir(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Dir(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"dir",
                            true,
                        )?;
                        match self.handle_dir(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Title, Error> {
            let state = replace(&mut *self.state__, TitleDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Title {
                text_before: self.text_before,
                dir: self.dir,
            })
        }
    }
    #[derive(Debug)]
    pub struct NsDeserializer {
        uri: String,
        prefix: String,
        any_attribute: AnyAttributes,
        state__: Box<NsDeserializerState>,
    }
    #[derive(Debug)]
    enum NsDeserializerState {
        Init__,
        Unknown__,
    }
    impl NsDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut uri: Option<String> = None;
            let mut prefix: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"uri")
                ) {
                    helper.read_attrib(&mut uri, b"uri", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"prefix")
                ) {
                    helper.read_attrib(&mut prefix, b"prefix", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                uri: uri.ok_or_else(|| ErrorKind::MissingAttribute("uri".into()))?,
                prefix: prefix.ok_or_else(|| ErrorKind::MissingAttribute("prefix".into()))?,
                any_attribute: any_attribute,
                state__: Box::new(NsDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: NsDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::Ns> for Box<NsDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Ns> {
            helper.init_deserializer_from_start_event(event, NsDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Ns> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Ns, Error> {
            let state = replace(&mut *self.state__, NsDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Ns {
                uri: self.uri,
                prefix: self.prefix,
                any_attribute: self.any_attribute,
            })
        }
    }
    #[derive(Debug)]
    pub struct PDeserializer {
        id: Option<String>,
        class: Option<String>,
        icon: Option<String>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::PContent>,
        state__: Box<PDeserializerState>,
    }
    #[derive(Debug)]
    enum PDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::PContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl PDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut id: Option<String> = None;
            let mut class: Option<String> = None;
            let mut icon: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"class")
                ) {
                    helper.read_attrib(&mut class, b"class", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                id: id,
                class: class,
                icon: icon,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(PDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: PDeserializerState,
        ) -> Result<(), Error> {
            use PDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::PContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<PDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::PContent>,
            fallback: &mut Option<PDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::P> for Box<PDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::P> {
            helper.init_deserializer_from_start_event(event, PDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::P> {
            use PDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::PContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::P, Error> {
            let state = replace(&mut *self.state__, PDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::P {
                id: self.id,
                class: self.class,
                icon: self.icon,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct PContentDeserializer {
        state__: Box<PContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum PContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Dir(
            Option<Mixed<super::Dir>>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
        ),
        Emph(
            Option<Mixed<super::Emph>>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
        ),
        Span(
            Option<Mixed<super::Span>>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::PContent),
        Unknown__,
    }
    impl PContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"dir")
                ) {
                    let output = <Mixed<super::Dir> as WithDeserializer>::init(helper, event)?;
                    return self.handle_dir(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"emph")
                ) {
                    let output = <Mixed<super::Emph> as WithDeserializer>::init(helper, event)?;
                    return self.handle_emph(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"span")
                ) {
                    let output = <Mixed<super::Span> as WithDeserializer>::init(helper, event)?;
                    return self.handle_span(helper, Default::default(), None, output);
                }
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = PContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: PContentDeserializerState,
        ) -> Result<super::PContent, Error> {
            use PContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::PContent::Any0(
                        helper.finish_element("any27", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::PContent::Any1(
                        helper.finish_element("any28", values)?,
                    ))
                }
                S::Dir(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PContentDeserializer::store_dir(&mut values, value)?;
                    }
                    Ok(super::PContent::Dir(helper.finish_element("dir", values)?))
                }
                S::Emph(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PContentDeserializer::store_emph(&mut values, value)?;
                    }
                    Ok(super::PContent::Emph(
                        helper.finish_element("emph", values)?,
                    ))
                }
                S::Span(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PContentDeserializer::store_span(&mut values, value)?;
                    }
                    Ok(super::PContent::Span(
                        helper.finish_element("span", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any27",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any28",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_dir(
            values: &mut Option<Mixed<super::Dir>>,
            value: Mixed<super::Dir>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"dir")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_emph(
            values: &mut Option<Mixed<super::Emph>>,
            value: Mixed<super::Emph>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"emph")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_span(
            values: &mut Option<Mixed<super::Span>>,
            value: Mixed<super::Span>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"span")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PContentDeserializer::store_any_0(&mut values, data)?;
                    let data =
                        PContentDeserializer::finish_state(helper, S::Any0(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PContentDeserializer::store_any_1(&mut values, data)?;
                    let data =
                        PContentDeserializer::finish_state(helper, S::Any1(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_dir<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Dir>>,
            fallback: Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Dir>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PContentDeserializer::store_dir(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PContentDeserializer::store_dir(&mut values, data)?;
                    let data =
                        PContentDeserializer::finish_state(helper, S::Dir(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Dir(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_emph<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Emph>>,
            fallback: Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Emph>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PContentDeserializer::store_emph(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PContentDeserializer::store_emph(&mut values, data)?;
                    let data =
                        PContentDeserializer::finish_state(helper, S::Emph(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Emph(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_span<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Span>>,
            fallback: Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Span>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PContentDeserializer::store_span(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PContentDeserializer::store_span(&mut values, data)?;
                    let data =
                        PContentDeserializer::finish_state(helper, S::Span(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Span(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::PContent> for Box<PContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PContent> {
            let deserializer = Box::new(PContentDeserializer {
                state__: Box::new(PContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, PContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PContent> {
            use PContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Dir(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Emph(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Span(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                PContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Dir(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"dir",
                            true,
                        )?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Emph(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"emph",
                            false,
                        )?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Span(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"span",
                            true,
                        )?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::PContent, Error> {
            PContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct LetDeserializer {
        name: String,
        value: Option<String>,
        content: Vec<super::LetContent>,
        state__: Box<LetDeserializerState>,
    }
    #[derive(Debug)]
    enum LetDeserializerState {
        Init__,
        Next__,
        Content__(<super::LetContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl LetDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut name: Option<String> = None;
            let mut value: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"value")
                ) {
                    helper.read_attrib(&mut value, b"value", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Box::new(Self {
                name: name.ok_or_else(|| ErrorKind::MissingAttribute("name".into()))?,
                value: value,
                content: Vec::new(),
                state__: Box::new(LetDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: LetDeserializerState,
        ) -> Result<(), Error> {
            if let LetDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::LetContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::LetContent>,
            fallback: &mut Option<LetDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use LetDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Let> for Box<LetDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Let> {
            helper.init_deserializer_from_start_event(event, LetDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Let> {
            use LetDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::LetContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Let, Error> {
            let state = replace(&mut *self.state__, LetDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Let {
                name: self.name,
                value: self.value,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct LetContentDeserializer {
        state__: Box<LetContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum LetContentDeserializerState {
        Init__,
        Any0(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Done__(super::LetContent),
        Unknown__,
    }
    impl LetContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(_) | Event::Empty(_) = &event {
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = LetContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: LetContentDeserializerState,
        ) -> Result<super::LetContent, Error> {
            use LetContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        LetContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::LetContent::Any0(
                        helper.finish_element("any24", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        LetContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::LetContent::Any1(
                        helper.finish_element("any25", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any24",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any25",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use LetContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                LetContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    LetContentDeserializer::store_any_0(&mut values, data)?;
                    let data =
                        LetContentDeserializer::finish_state(helper, S::Any0(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use LetContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                LetContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    LetContentDeserializer::store_any_1(&mut values, data)?;
                    let data =
                        LetContentDeserializer::finish_state(helper, S::Any1(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::LetContent> for Box<LetContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::LetContent> {
            let deserializer = Box::new(LetContentDeserializer {
                state__: Box::new(LetContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, LetContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::LetContent> {
            use LetContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                LetContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::LetContent, Error> {
            LetContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct PhaseDeserializer {
        id: String,
        icon: Option<String>,
        see: Option<String>,
        fpi: Option<String>,
        lang: Option<String>,
        space: Option<super::Space>,
        any_attribute: AnyAttributes,
        content: Vec<super::PhaseContent>,
        state__: Box<PhaseDeserializerState>,
    }
    #[derive(Debug)]
    enum PhaseDeserializerState {
        Init__,
        Next__,
        Content__(<super::PhaseContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl PhaseDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut id: Option<String> = None;
            let mut icon: Option<String> = None;
            let mut see: Option<String> = None;
            let mut fpi: Option<String> = None;
            let mut lang: Option<String> = None;
            let mut space: Option<super::Space> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"see")
                ) {
                    helper.read_attrib(&mut see, b"see", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"fpi")
                ) {
                    helper.read_attrib(&mut fpi, b"fpi", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"space")
                ) {
                    helper.read_attrib(&mut space, b"space", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                id: id.ok_or_else(|| ErrorKind::MissingAttribute("id".into()))?,
                icon: icon,
                see: see,
                fpi: fpi,
                lang: lang,
                space: space,
                any_attribute: any_attribute,
                content: Vec::new(),
                state__: Box::new(PhaseDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: PhaseDeserializerState,
        ) -> Result<(), Error> {
            if let PhaseDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::PhaseContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::PhaseContent>,
            fallback: &mut Option<PhaseDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PhaseDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Phase> for Box<PhaseDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Phase> {
            helper.init_deserializer_from_start_event(event, PhaseDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Phase> {
            use PhaseDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::PhaseContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Phase, Error> {
            let state = replace(&mut *self.state__, PhaseDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Phase {
                id: self.id,
                icon: self.icon,
                see: self.see,
                fpi: self.fpi,
                lang: self.lang,
                space: self.space,
                any_attribute: self.any_attribute,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct PhaseContentDeserializer {
        state__: Box<PhaseContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum PhaseContentDeserializerState {
        Init__,
        Any0(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Include(
            Option<super::Include>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
        ),
        P(
            Option<super::P>,
            Option<<super::P as WithDeserializer>::Deserializer>,
            Option<<super::P as WithDeserializer>::Deserializer>,
        ),
        Let(
            Option<super::Let>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
        ),
        Active(
            Option<super::Active>,
            Option<<super::Active as WithDeserializer>::Deserializer>,
            Option<<super::Active as WithDeserializer>::Deserializer>,
        ),
        Done__(super::PhaseContent),
        Unknown__,
    }
    impl PhaseContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"include")
                ) {
                    let output = <super::Include as WithDeserializer>::init(helper, event)?;
                    return self.handle_include(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"p")
                ) {
                    let output = <super::P as WithDeserializer>::init(helper, event)?;
                    return self.handle_p(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"let")
                ) {
                    let output = <super::Let as WithDeserializer>::init(helper, event)?;
                    return self.handle_let_(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"active")
                ) {
                    let output = <super::Active as WithDeserializer>::init(helper, event)?;
                    return self.handle_active(helper, Default::default(), None, output);
                }
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = PhaseContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: PhaseContentDeserializerState,
        ) -> Result<super::PhaseContent, Error> {
            use PhaseContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PhaseContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::PhaseContent::Any0(
                        helper.finish_element("any35", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PhaseContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::PhaseContent::Any1(
                        helper.finish_element("any36", values)?,
                    ))
                }
                S::Include(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PhaseContentDeserializer::store_include(&mut values, value)?;
                    }
                    Ok(super::PhaseContent::Include(
                        helper.finish_element("include", values)?,
                    ))
                }
                S::P(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PhaseContentDeserializer::store_p(&mut values, value)?;
                    }
                    Ok(super::PhaseContent::P(helper.finish_element("p", values)?))
                }
                S::Let(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PhaseContentDeserializer::store_let_(&mut values, value)?;
                    }
                    Ok(super::PhaseContent::Let(
                        helper.finish_element("let", values)?,
                    ))
                }
                S::Active(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PhaseContentDeserializer::store_active(&mut values, value)?;
                    }
                    Ok(super::PhaseContent::Active(
                        helper.finish_element("active", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any35",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any36",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_include(
            values: &mut Option<super::Include>,
            value: super::Include,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"include",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_p(values: &mut Option<super::P>, value: super::P) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"p")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_let_(values: &mut Option<super::Let>, value: super::Let) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"let")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_active(
            values: &mut Option<super::Active>,
            value: super::Active,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"active",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PhaseContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PhaseContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PhaseContentDeserializer::store_any_0(&mut values, data)?;
                    let data = PhaseContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PhaseContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PhaseContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PhaseContentDeserializer::store_any_1(&mut values, data)?;
                    let data = PhaseContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_include<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Include>,
            fallback: Option<<super::Include as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Include>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PhaseContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PhaseContentDeserializer::store_include(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PhaseContentDeserializer::store_include(&mut values, data)?;
                    let data = PhaseContentDeserializer::finish_state(
                        helper,
                        S::Include(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Include(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_p<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::P>,
            fallback: Option<<super::P as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::P>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PhaseContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PhaseContentDeserializer::store_p(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PhaseContentDeserializer::store_p(&mut values, data)?;
                    let data =
                        PhaseContentDeserializer::finish_state(helper, S::P(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::P(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_let_<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Let>,
            fallback: Option<<super::Let as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Let>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PhaseContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PhaseContentDeserializer::store_let_(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PhaseContentDeserializer::store_let_(&mut values, data)?;
                    let data =
                        PhaseContentDeserializer::finish_state(helper, S::Let(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Let(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_active<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Active>,
            fallback: Option<<super::Active as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Active>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PhaseContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PhaseContentDeserializer::store_active(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PhaseContentDeserializer::store_active(&mut values, data)?;
                    let data = PhaseContentDeserializer::finish_state(
                        helper,
                        S::Active(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Active(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::PhaseContent> for Box<PhaseContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PhaseContent> {
            let deserializer = Box::new(PhaseContentDeserializer {
                state__: Box::new(PhaseContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, PhaseContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PhaseContent> {
            use PhaseContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Include(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::P(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_p(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Let(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Active(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_active(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                PhaseContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Include(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"include",
                            false,
                        )?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::P(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"p",
                            true,
                        )?;
                        match self.handle_p(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Let(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"let",
                            true,
                        )?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Active(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"active",
                            true,
                        )?;
                        match self.handle_active(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::PhaseContent, Error> {
            PhaseContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct PatternDeserializer {
        documents: Option<String>,
        icon: Option<String>,
        see: Option<String>,
        fpi: Option<String>,
        lang: Option<String>,
        space: Option<super::Space>,
        any_attribute: AnyAttributes,
        abstract_: Option<super::PatternAbstractType>,
        id: Option<String>,
        is_a: Option<String>,
        content: Vec<super::PatternContent>,
        state__: Box<PatternDeserializerState>,
    }
    #[derive(Debug)]
    enum PatternDeserializerState {
        Init__,
        Next__,
        Content__(<super::PatternContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl PatternDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut documents: Option<String> = None;
            let mut icon: Option<String> = None;
            let mut see: Option<String> = None;
            let mut fpi: Option<String> = None;
            let mut lang: Option<String> = None;
            let mut space: Option<super::Space> = None;
            let mut any_attribute = AnyAttributes::default();
            let mut abstract_: Option<super::PatternAbstractType> = None;
            let mut id: Option<String> = None;
            let mut is_a: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"documents")
                ) {
                    helper.read_attrib(&mut documents, b"documents", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"see")
                ) {
                    helper.read_attrib(&mut see, b"see", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"fpi")
                ) {
                    helper.read_attrib(&mut fpi, b"fpi", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"space")
                ) {
                    helper.read_attrib(&mut space, b"space", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"abstract")
                ) {
                    helper.read_attrib(&mut abstract_, b"abstract", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"is-a")
                ) {
                    helper.read_attrib(&mut is_a, b"is-a", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                documents: documents,
                icon: icon,
                see: see,
                fpi: fpi,
                lang: lang,
                space: space,
                any_attribute: any_attribute,
                abstract_: abstract_,
                id: id,
                is_a: is_a,
                content: Vec::new(),
                state__: Box::new(PatternDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: PatternDeserializerState,
        ) -> Result<(), Error> {
            if let PatternDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::PatternContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::PatternContent>,
            fallback: &mut Option<PatternDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Pattern> for Box<PatternDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Pattern> {
            helper.init_deserializer_from_start_event(event, PatternDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Pattern> {
            use PatternDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::PatternContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Pattern, Error> {
            let state = replace(&mut *self.state__, PatternDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Pattern {
                documents: self.documents,
                icon: self.icon,
                see: self.see,
                fpi: self.fpi,
                lang: self.lang,
                space: self.space,
                any_attribute: self.any_attribute,
                abstract_: self.abstract_,
                id: self.id,
                is_a: self.is_a,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct PatternContentDeserializer {
        state__: Box<PatternContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum PatternContentDeserializerState {
        Init__,
        Any0(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Include(
            Option<super::Include>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
        ),
        Title(
            Option<super::Title>,
            Option<<super::Title as WithDeserializer>::Deserializer>,
            Option<<super::Title as WithDeserializer>::Deserializer>,
        ),
        P(
            Option<super::P>,
            Option<<super::P as WithDeserializer>::Deserializer>,
            Option<<super::P as WithDeserializer>::Deserializer>,
        ),
        Param(
            Option<super::Param>,
            Option<<super::Param as WithDeserializer>::Deserializer>,
            Option<<super::Param as WithDeserializer>::Deserializer>,
        ),
        Let(
            Option<super::Let>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
        ),
        Rule(
            Option<super::Rule>,
            Option<<super::Rule as WithDeserializer>::Deserializer>,
            Option<<super::Rule as WithDeserializer>::Deserializer>,
        ),
        Done__(super::PatternContent),
        Unknown__,
    }
    impl PatternContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"include")
                ) {
                    let output = <super::Include as WithDeserializer>::init(helper, event)?;
                    return self.handle_include(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"title")
                ) {
                    let output = <super::Title as WithDeserializer>::init(helper, event)?;
                    return self.handle_title(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"p")
                ) {
                    let output = <super::P as WithDeserializer>::init(helper, event)?;
                    return self.handle_p(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"param")
                ) {
                    let output = <super::Param as WithDeserializer>::init(helper, event)?;
                    return self.handle_param(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"let")
                ) {
                    let output = <super::Let as WithDeserializer>::init(helper, event)?;
                    return self.handle_let_(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"rule")
                ) {
                    let output = <super::Rule as WithDeserializer>::init(helper, event)?;
                    return self.handle_rule(helper, Default::default(), None, output);
                }
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = PatternContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: PatternContentDeserializerState,
        ) -> Result<super::PatternContent, Error> {
            use PatternContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::PatternContent::Any0(
                        helper.finish_element("any31", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::PatternContent::Any1(
                        helper.finish_element("any32", values)?,
                    ))
                }
                S::Include(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_include(&mut values, value)?;
                    }
                    Ok(super::PatternContent::Include(
                        helper.finish_element("include", values)?,
                    ))
                }
                S::Title(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_title(&mut values, value)?;
                    }
                    Ok(super::PatternContent::Title(
                        helper.finish_element("title", values)?,
                    ))
                }
                S::P(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_p(&mut values, value)?;
                    }
                    Ok(super::PatternContent::P(
                        helper.finish_element("p", values)?,
                    ))
                }
                S::Param(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_param(&mut values, value)?;
                    }
                    Ok(super::PatternContent::Param(
                        helper.finish_element("param", values)?,
                    ))
                }
                S::Let(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_let_(&mut values, value)?;
                    }
                    Ok(super::PatternContent::Let(
                        helper.finish_element("let", values)?,
                    ))
                }
                S::Rule(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PatternContentDeserializer::store_rule(&mut values, value)?;
                    }
                    Ok(super::PatternContent::Rule(
                        helper.finish_element("rule", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any31",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any32",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_include(
            values: &mut Option<super::Include>,
            value: super::Include,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"include",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_title(
            values: &mut Option<super::Title>,
            value: super::Title,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"title",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_p(values: &mut Option<super::P>, value: super::P) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"p")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_param(
            values: &mut Option<super::Param>,
            value: super::Param,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"param",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_let_(values: &mut Option<super::Let>, value: super::Let) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"let")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_rule(values: &mut Option<super::Rule>, value: super::Rule) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"rule")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_any_0(&mut values, data)?;
                    let data = PatternContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_any_1(&mut values, data)?;
                    let data = PatternContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_include<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Include>,
            fallback: Option<<super::Include as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Include>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_include(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_include(&mut values, data)?;
                    let data = PatternContentDeserializer::finish_state(
                        helper,
                        S::Include(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Include(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_title<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Title>,
            fallback: Option<<super::Title as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Title>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_title(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_title(&mut values, data)?;
                    let data = PatternContentDeserializer::finish_state(
                        helper,
                        S::Title(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Title(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_p<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::P>,
            fallback: Option<<super::P as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::P>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_p(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_p(&mut values, data)?;
                    let data =
                        PatternContentDeserializer::finish_state(helper, S::P(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::P(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_param<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Param>,
            fallback: Option<<super::Param as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Param>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_param(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_param(&mut values, data)?;
                    let data = PatternContentDeserializer::finish_state(
                        helper,
                        S::Param(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Param(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_let_<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Let>,
            fallback: Option<<super::Let as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Let>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_let_(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_let_(&mut values, data)?;
                    let data = PatternContentDeserializer::finish_state(
                        helper,
                        S::Let(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Let(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_rule<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Rule>,
            fallback: Option<<super::Rule as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Rule>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PatternContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PatternContentDeserializer::store_rule(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PatternContentDeserializer::store_rule(&mut values, data)?;
                    let data = PatternContentDeserializer::finish_state(
                        helper,
                        S::Rule(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Rule(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::PatternContent> for Box<PatternContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PatternContent> {
            let deserializer = Box::new(PatternContentDeserializer {
                state__: Box::new(PatternContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, PatternContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PatternContent> {
            use PatternContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Include(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Title(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_title(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::P(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_p(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Param(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_param(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Let(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Rule(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_rule(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                PatternContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Include(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"include",
                            false,
                        )?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Title(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"title",
                            true,
                        )?;
                        match self.handle_title(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::P(values, fallback, None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"p",
                            true,
                        )?;
                        match self.handle_p(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Param(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"param",
                            false,
                        )?;
                        match self.handle_param(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Let(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"let",
                            true,
                        )?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Rule(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"rule",
                            true,
                        )?;
                        match self.handle_rule(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::PatternContent, Error> {
            PatternContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct DiagnosticsDeserializer {
        any_attribute: AnyAttributes,
        content: Vec<super::DiagnosticsContent>,
        state__: Box<DiagnosticsDeserializerState>,
    }
    #[derive(Debug)]
    enum DiagnosticsDeserializerState {
        Init__,
        Next__,
        Content__(<super::DiagnosticsContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl DiagnosticsDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                any_attribute.push(attrib)?;
            }
            Ok(Box::new(Self {
                any_attribute: any_attribute,
                content: Vec::new(),
                state__: Box::new(DiagnosticsDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: DiagnosticsDeserializerState,
        ) -> Result<(), Error> {
            if let DiagnosticsDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::DiagnosticsContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::DiagnosticsContent>,
            fallback: &mut Option<DiagnosticsDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticsDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Diagnostics> for Box<DiagnosticsDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Diagnostics> {
            helper.init_deserializer_from_start_event(
                event,
                DiagnosticsDeserializer::from_bytes_start,
            )
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Diagnostics> {
            use DiagnosticsDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output =
                            <super::DiagnosticsContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Diagnostics, Error> {
            let state = replace(&mut *self.state__, DiagnosticsDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Diagnostics {
                any_attribute: self.any_attribute,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct DiagnosticsContentDeserializer {
        state__: Box<DiagnosticsContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum DiagnosticsContentDeserializerState {
        Init__,
        Any0(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Include(
            Option<super::Include>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
        ),
        Diagnostic(
            Option<super::Diagnostic>,
            Option<<super::Diagnostic as WithDeserializer>::Deserializer>,
            Option<<super::Diagnostic as WithDeserializer>::Deserializer>,
        ),
        Done__(super::DiagnosticsContent),
        Unknown__,
    }
    impl DiagnosticsContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"include")
                ) {
                    let output = <super::Include as WithDeserializer>::init(helper, event)?;
                    return self.handle_include(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"diagnostic")
                ) {
                    let output = <super::Diagnostic as WithDeserializer>::init(helper, event)?;
                    return self.handle_diagnostic(helper, Default::default(), None, output);
                }
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = DiagnosticsContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: DiagnosticsContentDeserializerState,
        ) -> Result<super::DiagnosticsContent, Error> {
            use DiagnosticsContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticsContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::DiagnosticsContent::Any0(
                        helper.finish_element("any20", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticsContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::DiagnosticsContent::Any1(
                        helper.finish_element("any21", values)?,
                    ))
                }
                S::Include(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticsContentDeserializer::store_include(&mut values, value)?;
                    }
                    Ok(super::DiagnosticsContent::Include(
                        helper.finish_element("include", values)?,
                    ))
                }
                S::Diagnostic(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticsContentDeserializer::store_diagnostic(&mut values, value)?;
                    }
                    Ok(super::DiagnosticsContent::Diagnostic(
                        helper.finish_element("diagnostic", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any20",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any21",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_include(
            values: &mut Option<super::Include>,
            value: super::Include,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"include",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_diagnostic(
            values: &mut Option<super::Diagnostic>,
            value: super::Diagnostic,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"diagnostic",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticsContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticsContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticsContentDeserializer::store_any_0(&mut values, data)?;
                    let data = DiagnosticsContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticsContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticsContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticsContentDeserializer::store_any_1(&mut values, data)?;
                    let data = DiagnosticsContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_include<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Include>,
            fallback: Option<<super::Include as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Include>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticsContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticsContentDeserializer::store_include(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticsContentDeserializer::store_include(&mut values, data)?;
                    let data = DiagnosticsContentDeserializer::finish_state(
                        helper,
                        S::Include(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Include(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_diagnostic<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Diagnostic>,
            fallback: Option<<super::Diagnostic as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Diagnostic>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticsContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticsContentDeserializer::store_diagnostic(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticsContentDeserializer::store_diagnostic(&mut values, data)?;
                    let data = DiagnosticsContentDeserializer::finish_state(
                        helper,
                        S::Diagnostic(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Diagnostic(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::DiagnosticsContent> for Box<DiagnosticsContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DiagnosticsContent> {
            let deserializer = Box::new(DiagnosticsContentDeserializer {
                state__: Box::new(DiagnosticsContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, DiagnosticsContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DiagnosticsContent> {
            use DiagnosticsContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Include(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Diagnostic(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_diagnostic(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                DiagnosticsContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Include(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"include",
                            false,
                        )?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Diagnostic(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"diagnostic",
                            true,
                        )?;
                        match self.handle_diagnostic(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(
            self,
            helper: &mut DeserializeHelper,
        ) -> Result<super::DiagnosticsContent, Error> {
            DiagnosticsContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct PropertiesDeserializer {
        property: Vec<super::Property>,
        state__: Box<PropertiesDeserializerState>,
    }
    #[derive(Debug)]
    enum PropertiesDeserializerState {
        Init__,
        Property(Option<<super::Property as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl PropertiesDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Box::new(Self {
                property: Vec::new(),
                state__: Box::new(PropertiesDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: PropertiesDeserializerState,
        ) -> Result<(), Error> {
            use PropertiesDeserializerState as S;
            match state {
                S::Property(Some(deserializer)) => {
                    self.store_property(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_property(&mut self, value: super::Property) -> Result<(), Error> {
            self.property.push(value);
            Ok(())
        }
        fn handle_property<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::Property>,
            fallback: &mut Option<PropertiesDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertiesDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_property(data)?;
                    *self.state__ = S::Property(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Property(Some(deserializer)));
                    *self.state__ = S::Property(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Properties> for Box<PropertiesDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Properties> {
            helper
                .init_deserializer_from_start_event(event, PropertiesDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Properties> {
            use PropertiesDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Property(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_property(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Property(None);
                        event
                    }
                    (S::Property(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"property",
                            true,
                        )?;
                        match self.handle_property(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Properties, Error> {
            let state = replace(&mut *self.state__, PropertiesDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Properties {
                property: self.property,
            })
        }
    }
    #[derive(Debug)]
    pub struct DirDeserializer {
        value: Option<super::DirValueType>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::DirContent>,
        state__: Box<DirDeserializerState>,
    }
    #[derive(Debug)]
    enum DirDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::DirContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl DirDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut value: Option<super::DirValueType> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"value")
                ) {
                    helper.read_attrib(&mut value, b"value", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                value: value,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(DirDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: DirDeserializerState,
        ) -> Result<(), Error> {
            use DirDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::DirContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<DirDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DirDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::DirContent>,
            fallback: &mut Option<DirDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DirDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Dir> for Box<DirDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Dir> {
            helper.init_deserializer_from_start_event(event, DirDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Dir> {
            use DirDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::DirContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Dir, Error> {
            let state = replace(&mut *self.state__, DirDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Dir {
                value: self.value,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct DirContentDeserializer {
        state__: Box<DirContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum DirContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::DirContent),
        Unknown__,
    }
    impl DirContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(_) | Event::Empty(_) = &event {
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = DirContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: DirContentDeserializerState,
        ) -> Result<super::DirContent, Error> {
            use DirContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DirContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::DirContent::Any0(
                        helper.finish_element("any22", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DirContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::DirContent::Any1(
                        helper.finish_element("any23", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any22",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any23",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DirContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DirContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DirContentDeserializer::store_any_0(&mut values, data)?;
                    let data =
                        DirContentDeserializer::finish_state(helper, S::Any0(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DirContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DirContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DirContentDeserializer::store_any_1(&mut values, data)?;
                    let data =
                        DirContentDeserializer::finish_state(helper, S::Any1(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::DirContent> for Box<DirContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DirContent> {
            let deserializer = Box::new(DirContentDeserializer {
                state__: Box::new(DirContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, DirContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DirContent> {
            use DirContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                DirContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::DirContent, Error> {
            DirContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct EmphDeserializer {
        text: Option<Text>,
        state__: Box<EmphDeserializerState>,
    }
    #[derive(Debug)]
    enum EmphDeserializerState {
        Init__,
        Text(Option<<Text as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl EmphDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                helper.raise_unexpected_attrib_checked(&attrib)?;
            }
            Ok(Box::new(Self {
                text: None,
                state__: Box::new(EmphDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: EmphDeserializerState,
        ) -> Result<(), Error> {
            use EmphDeserializerState as S;
            match state {
                S::Text(Some(deserializer)) => self.store_text(deserializer.finish(helper)?)?,
                _ => (),
            }
            Ok(())
        }
        fn store_text(&mut self, value: Text) -> Result<(), Error> {
            if self.text.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"text")))?;
            }
            self.text = Some(value);
            Ok(())
        }
        fn handle_text<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<EmphDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use EmphDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text(data)?;
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Text(Some(deserializer)));
                    *self.state__ = S::Done__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Emph> for Box<EmphDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Emph> {
            helper.init_deserializer_from_start_event(event, EmphDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Emph> {
            use EmphDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Text(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text(helper, output, &mut fallback)? {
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
                        *self.state__ = S::Text(None);
                        event
                    }
                    (S::Text(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Emph, Error> {
            let state = replace(&mut *self.state__, EmphDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Emph { text: self.text })
        }
    }
    #[derive(Debug)]
    pub struct SpanDeserializer {
        class: String,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::SpanContent>,
        state__: Box<SpanDeserializerState>,
    }
    #[derive(Debug)]
    enum SpanDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::SpanContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl SpanDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut class: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"class")
                ) {
                    helper.read_attrib(&mut class, b"class", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                class: class.ok_or_else(|| ErrorKind::MissingAttribute("class".into()))?,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(SpanDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: SpanDeserializerState,
        ) -> Result<(), Error> {
            use SpanDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::SpanContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<SpanDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SpanDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::SpanContent>,
            fallback: &mut Option<SpanDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SpanDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Span> for Box<SpanDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Span> {
            helper.init_deserializer_from_start_event(event, SpanDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Span> {
            use SpanDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output = <super::SpanContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Span, Error> {
            let state = replace(&mut *self.state__, SpanDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Span {
                class: self.class,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct SpanContentDeserializer {
        state__: Box<SpanContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum SpanContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::SpanContent),
        Unknown__,
    }
    impl SpanContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(_) | Event::Empty(_) = &event {
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = SpanContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: SpanContentDeserializerState,
        ) -> Result<super::SpanContent, Error> {
            use SpanContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SpanContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::SpanContent::Any0(
                        helper.finish_element("any51", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        SpanContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::SpanContent::Any1(
                        helper.finish_element("any52", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any51",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any52",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SpanContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SpanContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SpanContentDeserializer::store_any_0(&mut values, data)?;
                    let data =
                        SpanContentDeserializer::finish_state(helper, S::Any0(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use SpanContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                SpanContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    SpanContentDeserializer::store_any_1(&mut values, data)?;
                    let data =
                        SpanContentDeserializer::finish_state(helper, S::Any1(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::SpanContent> for Box<SpanContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SpanContent> {
            let deserializer = Box::new(SpanContentDeserializer {
                state__: Box::new(SpanContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, SpanContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::SpanContent> {
            use SpanContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                SpanContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::SpanContent, Error> {
            SpanContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ActiveDeserializer {
        pattern: String,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::ActiveContent>,
        state__: Box<ActiveDeserializerState>,
    }
    #[derive(Debug)]
    enum ActiveDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::ActiveContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ActiveDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut pattern: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"pattern")
                ) {
                    helper.read_attrib(&mut pattern, b"pattern", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                pattern: pattern.ok_or_else(|| ErrorKind::MissingAttribute("pattern".into()))?,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(ActiveDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ActiveDeserializerState,
        ) -> Result<(), Error> {
            use ActiveDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::ActiveContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<ActiveDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ActiveDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ActiveContent>,
            fallback: &mut Option<ActiveDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ActiveDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Active> for Box<ActiveDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Active> {
            helper.init_deserializer_from_start_event(event, ActiveDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Active> {
            use ActiveDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::ActiveContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Active, Error> {
            let state = replace(&mut *self.state__, ActiveDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Active {
                pattern: self.pattern,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct ActiveContentDeserializer {
        state__: Box<ActiveContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ActiveContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Dir(
            Option<Mixed<super::Dir>>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
        ),
        Emph(
            Option<Mixed<super::Emph>>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
        ),
        Span(
            Option<Mixed<super::Span>>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ActiveContent),
        Unknown__,
    }
    impl ActiveContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"dir")
                ) {
                    let output = <Mixed<super::Dir> as WithDeserializer>::init(helper, event)?;
                    return self.handle_dir(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"emph")
                ) {
                    let output = <Mixed<super::Emph> as WithDeserializer>::init(helper, event)?;
                    return self.handle_emph(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"span")
                ) {
                    let output = <Mixed<super::Span> as WithDeserializer>::init(helper, event)?;
                    return self.handle_span(helper, Default::default(), None, output);
                }
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = ActiveContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ActiveContentDeserializerState,
        ) -> Result<super::ActiveContent, Error> {
            use ActiveContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ActiveContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::ActiveContent::Any0(
                        helper.finish_element("any8", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ActiveContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::ActiveContent::Any1(
                        helper.finish_element("any9", values)?,
                    ))
                }
                S::Dir(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ActiveContentDeserializer::store_dir(&mut values, value)?;
                    }
                    Ok(super::ActiveContent::Dir(
                        helper.finish_element("dir", values)?,
                    ))
                }
                S::Emph(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ActiveContentDeserializer::store_emph(&mut values, value)?;
                    }
                    Ok(super::ActiveContent::Emph(
                        helper.finish_element("emph", values)?,
                    ))
                }
                S::Span(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ActiveContentDeserializer::store_span(&mut values, value)?;
                    }
                    Ok(super::ActiveContent::Span(
                        helper.finish_element("span", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"any8")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"any9")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_dir(
            values: &mut Option<Mixed<super::Dir>>,
            value: Mixed<super::Dir>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"dir")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_emph(
            values: &mut Option<Mixed<super::Emph>>,
            value: Mixed<super::Emph>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"emph")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_span(
            values: &mut Option<Mixed<super::Span>>,
            value: Mixed<super::Span>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"span")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ActiveContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ActiveContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ActiveContentDeserializer::store_any_0(&mut values, data)?;
                    let data = ActiveContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ActiveContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ActiveContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ActiveContentDeserializer::store_any_1(&mut values, data)?;
                    let data = ActiveContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_dir<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Dir>>,
            fallback: Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Dir>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ActiveContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ActiveContentDeserializer::store_dir(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ActiveContentDeserializer::store_dir(&mut values, data)?;
                    let data = ActiveContentDeserializer::finish_state(
                        helper,
                        S::Dir(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Dir(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_emph<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Emph>>,
            fallback: Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Emph>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ActiveContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ActiveContentDeserializer::store_emph(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ActiveContentDeserializer::store_emph(&mut values, data)?;
                    let data = ActiveContentDeserializer::finish_state(
                        helper,
                        S::Emph(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Emph(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_span<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Span>>,
            fallback: Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Span>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ActiveContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ActiveContentDeserializer::store_span(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ActiveContentDeserializer::store_span(&mut values, data)?;
                    let data = ActiveContentDeserializer::finish_state(
                        helper,
                        S::Span(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Span(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ActiveContent> for Box<ActiveContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ActiveContent> {
            let deserializer = Box::new(ActiveContentDeserializer {
                state__: Box::new(ActiveContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, ActiveContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ActiveContent> {
            use ActiveContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Dir(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Emph(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Span(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                ActiveContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Dir(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"dir",
                            true,
                        )?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Emph(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"emph",
                            false,
                        )?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Span(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"span",
                            true,
                        )?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::ActiveContent, Error> {
            ActiveContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ParamDeserializer {
        name: String,
        value: String,
        state__: Box<ParamDeserializerState>,
    }
    #[derive(Debug)]
    enum ParamDeserializerState {
        Init__,
        Unknown__,
    }
    impl ParamDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut name: Option<String> = None;
            let mut value: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"name")
                ) {
                    helper.read_attrib(&mut name, b"name", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"value")
                ) {
                    helper.read_attrib(&mut value, b"value", &attrib.value)?;
                } else {
                    helper.raise_unexpected_attrib_checked(&attrib)?;
                }
            }
            Ok(Box::new(Self {
                name: name.ok_or_else(|| ErrorKind::MissingAttribute("name".into()))?,
                value: value.ok_or_else(|| ErrorKind::MissingAttribute("value".into()))?,
                state__: Box::new(ParamDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ParamDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::Param> for Box<ParamDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Param> {
            helper.init_deserializer_from_start_event(event, ParamDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Param> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Param, Error> {
            let state = replace(&mut *self.state__, ParamDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Param {
                name: self.name,
                value: self.value,
            })
        }
    }
    #[derive(Debug)]
    pub struct RuleDeserializer {
        flag: Option<String>,
        icon: Option<String>,
        see: Option<String>,
        fpi: Option<String>,
        lang: Option<String>,
        space: Option<super::Space>,
        role: Option<String>,
        subject: Option<String>,
        any_attribute: AnyAttributes,
        abstract_: Option<super::PatternAbstractType>,
        id: Option<String>,
        context: Option<String>,
        content: Vec<super::RuleContent>,
        state__: Box<RuleDeserializerState>,
    }
    #[derive(Debug)]
    enum RuleDeserializerState {
        Init__,
        Next__,
        Content__(<super::RuleContent as WithDeserializer>::Deserializer),
        Unknown__,
    }
    impl RuleDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut flag: Option<String> = None;
            let mut icon: Option<String> = None;
            let mut see: Option<String> = None;
            let mut fpi: Option<String> = None;
            let mut lang: Option<String> = None;
            let mut space: Option<super::Space> = None;
            let mut role: Option<String> = None;
            let mut subject: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            let mut abstract_: Option<super::PatternAbstractType> = None;
            let mut id: Option<String> = None;
            let mut context: Option<String> = None;
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"flag")
                ) {
                    helper.read_attrib(&mut flag, b"flag", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"see")
                ) {
                    helper.read_attrib(&mut see, b"see", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"fpi")
                ) {
                    helper.read_attrib(&mut fpi, b"fpi", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"space")
                ) {
                    helper.read_attrib(&mut space, b"space", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"role")
                ) {
                    helper.read_attrib(&mut role, b"role", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"subject")
                ) {
                    helper.read_attrib(&mut subject, b"subject", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"abstract")
                ) {
                    helper.read_attrib(&mut abstract_, b"abstract", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"context")
                ) {
                    helper.read_attrib(&mut context, b"context", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                flag: flag,
                icon: icon,
                see: see,
                fpi: fpi,
                lang: lang,
                space: space,
                role: role,
                subject: subject,
                any_attribute: any_attribute,
                abstract_: abstract_,
                id: id,
                context: context,
                content: Vec::new(),
                state__: Box::new(RuleDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: RuleDeserializerState,
        ) -> Result<(), Error> {
            if let RuleDeserializerState::Content__(deserializer) = state {
                self.store_content(deserializer.finish(helper)?)?;
            }
            Ok(())
        }
        fn store_content(&mut self, value: super::RuleContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::RuleContent>,
            fallback: &mut Option<RuleDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = fallback.take().unwrap_or(S::Next__);
                return Ok(ElementHandlerOutput::from_event_end(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *fallback = Some(S::Content__(deserializer));
                    *self.state__ = S::Next__;
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Rule> for Box<RuleDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Rule> {
            helper.init_deserializer_from_start_event(event, RuleDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Rule> {
            use RuleDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Content__(deserializer), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (_, Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(self.finish(helper)?),
                            event: DeserializerEvent::None,
                            allow_any: false,
                        });
                    }
                    (state @ (S::Init__ | S::Next__), event) => {
                        fallback.get_or_insert(state);
                        let output = <super::RuleContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                }
            };
            let event = event.into_break();
            if let Some(fallback) = fallback {
                *self.state__ = fallback;
            }
            let artifact = DeserializerArtifact::Deserializer(self);
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Rule, Error> {
            let state = replace(&mut *self.state__, RuleDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Rule {
                flag: self.flag,
                icon: self.icon,
                see: self.see,
                fpi: self.fpi,
                lang: self.lang,
                space: self.space,
                role: self.role,
                subject: self.subject,
                any_attribute: self.any_attribute,
                abstract_: self.abstract_,
                id: self.id,
                context: self.context,
                content: helper.finish_vec(0usize, None, self.content)?,
            })
        }
    }
    #[derive(Debug)]
    pub struct RuleContentDeserializer {
        state__: Box<RuleContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum RuleContentDeserializerState {
        Init__,
        Any0(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<AnyElement>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
            Option<<AnyElement as WithDeserializer>::Deserializer>,
        ),
        Include(
            Option<super::Include>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
            Option<<super::Include as WithDeserializer>::Deserializer>,
        ),
        Let(
            Option<super::Let>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
            Option<<super::Let as WithDeserializer>::Deserializer>,
        ),
        Assert(
            Option<super::Assert>,
            Option<<super::Assert as WithDeserializer>::Deserializer>,
            Option<<super::Assert as WithDeserializer>::Deserializer>,
        ),
        Report(
            Option<super::Report>,
            Option<<super::Report as WithDeserializer>::Deserializer>,
            Option<<super::Report as WithDeserializer>::Deserializer>,
        ),
        Extends(
            Option<super::Extends>,
            Option<<super::Extends as WithDeserializer>::Deserializer>,
            Option<<super::Extends as WithDeserializer>::Deserializer>,
        ),
        Done__(super::RuleContent),
        Unknown__,
    }
    impl RuleContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"include")
                ) {
                    let output = <super::Include as WithDeserializer>::init(helper, event)?;
                    return self.handle_include(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"let")
                ) {
                    let output = <super::Let as WithDeserializer>::init(helper, event)?;
                    return self.handle_let_(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"assert")
                ) {
                    let output = <super::Assert as WithDeserializer>::init(helper, event)?;
                    return self.handle_assert(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"report")
                ) {
                    let output = <super::Report as WithDeserializer>::init(helper, event)?;
                    return self.handle_report(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"extends")
                ) {
                    let output = <super::Extends as WithDeserializer>::init(helper, event)?;
                    return self.handle_extends(helper, Default::default(), None, output);
                }
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = RuleContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: RuleContentDeserializerState,
        ) -> Result<super::RuleContent, Error> {
            use RuleContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        RuleContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::RuleContent::Any0(
                        helper.finish_element("any48", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        RuleContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::RuleContent::Any1(
                        helper.finish_element("any49", values)?,
                    ))
                }
                S::Include(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        RuleContentDeserializer::store_include(&mut values, value)?;
                    }
                    Ok(super::RuleContent::Include(
                        helper.finish_element("include", values)?,
                    ))
                }
                S::Let(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        RuleContentDeserializer::store_let_(&mut values, value)?;
                    }
                    Ok(super::RuleContent::Let(
                        helper.finish_element("let", values)?,
                    ))
                }
                S::Assert(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        RuleContentDeserializer::store_assert(&mut values, value)?;
                    }
                    Ok(super::RuleContent::Assert(
                        helper.finish_element("assert", values)?,
                    ))
                }
                S::Report(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        RuleContentDeserializer::store_report(&mut values, value)?;
                    }
                    Ok(super::RuleContent::Report(
                        helper.finish_element("report", values)?,
                    ))
                }
                S::Extends(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        RuleContentDeserializer::store_extends(&mut values, value)?;
                    }
                    Ok(super::RuleContent::Extends(
                        helper.finish_element("extends", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any48",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(values: &mut Option<AnyElement>, value: AnyElement) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any49",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_include(
            values: &mut Option<super::Include>,
            value: super::Include,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"include",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_let_(values: &mut Option<super::Let>, value: super::Let) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"let")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_assert(
            values: &mut Option<super::Assert>,
            value: super::Assert,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"assert",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_report(
            values: &mut Option<super::Report>,
            value: super::Report,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"report",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_extends(
            values: &mut Option<super::Extends>,
            value: super::Extends,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"extends",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                RuleContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    RuleContentDeserializer::store_any_0(&mut values, data)?;
                    let data =
                        RuleContentDeserializer::finish_state(helper, S::Any0(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<AnyElement>,
            fallback: Option<<AnyElement as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, AnyElement>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                RuleContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    RuleContentDeserializer::store_any_1(&mut values, data)?;
                    let data =
                        RuleContentDeserializer::finish_state(helper, S::Any1(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_include<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Include>,
            fallback: Option<<super::Include as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Include>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                RuleContentDeserializer::store_include(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    RuleContentDeserializer::store_include(&mut values, data)?;
                    let data = RuleContentDeserializer::finish_state(
                        helper,
                        S::Include(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Include(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_let_<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Let>,
            fallback: Option<<super::Let as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Let>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                RuleContentDeserializer::store_let_(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    RuleContentDeserializer::store_let_(&mut values, data)?;
                    let data =
                        RuleContentDeserializer::finish_state(helper, S::Let(values, None, None))?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Let(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_assert<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Assert>,
            fallback: Option<<super::Assert as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Assert>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                RuleContentDeserializer::store_assert(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    RuleContentDeserializer::store_assert(&mut values, data)?;
                    let data = RuleContentDeserializer::finish_state(
                        helper,
                        S::Assert(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Assert(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_report<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Report>,
            fallback: Option<<super::Report as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Report>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                RuleContentDeserializer::store_report(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    RuleContentDeserializer::store_report(&mut values, data)?;
                    let data = RuleContentDeserializer::finish_state(
                        helper,
                        S::Report(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Report(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_extends<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<super::Extends>,
            fallback: Option<<super::Extends as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, super::Extends>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use RuleContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                RuleContentDeserializer::store_extends(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    RuleContentDeserializer::store_extends(&mut values, data)?;
                    let data = RuleContentDeserializer::finish_state(
                        helper,
                        S::Extends(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Extends(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::RuleContent> for Box<RuleContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RuleContent> {
            let deserializer = Box::new(RuleContentDeserializer {
                state__: Box::new(RuleContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, RuleContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::RuleContent> {
            use RuleContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Include(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Let(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Assert(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Report(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_report(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Extends(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_extends(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                RuleContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <AnyElement as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Include(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"include",
                            false,
                        )?;
                        match self.handle_include(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Let(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"let",
                            true,
                        )?;
                        match self.handle_let_(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Assert(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"assert",
                            true,
                        )?;
                        match self.handle_assert(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Report(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"report",
                            true,
                        )?;
                        match self.handle_report(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Extends(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"extends",
                            false,
                        )?;
                        match self.handle_extends(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::RuleContent, Error> {
            RuleContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct DiagnosticDeserializer {
        id: String,
        icon: Option<String>,
        see: Option<String>,
        fpi: Option<String>,
        lang: Option<String>,
        space: Option<super::Space>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::DiagnosticContent>,
        state__: Box<DiagnosticDeserializerState>,
    }
    #[derive(Debug)]
    enum DiagnosticDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::DiagnosticContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl DiagnosticDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut id: Option<String> = None;
            let mut icon: Option<String> = None;
            let mut see: Option<String> = None;
            let mut fpi: Option<String> = None;
            let mut lang: Option<String> = None;
            let mut space: Option<super::Space> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"see")
                ) {
                    helper.read_attrib(&mut see, b"see", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"fpi")
                ) {
                    helper.read_attrib(&mut fpi, b"fpi", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"space")
                ) {
                    helper.read_attrib(&mut space, b"space", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                id: id.ok_or_else(|| ErrorKind::MissingAttribute("id".into()))?,
                icon: icon,
                see: see,
                fpi: fpi,
                lang: lang,
                space: space,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(DiagnosticDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: DiagnosticDeserializerState,
        ) -> Result<(), Error> {
            use DiagnosticDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::DiagnosticContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<DiagnosticDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::DiagnosticContent>,
            fallback: &mut Option<DiagnosticDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Diagnostic> for Box<DiagnosticDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Diagnostic> {
            helper
                .init_deserializer_from_start_event(event, DiagnosticDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Diagnostic> {
            use DiagnosticDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::DiagnosticContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Diagnostic, Error> {
            let state = replace(&mut *self.state__, DiagnosticDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Diagnostic {
                id: self.id,
                icon: self.icon,
                see: self.see,
                fpi: self.fpi,
                lang: self.lang,
                space: self.space,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct DiagnosticContentDeserializer {
        state__: Box<DiagnosticContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum DiagnosticContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        ValueOf(
            Option<Mixed<super::ValueOf>>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
        ),
        Emph(
            Option<Mixed<super::Emph>>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
        ),
        Dir(
            Option<Mixed<super::Dir>>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
        ),
        Span(
            Option<Mixed<super::Span>>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::DiagnosticContent),
        Unknown__,
    }
    impl DiagnosticContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"value-of")
                ) {
                    let output = <Mixed<super::ValueOf> as WithDeserializer>::init(helper, event)?;
                    return self.handle_value_of(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"emph")
                ) {
                    let output = <Mixed<super::Emph> as WithDeserializer>::init(helper, event)?;
                    return self.handle_emph(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"dir")
                ) {
                    let output = <Mixed<super::Dir> as WithDeserializer>::init(helper, event)?;
                    return self.handle_dir(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"span")
                ) {
                    let output = <Mixed<super::Span> as WithDeserializer>::init(helper, event)?;
                    return self.handle_span(helper, Default::default(), None, output);
                }
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = DiagnosticContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: DiagnosticContentDeserializerState,
        ) -> Result<super::DiagnosticContent, Error> {
            use DiagnosticContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::DiagnosticContent::Any0(
                        helper.finish_element("any16", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::DiagnosticContent::Any1(
                        helper.finish_element("any17", values)?,
                    ))
                }
                S::ValueOf(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticContentDeserializer::store_value_of(&mut values, value)?;
                    }
                    Ok(super::DiagnosticContent::ValueOf(
                        helper.finish_element("value-of", values)?,
                    ))
                }
                S::Emph(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticContentDeserializer::store_emph(&mut values, value)?;
                    }
                    Ok(super::DiagnosticContent::Emph(
                        helper.finish_element("emph", values)?,
                    ))
                }
                S::Dir(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticContentDeserializer::store_dir(&mut values, value)?;
                    }
                    Ok(super::DiagnosticContent::Dir(
                        helper.finish_element("dir", values)?,
                    ))
                }
                S::Span(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        DiagnosticContentDeserializer::store_span(&mut values, value)?;
                    }
                    Ok(super::DiagnosticContent::Span(
                        helper.finish_element("span", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any16",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any17",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_value_of(
            values: &mut Option<Mixed<super::ValueOf>>,
            value: Mixed<super::ValueOf>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"value-of",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_emph(
            values: &mut Option<Mixed<super::Emph>>,
            value: Mixed<super::Emph>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"emph")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_dir(
            values: &mut Option<Mixed<super::Dir>>,
            value: Mixed<super::Dir>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"dir")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_span(
            values: &mut Option<Mixed<super::Span>>,
            value: Mixed<super::Span>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"span")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticContentDeserializer::store_any_0(&mut values, data)?;
                    let data = DiagnosticContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticContentDeserializer::store_any_1(&mut values, data)?;
                    let data = DiagnosticContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_value_of<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::ValueOf>>,
            fallback: Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::ValueOf>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticContentDeserializer::store_value_of(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticContentDeserializer::store_value_of(&mut values, data)?;
                    let data = DiagnosticContentDeserializer::finish_state(
                        helper,
                        S::ValueOf(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ValueOf(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_emph<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Emph>>,
            fallback: Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Emph>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticContentDeserializer::store_emph(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticContentDeserializer::store_emph(&mut values, data)?;
                    let data = DiagnosticContentDeserializer::finish_state(
                        helper,
                        S::Emph(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Emph(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_dir<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Dir>>,
            fallback: Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Dir>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticContentDeserializer::store_dir(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticContentDeserializer::store_dir(&mut values, data)?;
                    let data = DiagnosticContentDeserializer::finish_state(
                        helper,
                        S::Dir(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Dir(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_span<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Span>>,
            fallback: Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Span>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use DiagnosticContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                DiagnosticContentDeserializer::store_span(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    DiagnosticContentDeserializer::store_span(&mut values, data)?;
                    let data = DiagnosticContentDeserializer::finish_state(
                        helper,
                        S::Span(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Span(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::DiagnosticContent> for Box<DiagnosticContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DiagnosticContent> {
            let deserializer = Box::new(DiagnosticContentDeserializer {
                state__: Box::new(DiagnosticContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, DiagnosticContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::DiagnosticContent> {
            use DiagnosticContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ValueOf(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Emph(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Dir(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Span(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                DiagnosticContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ValueOf(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"value-of",
                            false,
                        )?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Emph(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"emph",
                            false,
                        )?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Dir(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"dir",
                            true,
                        )?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Span(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"span",
                            true,
                        )?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::DiagnosticContent, Error> {
            DiagnosticContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct PropertyDeserializer {
        id: String,
        role: Option<String>,
        scheme: Option<String>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::PropertyContent>,
        state__: Box<PropertyDeserializerState>,
    }
    #[derive(Debug)]
    enum PropertyDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::PropertyContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl PropertyDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut id: Option<String> = None;
            let mut role: Option<String> = None;
            let mut scheme: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"role")
                ) {
                    helper.read_attrib(&mut role, b"role", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"scheme")
                ) {
                    helper.read_attrib(&mut scheme, b"scheme", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                id: id.ok_or_else(|| ErrorKind::MissingAttribute("id".into()))?,
                role: role,
                scheme: scheme,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(PropertyDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: PropertyDeserializerState,
        ) -> Result<(), Error> {
            use PropertyDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::PropertyContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<PropertyDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::PropertyContent>,
            fallback: &mut Option<PropertyDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Property> for Box<PropertyDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Property> {
            helper.init_deserializer_from_start_event(event, PropertyDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Property> {
            use PropertyDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::PropertyContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Property, Error> {
            let state = replace(&mut *self.state__, PropertyDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Property {
                id: self.id,
                role: self.role,
                scheme: self.scheme,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct PropertyContentDeserializer {
        state__: Box<PropertyContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum PropertyContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Name(
            Option<Mixed<super::Name>>,
            Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
        ),
        ValueOf(
            Option<Mixed<super::ValueOf>>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
        ),
        Emph(
            Option<Mixed<super::Emph>>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
        ),
        Dir(
            Option<Mixed<super::Dir>>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
        ),
        Span(
            Option<Mixed<super::Span>>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::PropertyContent),
        Unknown__,
    }
    impl PropertyContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"name")
                ) {
                    let output = <Mixed<super::Name> as WithDeserializer>::init(helper, event)?;
                    return self.handle_name(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"value-of")
                ) {
                    let output = <Mixed<super::ValueOf> as WithDeserializer>::init(helper, event)?;
                    return self.handle_value_of(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"emph")
                ) {
                    let output = <Mixed<super::Emph> as WithDeserializer>::init(helper, event)?;
                    return self.handle_emph(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"dir")
                ) {
                    let output = <Mixed<super::Dir> as WithDeserializer>::init(helper, event)?;
                    return self.handle_dir(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"span")
                ) {
                    let output = <Mixed<super::Span> as WithDeserializer>::init(helper, event)?;
                    return self.handle_span(helper, Default::default(), None, output);
                }
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = PropertyContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: PropertyContentDeserializerState,
        ) -> Result<super::PropertyContent, Error> {
            use PropertyContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PropertyContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::PropertyContent::Any0(
                        helper.finish_element("any40", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PropertyContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::PropertyContent::Any1(
                        helper.finish_element("any41", values)?,
                    ))
                }
                S::Name(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PropertyContentDeserializer::store_name(&mut values, value)?;
                    }
                    Ok(super::PropertyContent::Name(
                        helper.finish_element("name", values)?,
                    ))
                }
                S::ValueOf(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PropertyContentDeserializer::store_value_of(&mut values, value)?;
                    }
                    Ok(super::PropertyContent::ValueOf(
                        helper.finish_element("value-of", values)?,
                    ))
                }
                S::Emph(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PropertyContentDeserializer::store_emph(&mut values, value)?;
                    }
                    Ok(super::PropertyContent::Emph(
                        helper.finish_element("emph", values)?,
                    ))
                }
                S::Dir(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PropertyContentDeserializer::store_dir(&mut values, value)?;
                    }
                    Ok(super::PropertyContent::Dir(
                        helper.finish_element("dir", values)?,
                    ))
                }
                S::Span(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        PropertyContentDeserializer::store_span(&mut values, value)?;
                    }
                    Ok(super::PropertyContent::Span(
                        helper.finish_element("span", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any40",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any41",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_name(
            values: &mut Option<Mixed<super::Name>>,
            value: Mixed<super::Name>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"name")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_value_of(
            values: &mut Option<Mixed<super::ValueOf>>,
            value: Mixed<super::ValueOf>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"value-of",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_emph(
            values: &mut Option<Mixed<super::Emph>>,
            value: Mixed<super::Emph>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"emph")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_dir(
            values: &mut Option<Mixed<super::Dir>>,
            value: Mixed<super::Dir>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"dir")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_span(
            values: &mut Option<Mixed<super::Span>>,
            value: Mixed<super::Span>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"span")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PropertyContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PropertyContentDeserializer::store_any_0(&mut values, data)?;
                    let data = PropertyContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PropertyContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PropertyContentDeserializer::store_any_1(&mut values, data)?;
                    let data = PropertyContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_name<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Name>>,
            fallback: Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Name>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PropertyContentDeserializer::store_name(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PropertyContentDeserializer::store_name(&mut values, data)?;
                    let data = PropertyContentDeserializer::finish_state(
                        helper,
                        S::Name(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Name(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_value_of<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::ValueOf>>,
            fallback: Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::ValueOf>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PropertyContentDeserializer::store_value_of(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PropertyContentDeserializer::store_value_of(&mut values, data)?;
                    let data = PropertyContentDeserializer::finish_state(
                        helper,
                        S::ValueOf(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ValueOf(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_emph<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Emph>>,
            fallback: Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Emph>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PropertyContentDeserializer::store_emph(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PropertyContentDeserializer::store_emph(&mut values, data)?;
                    let data = PropertyContentDeserializer::finish_state(
                        helper,
                        S::Emph(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Emph(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_dir<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Dir>>,
            fallback: Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Dir>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PropertyContentDeserializer::store_dir(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PropertyContentDeserializer::store_dir(&mut values, data)?;
                    let data = PropertyContentDeserializer::finish_state(
                        helper,
                        S::Dir(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Dir(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_span<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Span>>,
            fallback: Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Span>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use PropertyContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                PropertyContentDeserializer::store_span(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    PropertyContentDeserializer::store_span(&mut values, data)?;
                    let data = PropertyContentDeserializer::finish_state(
                        helper,
                        S::Span(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Span(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::PropertyContent> for Box<PropertyContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PropertyContent> {
            let deserializer = Box::new(PropertyContentDeserializer {
                state__: Box::new(PropertyContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, PropertyContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::PropertyContent> {
            use PropertyContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Name(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_name(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ValueOf(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Emph(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Dir(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Span(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                PropertyContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Name(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"name",
                            false,
                        )?;
                        match self.handle_name(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ValueOf(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"value-of",
                            false,
                        )?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Emph(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"emph",
                            false,
                        )?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Dir(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"dir",
                            true,
                        )?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Span(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"span",
                            true,
                        )?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::PropertyContent, Error> {
            PropertyContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct AssertDeserializer {
        test: String,
        flag: Option<String>,
        id: Option<String>,
        diagnostics: Option<super::EntitiesType>,
        properties: Option<super::EntitiesType>,
        icon: Option<String>,
        see: Option<String>,
        fpi: Option<String>,
        lang: Option<String>,
        space: Option<super::Space>,
        role: Option<String>,
        subject: Option<String>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::AssertContent>,
        state__: Box<AssertDeserializerState>,
    }
    #[derive(Debug)]
    enum AssertDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::AssertContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl AssertDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut test: Option<String> = None;
            let mut flag: Option<String> = None;
            let mut id: Option<String> = None;
            let mut diagnostics: Option<super::EntitiesType> = None;
            let mut properties: Option<super::EntitiesType> = None;
            let mut icon: Option<String> = None;
            let mut see: Option<String> = None;
            let mut fpi: Option<String> = None;
            let mut lang: Option<String> = None;
            let mut space: Option<super::Space> = None;
            let mut role: Option<String> = None;
            let mut subject: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"test")
                ) {
                    helper.read_attrib(&mut test, b"test", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"flag")
                ) {
                    helper.read_attrib(&mut flag, b"flag", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"diagnostics")
                ) {
                    helper.read_attrib(&mut diagnostics, b"diagnostics", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"properties")
                ) {
                    helper.read_attrib(&mut properties, b"properties", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"see")
                ) {
                    helper.read_attrib(&mut see, b"see", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"fpi")
                ) {
                    helper.read_attrib(&mut fpi, b"fpi", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"space")
                ) {
                    helper.read_attrib(&mut space, b"space", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"role")
                ) {
                    helper.read_attrib(&mut role, b"role", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"subject")
                ) {
                    helper.read_attrib(&mut subject, b"subject", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                test: test.ok_or_else(|| ErrorKind::MissingAttribute("test".into()))?,
                flag: flag,
                id: id,
                diagnostics: diagnostics,
                properties: properties,
                icon: icon,
                see: see,
                fpi: fpi,
                lang: lang,
                space: space,
                role: role,
                subject: subject,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(AssertDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: AssertDeserializerState,
        ) -> Result<(), Error> {
            use AssertDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::AssertContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<AssertDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::AssertContent>,
            fallback: &mut Option<AssertDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Assert> for Box<AssertDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Assert> {
            helper.init_deserializer_from_start_event(event, AssertDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Assert> {
            use AssertDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::AssertContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Assert, Error> {
            let state = replace(&mut *self.state__, AssertDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Assert {
                test: self.test,
                flag: self.flag,
                id: self.id,
                diagnostics: self.diagnostics,
                properties: self.properties,
                icon: self.icon,
                see: self.see,
                fpi: self.fpi,
                lang: self.lang,
                space: self.space,
                role: self.role,
                subject: self.subject,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct AssertContentDeserializer {
        state__: Box<AssertContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum AssertContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Name(
            Option<Mixed<super::Name>>,
            Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
        ),
        ValueOf(
            Option<Mixed<super::ValueOf>>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
        ),
        Emph(
            Option<Mixed<super::Emph>>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
        ),
        Dir(
            Option<Mixed<super::Dir>>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
        ),
        Span(
            Option<Mixed<super::Span>>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::AssertContent),
        Unknown__,
    }
    impl AssertContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"name")
                ) {
                    let output = <Mixed<super::Name> as WithDeserializer>::init(helper, event)?;
                    return self.handle_name(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"value-of")
                ) {
                    let output = <Mixed<super::ValueOf> as WithDeserializer>::init(helper, event)?;
                    return self.handle_value_of(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"emph")
                ) {
                    let output = <Mixed<super::Emph> as WithDeserializer>::init(helper, event)?;
                    return self.handle_emph(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"dir")
                ) {
                    let output = <Mixed<super::Dir> as WithDeserializer>::init(helper, event)?;
                    return self.handle_dir(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"span")
                ) {
                    let output = <Mixed<super::Span> as WithDeserializer>::init(helper, event)?;
                    return self.handle_span(helper, Default::default(), None, output);
                }
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = AssertContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: AssertContentDeserializerState,
        ) -> Result<super::AssertContent, Error> {
            use AssertContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        AssertContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::AssertContent::Any0(
                        helper.finish_element("any12", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        AssertContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::AssertContent::Any1(
                        helper.finish_element("any13", values)?,
                    ))
                }
                S::Name(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        AssertContentDeserializer::store_name(&mut values, value)?;
                    }
                    Ok(super::AssertContent::Name(
                        helper.finish_element("name", values)?,
                    ))
                }
                S::ValueOf(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        AssertContentDeserializer::store_value_of(&mut values, value)?;
                    }
                    Ok(super::AssertContent::ValueOf(
                        helper.finish_element("value-of", values)?,
                    ))
                }
                S::Emph(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        AssertContentDeserializer::store_emph(&mut values, value)?;
                    }
                    Ok(super::AssertContent::Emph(
                        helper.finish_element("emph", values)?,
                    ))
                }
                S::Dir(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        AssertContentDeserializer::store_dir(&mut values, value)?;
                    }
                    Ok(super::AssertContent::Dir(
                        helper.finish_element("dir", values)?,
                    ))
                }
                S::Span(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        AssertContentDeserializer::store_span(&mut values, value)?;
                    }
                    Ok(super::AssertContent::Span(
                        helper.finish_element("span", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any12",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any13",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_name(
            values: &mut Option<Mixed<super::Name>>,
            value: Mixed<super::Name>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"name")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_value_of(
            values: &mut Option<Mixed<super::ValueOf>>,
            value: Mixed<super::ValueOf>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"value-of",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_emph(
            values: &mut Option<Mixed<super::Emph>>,
            value: Mixed<super::Emph>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"emph")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_dir(
            values: &mut Option<Mixed<super::Dir>>,
            value: Mixed<super::Dir>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"dir")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_span(
            values: &mut Option<Mixed<super::Span>>,
            value: Mixed<super::Span>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"span")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                AssertContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    AssertContentDeserializer::store_any_0(&mut values, data)?;
                    let data = AssertContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                AssertContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    AssertContentDeserializer::store_any_1(&mut values, data)?;
                    let data = AssertContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_name<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Name>>,
            fallback: Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Name>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                AssertContentDeserializer::store_name(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    AssertContentDeserializer::store_name(&mut values, data)?;
                    let data = AssertContentDeserializer::finish_state(
                        helper,
                        S::Name(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Name(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_value_of<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::ValueOf>>,
            fallback: Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::ValueOf>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                AssertContentDeserializer::store_value_of(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    AssertContentDeserializer::store_value_of(&mut values, data)?;
                    let data = AssertContentDeserializer::finish_state(
                        helper,
                        S::ValueOf(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ValueOf(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_emph<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Emph>>,
            fallback: Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Emph>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                AssertContentDeserializer::store_emph(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    AssertContentDeserializer::store_emph(&mut values, data)?;
                    let data = AssertContentDeserializer::finish_state(
                        helper,
                        S::Emph(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Emph(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_dir<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Dir>>,
            fallback: Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Dir>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                AssertContentDeserializer::store_dir(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    AssertContentDeserializer::store_dir(&mut values, data)?;
                    let data = AssertContentDeserializer::finish_state(
                        helper,
                        S::Dir(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Dir(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_span<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Span>>,
            fallback: Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Span>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use AssertContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                AssertContentDeserializer::store_span(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    AssertContentDeserializer::store_span(&mut values, data)?;
                    let data = AssertContentDeserializer::finish_state(
                        helper,
                        S::Span(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Span(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::AssertContent> for Box<AssertContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AssertContent> {
            let deserializer = Box::new(AssertContentDeserializer {
                state__: Box::new(AssertContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, AssertContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::AssertContent> {
            use AssertContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Name(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_name(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ValueOf(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Emph(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Dir(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Span(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                AssertContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Name(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"name",
                            false,
                        )?;
                        match self.handle_name(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ValueOf(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"value-of",
                            false,
                        )?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Emph(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"emph",
                            false,
                        )?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Dir(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"dir",
                            true,
                        )?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Span(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"span",
                            true,
                        )?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::AssertContent, Error> {
            AssertContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ReportDeserializer {
        test: String,
        flag: Option<String>,
        id: Option<String>,
        diagnostics: Option<super::EntitiesType>,
        properties: Option<super::EntitiesType>,
        icon: Option<String>,
        see: Option<String>,
        fpi: Option<String>,
        lang: Option<String>,
        space: Option<super::Space>,
        role: Option<String>,
        subject: Option<String>,
        any_attribute: AnyAttributes,
        text_before: Option<Text>,
        content: Vec<super::ReportContent>,
        state__: Box<ReportDeserializerState>,
    }
    #[derive(Debug)]
    enum ReportDeserializerState {
        Init__,
        TextBefore(Option<<Text as WithDeserializer>::Deserializer>),
        Content(Option<<super::ReportContent as WithDeserializer>::Deserializer>),
        Done__,
        Unknown__,
    }
    impl ReportDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut test: Option<String> = None;
            let mut flag: Option<String> = None;
            let mut id: Option<String> = None;
            let mut diagnostics: Option<super::EntitiesType> = None;
            let mut properties: Option<super::EntitiesType> = None;
            let mut icon: Option<String> = None;
            let mut see: Option<String> = None;
            let mut fpi: Option<String> = None;
            let mut lang: Option<String> = None;
            let mut space: Option<super::Space> = None;
            let mut role: Option<String> = None;
            let mut subject: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"test")
                ) {
                    helper.read_attrib(&mut test, b"test", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"flag")
                ) {
                    helper.read_attrib(&mut flag, b"flag", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"id")
                ) {
                    helper.read_attrib(&mut id, b"id", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"diagnostics")
                ) {
                    helper.read_attrib(&mut diagnostics, b"diagnostics", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"properties")
                ) {
                    helper.read_attrib(&mut properties, b"properties", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"icon")
                ) {
                    helper.read_attrib(&mut icon, b"icon", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"see")
                ) {
                    helper.read_attrib(&mut see, b"see", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"fpi")
                ) {
                    helper.read_attrib(&mut fpi, b"fpi", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"lang")
                ) {
                    helper.read_attrib(&mut lang, b"lang", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_XML),
                    Some(b"space")
                ) {
                    helper.read_attrib(&mut space, b"space", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"role")
                ) {
                    helper.read_attrib(&mut role, b"role", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"subject")
                ) {
                    helper.read_attrib(&mut subject, b"subject", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                test: test.ok_or_else(|| ErrorKind::MissingAttribute("test".into()))?,
                flag: flag,
                id: id,
                diagnostics: diagnostics,
                properties: properties,
                icon: icon,
                see: see,
                fpi: fpi,
                lang: lang,
                space: space,
                role: role,
                subject: subject,
                any_attribute: any_attribute,
                text_before: None,
                content: Vec::new(),
                state__: Box::new(ReportDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ReportDeserializerState,
        ) -> Result<(), Error> {
            use ReportDeserializerState as S;
            match state {
                S::TextBefore(Some(deserializer)) => {
                    self.store_text_before(deserializer.finish(helper)?)?
                }
                S::Content(Some(deserializer)) => {
                    self.store_content(deserializer.finish(helper)?)?
                }
                _ => (),
            }
            Ok(())
        }
        fn store_text_before(&mut self, value: Text) -> Result<(), Error> {
            if self.text_before.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"text_before",
                )))?;
            }
            self.text_before = Some(value);
            Ok(())
        }
        fn store_content(&mut self, value: super::ReportContent) -> Result<(), Error> {
            self.content.push(value);
            Ok(())
        }
        fn handle_text_before<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, Text>,
            fallback: &mut Option<ReportDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Content(None);
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_text_before(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::TextBefore(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
        fn handle_content<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            output: DeserializerOutput<'de, super::ReportContent>,
            fallback: &mut Option<ReportDeserializerState>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                *self.state__ = S::Done__;
                return Ok(ElementHandlerOutput::from_event(event, allow_any));
            }
            if let Some(fallback) = fallback.take() {
                self.finish_state(helper, fallback)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    self.store_content(data)?;
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    fallback.get_or_insert(S::Content(Some(deserializer)));
                    *self.state__ = S::Content(None);
                    Ok(ElementHandlerOutput::from_event(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::Report> for Box<ReportDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Report> {
            helper.init_deserializer_from_start_event(event, ReportDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Report> {
            use ReportDeserializerState as S;
            let mut event = event;
            let mut fallback = None;
            let mut allow_any_element = false;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::TextBefore(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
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
                        *self.state__ = S::TextBefore(None);
                        event
                    }
                    (S::TextBefore(None), event) => {
                        let output = <Text as WithDeserializer>::init(helper, event)?;
                        match self.handle_text_before(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Content(None), event @ (Event::Start(_) | Event::Empty(_))) => {
                        let output =
                            <super::ReportContent as WithDeserializer>::init(helper, event)?;
                        match self.handle_content(helper, output, &mut fallback)? {
                            ElementHandlerOutput::Continue { event, allow_any } => {
                                allow_any_element = allow_any_element || allow_any;
                                event
                            }
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                        }
                    }
                    (S::Done__, event) => {
                        *self.state__ = S::Done__;
                        break (DeserializerEvent::Continue(event), allow_any_element);
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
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
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Report, Error> {
            let state = replace(&mut *self.state__, ReportDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Report {
                test: self.test,
                flag: self.flag,
                id: self.id,
                diagnostics: self.diagnostics,
                properties: self.properties,
                icon: self.icon,
                see: self.see,
                fpi: self.fpi,
                lang: self.lang,
                space: self.space,
                role: self.role,
                subject: self.subject,
                any_attribute: self.any_attribute,
                text_before: self.text_before,
                content: self.content,
            })
        }
    }
    #[derive(Debug)]
    pub struct ReportContentDeserializer {
        state__: Box<ReportContentDeserializerState>,
    }
    #[derive(Debug)]
    pub enum ReportContentDeserializerState {
        Init__,
        Any0(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Any1(
            Option<Mixed<AnyElement>>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
        ),
        Name(
            Option<Mixed<super::Name>>,
            Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
        ),
        ValueOf(
            Option<Mixed<super::ValueOf>>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
        ),
        Emph(
            Option<Mixed<super::Emph>>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
        ),
        Dir(
            Option<Mixed<super::Dir>>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
        ),
        Span(
            Option<Mixed<super::Span>>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
        ),
        Done__(super::ReportContent),
        Unknown__,
    }
    impl ReportContentDeserializer {
        fn find_suitable<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            let mut event = event;
            if let Event::Start(x) | Event::Empty(x) = &event {
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"name")
                ) {
                    let output = <Mixed<super::Name> as WithDeserializer>::init(helper, event)?;
                    return self.handle_name(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"value-of")
                ) {
                    let output = <Mixed<super::ValueOf> as WithDeserializer>::init(helper, event)?;
                    return self.handle_value_of(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"emph")
                ) {
                    let output = <Mixed<super::Emph> as WithDeserializer>::init(helper, event)?;
                    return self.handle_emph(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"dir")
                ) {
                    let output = <Mixed<super::Dir> as WithDeserializer>::init(helper, event)?;
                    return self.handle_dir(helper, Default::default(), None, output);
                }
                if matches!(
                    helper.resolve_element_local_name(x.name(), &super::NS_SCH),
                    Some(b"span")
                ) {
                    let output = <Mixed<super::Span> as WithDeserializer>::init(helper, event)?;
                    return self.handle_span(helper, Default::default(), None, output);
                }
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_0(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
                event = {
                    let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                    match self.handle_any_1(helper, Default::default(), None, output)? {
                        ElementHandlerOutput::Continue { event, .. } => event,
                        output => {
                            return Ok(output);
                        }
                    }
                };
            }
            *self.state__ = ReportContentDeserializerState::Init__;
            Ok(ElementHandlerOutput::return_to_parent(event, false))
        }
        fn finish_state(
            helper: &mut DeserializeHelper,
            state: ReportContentDeserializerState,
        ) -> Result<super::ReportContent, Error> {
            use ReportContentDeserializerState as S;
            match state {
                S::Init__ => Err(ErrorKind::MissingContent.into()),
                S::Any0(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ReportContentDeserializer::store_any_0(&mut values, value)?;
                    }
                    Ok(super::ReportContent::Any0(
                        helper.finish_element("any44", values)?,
                    ))
                }
                S::Any1(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ReportContentDeserializer::store_any_1(&mut values, value)?;
                    }
                    Ok(super::ReportContent::Any1(
                        helper.finish_element("any45", values)?,
                    ))
                }
                S::Name(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ReportContentDeserializer::store_name(&mut values, value)?;
                    }
                    Ok(super::ReportContent::Name(
                        helper.finish_element("name", values)?,
                    ))
                }
                S::ValueOf(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ReportContentDeserializer::store_value_of(&mut values, value)?;
                    }
                    Ok(super::ReportContent::ValueOf(
                        helper.finish_element("value-of", values)?,
                    ))
                }
                S::Emph(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ReportContentDeserializer::store_emph(&mut values, value)?;
                    }
                    Ok(super::ReportContent::Emph(
                        helper.finish_element("emph", values)?,
                    ))
                }
                S::Dir(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ReportContentDeserializer::store_dir(&mut values, value)?;
                    }
                    Ok(super::ReportContent::Dir(
                        helper.finish_element("dir", values)?,
                    ))
                }
                S::Span(mut values, None, deserializer) => {
                    if let Some(deserializer) = deserializer {
                        let value = deserializer.finish(helper)?;
                        ReportContentDeserializer::store_span(&mut values, value)?;
                    }
                    Ok(super::ReportContent::Span(
                        helper.finish_element("span", values)?,
                    ))
                }
                S::Done__(data) => Ok(data),
                _ => unreachable!(),
            }
        }
        fn store_any_0(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any44",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_any_1(
            values: &mut Option<Mixed<AnyElement>>,
            value: Mixed<AnyElement>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"any45",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_name(
            values: &mut Option<Mixed<super::Name>>,
            value: Mixed<super::Name>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"name")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_value_of(
            values: &mut Option<Mixed<super::ValueOf>>,
            value: Mixed<super::ValueOf>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(
                    b"value-of",
                )))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_emph(
            values: &mut Option<Mixed<super::Emph>>,
            value: Mixed<super::Emph>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"emph")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_dir(
            values: &mut Option<Mixed<super::Dir>>,
            value: Mixed<super::Dir>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"dir")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn store_span(
            values: &mut Option<Mixed<super::Span>>,
            value: Mixed<super::Span>,
        ) -> Result<(), Error> {
            if values.is_some() {
                Err(ErrorKind::DuplicateElement(RawByteStr::from_slice(b"span")))?;
            }
            *values = Some(value);
            Ok(())
        }
        fn handle_any_0<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ReportContentDeserializer::store_any_0(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ReportContentDeserializer::store_any_0(&mut values, data)?;
                    let data = ReportContentDeserializer::finish_state(
                        helper,
                        S::Any0(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any0(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_any_1<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<AnyElement>>,
            fallback: Option<<Mixed<AnyElement> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<AnyElement>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ReportContentDeserializer::store_any_1(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ReportContentDeserializer::store_any_1(&mut values, data)?;
                    let data = ReportContentDeserializer::finish_state(
                        helper,
                        S::Any1(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Any1(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_name<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Name>>,
            fallback: Option<<Mixed<super::Name> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Name>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ReportContentDeserializer::store_name(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ReportContentDeserializer::store_name(&mut values, data)?;
                    let data = ReportContentDeserializer::finish_state(
                        helper,
                        S::Name(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Name(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_value_of<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::ValueOf>>,
            fallback: Option<<Mixed<super::ValueOf> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::ValueOf>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ReportContentDeserializer::store_value_of(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ReportContentDeserializer::store_value_of(&mut values, data)?;
                    let data = ReportContentDeserializer::finish_state(
                        helper,
                        S::ValueOf(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::ValueOf(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_emph<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Emph>>,
            fallback: Option<<Mixed<super::Emph> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Emph>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ReportContentDeserializer::store_emph(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ReportContentDeserializer::store_emph(&mut values, data)?;
                    let data = ReportContentDeserializer::finish_state(
                        helper,
                        S::Emph(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Emph(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_dir<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Dir>>,
            fallback: Option<<Mixed<super::Dir> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Dir>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ReportContentDeserializer::store_dir(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ReportContentDeserializer::store_dir(&mut values, data)?;
                    let data = ReportContentDeserializer::finish_state(
                        helper,
                        S::Dir(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Dir(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
        fn handle_span<'de>(
            &mut self,
            helper: &mut DeserializeHelper,
            mut values: Option<Mixed<super::Span>>,
            fallback: Option<<Mixed<super::Span> as WithDeserializer>::Deserializer>,
            output: DeserializerOutput<'de, Mixed<super::Span>>,
        ) -> Result<ElementHandlerOutput<'de>, Error> {
            use ReportContentDeserializerState as S;
            let DeserializerOutput {
                artifact,
                event,
                allow_any,
            } = output;
            if artifact.is_none() {
                return Ok(ElementHandlerOutput::return_to_root(event, allow_any));
            }
            if let Some(deserializer) = fallback {
                let data = deserializer.finish(helper)?;
                ReportContentDeserializer::store_span(&mut values, data)?;
            }
            match artifact {
                DeserializerArtifact::None => unreachable!(),
                DeserializerArtifact::Data(data) => {
                    ReportContentDeserializer::store_span(&mut values, data)?;
                    let data = ReportContentDeserializer::finish_state(
                        helper,
                        S::Span(values, None, None),
                    )?;
                    *self.state__ = S::Done__(data);
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
                DeserializerArtifact::Deserializer(deserializer) => {
                    *self.state__ = S::Span(values, None, Some(deserializer));
                    Ok(ElementHandlerOutput::break_(event, allow_any))
                }
            }
        }
    }
    impl<'de> Deserializer<'de, super::ReportContent> for Box<ReportContentDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ReportContent> {
            let deserializer = Box::new(ReportContentDeserializer {
                state__: Box::new(ReportContentDeserializerState::Init__),
            });
            let mut output = deserializer.next(helper, event)?;
            output.artifact = match output.artifact {
                DeserializerArtifact::Deserializer(x)
                    if matches!(&*x.state__, ReportContentDeserializerState::Init__) =>
                {
                    DeserializerArtifact::None
                }
                artifact => artifact,
            };
            Ok(output)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ReportContent> {
            use ReportContentDeserializerState as S;
            let mut event = event;
            let (event, allow_any) = loop {
                let state = replace(&mut *self.state__, S::Unknown__);
                event = match (state, event) {
                    (S::Unknown__, _) => unreachable!(),
                    (S::Any0(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Any1(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Name(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_name(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::ValueOf(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Emph(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Dir(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (S::Span(values, fallback, Some(deserializer)), event) => {
                        let output = deserializer.next(helper, event)?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state, event @ Event::End(_)) => {
                        return Ok(DeserializerOutput {
                            artifact: DeserializerArtifact::Data(
                                ReportContentDeserializer::finish_state(helper, state)?,
                            ),
                            event: DeserializerEvent::Continue(event),
                            allow_any: false,
                        });
                    }
                    (state, Event::Text(_) | Event::CData(_)) => {
                        *self.state__ = state;
                        break (DeserializerEvent::None, false);
                    }
                    (S::Init__, event) => match self.find_suitable(helper, event)? {
                        ElementHandlerOutput::Break { event, allow_any } => {
                            break (event, allow_any)
                        }
                        ElementHandlerOutput::Continue { event, .. } => event,
                    },
                    (
                        S::Any0(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_0(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Any1(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = <Mixed<AnyElement> as WithDeserializer>::init(helper, event)?;
                        match self.handle_any_1(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Name(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"name",
                            false,
                        )?;
                        match self.handle_name(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::ValueOf(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"value-of",
                            false,
                        )?;
                        match self.handle_value_of(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Emph(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"emph",
                            false,
                        )?;
                        match self.handle_emph(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Dir(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"dir",
                            true,
                        )?;
                        match self.handle_dir(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (
                        S::Span(values, fallback, None),
                        event @ (Event::Start(_) | Event::Empty(_)),
                    ) => {
                        let output = helper.init_start_tag_deserializer(
                            event,
                            Some(&super::NS_SCH),
                            b"span",
                            true,
                        )?;
                        match self.handle_span(helper, values, fallback, output)? {
                            ElementHandlerOutput::Break { event, allow_any } => {
                                break (event, allow_any)
                            }
                            ElementHandlerOutput::Continue { event, .. } => event,
                        }
                    }
                    (state @ S::Done__(_), event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                    (state, event) => {
                        *self.state__ = state;
                        break (DeserializerEvent::Continue(event), false);
                    }
                }
            };
            let artifact = if matches!(&*self.state__, S::Done__(_)) {
                DeserializerArtifact::Data(self.finish(helper)?)
            } else {
                DeserializerArtifact::Deserializer(self)
            };
            Ok(DeserializerOutput {
                artifact,
                event,
                allow_any,
            })
        }
        fn finish(self, helper: &mut DeserializeHelper) -> Result<super::ReportContent, Error> {
            ReportContentDeserializer::finish_state(helper, *self.state__)
        }
    }
    #[derive(Debug)]
    pub struct ExtendsDeserializer {
        rule: Option<String>,
        href: Option<String>,
        any_attribute: AnyAttributes,
        state__: Box<ExtendsDeserializerState>,
    }
    #[derive(Debug)]
    enum ExtendsDeserializerState {
        Init__,
        Unknown__,
    }
    impl ExtendsDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut rule: Option<String> = None;
            let mut href: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"rule")
                ) {
                    helper.read_attrib(&mut rule, b"rule", &attrib.value)?;
                } else if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"href")
                ) {
                    helper.read_attrib(&mut href, b"href", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                rule: rule,
                href: href,
                any_attribute: any_attribute,
                state__: Box::new(ExtendsDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ExtendsDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::Extends> for Box<ExtendsDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Extends> {
            helper.init_deserializer_from_start_event(event, ExtendsDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Extends> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Extends, Error> {
            let state = replace(&mut *self.state__, ExtendsDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Extends {
                rule: self.rule,
                href: self.href,
                any_attribute: self.any_attribute,
            })
        }
    }
    #[derive(Debug)]
    pub struct ValueOfDeserializer {
        select: String,
        any_attribute: AnyAttributes,
        state__: Box<ValueOfDeserializerState>,
    }
    #[derive(Debug)]
    enum ValueOfDeserializerState {
        Init__,
        Unknown__,
    }
    impl ValueOfDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut select: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"select")
                ) {
                    helper.read_attrib(&mut select, b"select", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                select: select.ok_or_else(|| ErrorKind::MissingAttribute("select".into()))?,
                any_attribute: any_attribute,
                state__: Box::new(ValueOfDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: ValueOfDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::ValueOf> for Box<ValueOfDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ValueOf> {
            helper.init_deserializer_from_start_event(event, ValueOfDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::ValueOf> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::ValueOf, Error> {
            let state = replace(&mut *self.state__, ValueOfDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::ValueOf {
                select: self.select,
                any_attribute: self.any_attribute,
            })
        }
    }
    #[derive(Debug)]
    pub struct NameDeserializer {
        path: Option<String>,
        any_attribute: AnyAttributes,
        state__: Box<NameDeserializerState>,
    }
    #[derive(Debug)]
    enum NameDeserializerState {
        Init__,
        Unknown__,
    }
    impl NameDeserializer {
        fn from_bytes_start(
            helper: &mut DeserializeHelper,
            bytes_start: &BytesStart<'_>,
        ) -> Result<Box<Self>, Error> {
            let mut path: Option<String> = None;
            let mut any_attribute = AnyAttributes::default();
            for attrib in helper.filter_xmlns_attributes(bytes_start) {
                let attrib = attrib?;
                if matches!(
                    helper.resolve_attrib_local_name(attrib.key, &super::NS_SCH),
                    Some(b"path")
                ) {
                    helper.read_attrib(&mut path, b"path", &attrib.value)?;
                } else {
                    any_attribute.push(attrib)?;
                }
            }
            Ok(Box::new(Self {
                path: path,
                any_attribute: any_attribute,
                state__: Box::new(NameDeserializerState::Init__),
            }))
        }
        fn finish_state(
            &mut self,
            helper: &mut DeserializeHelper,
            state: NameDeserializerState,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
    impl<'de> Deserializer<'de, super::Name> for Box<NameDeserializer> {
        fn init(
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Name> {
            helper.init_deserializer_from_start_event(event, NameDeserializer::from_bytes_start)
        }
        fn next(
            mut self,
            helper: &mut DeserializeHelper,
            event: Event<'de>,
        ) -> DeserializerResult<'de, super::Name> {
            if let Event::End(_) = &event {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Data(self.finish(helper)?),
                    event: DeserializerEvent::None,
                    allow_any: false,
                })
            } else {
                Ok(DeserializerOutput {
                    artifact: DeserializerArtifact::Deserializer(self),
                    event: DeserializerEvent::Break(event),
                    allow_any: false,
                })
            }
        }
        fn finish(mut self, helper: &mut DeserializeHelper) -> Result<super::Name, Error> {
            let state = replace(&mut *self.state__, NameDeserializerState::Unknown__);
            self.finish_state(helper, state)?;
            Ok(super::Name {
                path: self.path,
                any_attribute: self.any_attribute,
            })
        }
    }
}
