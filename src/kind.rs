/*!
The [`Kind`] type.
*/

use core::{fmt, str::FromStr};

use emit_core::{
    event::ToEvent,
    filter::Filter,
    props::Props,
    value::{FromValue, ToValue, Value},
    well_known::{EVENT_KIND_METRIC, EVENT_KIND_SPAN, KEY_EVT_KIND},
};

/**
A kind of specialized diagnostic event.

If a [`crate::Event`] has a kind associated with it, it can be pulled from its props:

```
# use emit::{Event, Props};
# fn with_event(evt: impl emit::event::ToEvent) {
# let evt = evt.to_event();
match evt.props().pull::<emit::Kind, _>(emit::well_known::KEY_EVT_KIND) {
    Some(emit::Kind::Span) => {
        // The event is a span
    }
    Some(emit::Kind::Metric) => {
        // The event is a metric
    }
    Some(_) => {
        // The event is an unknown kind
    }
    None => {
        // The event doesn't have a specific kind
    }
}
# }
```
*/
#[non_exhaustive]
#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Kind {
    /**
    The event is a span in a distributed trace.

    This variant is equal to [`EVENT_KIND_SPAN`]. See the [`mod@crate::span`] module for details.
    */
    Span,
    /**
    The event is a metric sample.

    This variant is equal to [`EVENT_KIND_METRIC`]. See the [`mod@crate::metric`] module for details.
    */
    Metric,
}

impl Kind {
    /**
    Try parse a kind from a formatted representation.
    */
    pub fn try_from_str(s: &str) -> Result<Self, ParseKindError> {
        s.parse()
    }

    /**
    Get the value of the kind as a string.
    */
    pub fn as_str(&self) -> &'static str {
        match self {
            Kind::Span => EVENT_KIND_SPAN,
            Kind::Metric => EVENT_KIND_METRIC,
        }
    }
}

impl fmt::Debug for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\"{}\"", self)
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(feature = "sval")]
impl sval::Value for Kind {
    fn stream<'sval, S: sval::Stream<'sval> + ?Sized>(&'sval self, stream: &mut S) -> sval::Result {
        stream.value(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Kind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_str().serialize(serializer)
    }
}

impl ToValue for Kind {
    fn to_value(&self) -> Value<'_> {
        Value::capture_display(self)
    }
}

impl<'v> FromValue<'v> for Kind {
    fn from_value(value: Value<'v>) -> Option<Self> {
        value
            .downcast_ref::<Kind>()
            .copied()
            .or_else(|| value.parse())
    }
}

impl FromStr for Kind {
    type Err = ParseKindError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        if s.eq_ignore_ascii_case(EVENT_KIND_SPAN) {
            return Ok(Kind::Span);
        }

        if s.eq_ignore_ascii_case(EVENT_KIND_METRIC) {
            return Ok(Kind::Metric);
        }

        Err(ParseKindError {})
    }
}

/**
An error attempting to parse a [`Kind`] from text.
*/
#[derive(Debug)]
pub struct ParseKindError {}

impl fmt::Display for ParseKindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the input was not a valid kind")
    }
}

impl core::error::Error for ParseKindError {}

/**
A [`Filter`] that matches events with a specific [`Kind`].

The kind to match is pulled from the [`KEY_EVT_KIND`] well-known property. Events that don't carry any kind are not matched.
*/
#[derive(Debug)]
pub struct KindFilter(Kind);

impl KindFilter {
    /**
    Create a filter that only matches events carrying the same kind.
    */
    pub fn new(kind: Kind) -> Self {
        KindFilter(kind)
    }
}

/**
Only match events that are spans in a distributed trace.

Events that match must carry a [`Kind::Span`].
*/
pub fn is_span_filter() -> KindFilter {
    KindFilter::new(Kind::Span)
}

/**
Test whether an event is a span in a distributed trace.
*/
pub fn is_span(evt: impl ToEvent) -> bool {
    is_span_filter().matches(evt)
}

/**
Only match events that are metric samples.

Events that match must carry a [`Kind::Metric`].
*/
pub fn is_metric_filter() -> KindFilter {
    KindFilter::new(Kind::Metric)
}

/**
Test whether an event is a metric sample.
*/
pub fn is_metric(evt: impl ToEvent) -> bool {
    is_metric_filter().matches(evt)
}

impl Filter for KindFilter {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        evt.to_event().props().pull::<Kind, _>(KEY_EVT_KIND) == Some(self.0)
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        let kind = evt.to_event().props().pull::<Kind, _>(KEY_EVT_KIND)?;

        Some(kind == self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        for (case, expected) in [
            ("span", Ok::<Kind, ParseKindError>(Kind::Span)),
            ("metric", Ok(Kind::Metric)),
            ("spanx", Err(ParseKindError {})),
            ("sp", Err(ParseKindError {})),
            ("met", Err(ParseKindError {})),
            ("", Err(ParseKindError {})),
            ("span span", Err(ParseKindError {})),
        ] {
            match expected {
                Ok(expected) => {
                    assert_eq!(expected, Kind::from_str(case).unwrap());
                    assert_eq!(expected, Kind::from_str(&case.to_uppercase()).unwrap());
                    assert_eq!(expected, Kind::from_str(&format!(" {case} ")).unwrap());
                }
                Err(expected) => assert_eq!(
                    expected.to_string(),
                    Kind::from_str(case).unwrap_err().to_string()
                ),
            }
        }
    }

    #[test]
    fn roundtrip() {
        for case in [Kind::Span, Kind::Metric] {
            assert_eq!(case, Kind::from_str(&case.to_string()).unwrap());
        }
    }

    #[test]
    fn to_from_value() {
        for case in [Kind::Span, Kind::Metric] {
            let value = case.to_value();

            assert_eq!(case, value.cast::<Kind>().unwrap());

            let formatted = case.to_string();
            let value = Value::from(&*formatted);

            assert_eq!(case, value.cast::<Kind>().unwrap());
        }
    }

    #[test]
    fn kind_filter() {
        let filter = KindFilter::new(Kind::Span);

        assert!(filter.matches(crate::Event::new(
            crate::Path::new_raw("test"),
            crate::Template::literal("test"),
            crate::Empty,
            (KEY_EVT_KIND, EVENT_KIND_SPAN),
        )));

        assert!(!filter.matches(crate::Event::new(
            crate::Path::new_raw("test"),
            crate::Template::literal("test"),
            crate::Empty,
            (KEY_EVT_KIND, EVENT_KIND_METRIC),
        )));

        assert!(!filter.matches(crate::Event::new(
            crate::Path::new_raw("test"),
            crate::Template::literal("test"),
            crate::Empty,
            crate::Empty,
        )));
    }

    #[test]
    fn kind_pre_filter() {
        todo!()
    }

    #[cfg(feature = "sval")]
    #[test]
    fn kind_stream() {
        sval_test::assert_tokens(
            &Kind::Span,
            &[
                sval_test::Token::TextBegin(Some(4)),
                sval_test::Token::TextFragment("span"),
                sval_test::Token::TextEnd,
            ],
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn kind_serialize() {
        serde_test::assert_ser_tokens(&Kind::Span, &[serde_test::Token::Str("span")]);
    }
}
