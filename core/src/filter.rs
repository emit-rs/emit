/*!
The [`Filter`] type.

Filters reduce the burden of diagnostics by limiting the volume of data generated. A typical filter will only match events with a certain level or higher, or it may exclude all events for a particularly noisy module.
*/

use crate::{
    and::And,
    empty::Empty,
    event::{Event, ToEvent},
    or::Or,
    props::ErasedProps,
};

/**
A filter over [`Event`]s.

Filters can be evaluated with a call to [`Filter::matches`].
*/
pub trait Filter {
    /**
    Evaluate an event against the filter.

    If this method return `true` then the event has passed the filter. If this method returns `false` then the event has failed the filter.
    */
    fn matches<E: ToEvent>(&self, evt: E) -> bool;

    /**
    Evaluate a smaller version of an event against a cheaper partial version of the filter.

    The `evt` given to `pre_matches` must carry the same template and module as one later passed to `matches`, but may have no extent and no or fewer properties.

    If `pre_matches` returns `Some`, it must be consistent with what `matches` would return when evaluated against the full event.
    That means, if `pre_matches` returns `Some(false)`, `matches` will never return `true`, and if `pre_matches` returns `Some(true)`, `matches` doesn't need to be re-called with the full event.
    If `pre_matches` returns `None`, then `matches` needs to be called with the full event to evaluate the filter.

    Implementors of `Filter` are encouraged to implement `pre_matches` when possible.
    */
    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        let _ = evt;

        None
    }

    /**
    `self && other`.

    If `self` evaluates to `true` then `other` will be evaluated.
    */
    fn and_when<U>(self, other: U) -> And<Self, U>
    where
        Self: Sized,
    {
        And::new(self, other)
    }

    /**
    `self || other`.

    If `self` evaluates to `false` then `other` will be evaluated.
    */
    fn or_when<U>(self, other: U) -> Or<Self, U>
    where
        Self: Sized,
    {
        Or::new(self, other)
    }
}

impl<'a, F: Filter + ?Sized> Filter for &'a F {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        (**self).matches(evt)
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        (**self).pre_matches(evt)
    }
}

#[cfg(feature = "alloc")]
impl<'a, F: Filter + ?Sized + 'a> Filter for alloc::boxed::Box<F> {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        (**self).matches(evt)
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        (**self).pre_matches(evt)
    }
}

#[cfg(feature = "alloc")]
impl<'a, F: Filter + ?Sized + 'a> Filter for alloc::sync::Arc<F> {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        (**self).matches(evt)
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        (**self).pre_matches(evt)
    }
}

impl<F: Filter> Filter for Option<F> {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        match self {
            Some(filter) => filter.matches(evt),
            None => Empty.matches(evt),
        }
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        match self {
            Some(filter) => filter.pre_matches(evt),
            None => Empty.pre_matches(evt),
        }
    }
}

impl Filter for Empty {
    fn matches<E: ToEvent>(&self, _: E) -> bool {
        true
    }

    fn pre_matches<E: ToEvent>(&self, _: E) -> Option<bool> {
        Some(true)
    }
}

impl Filter for fn(Event<&dyn ErasedProps>) -> bool {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        (self)(evt.to_event().erase())
    }
}

/**
A [`Filter`] from a function.

This type can be created directly, or via [`from_fn`].
*/
pub struct FromFn<F = fn(Event<&dyn ErasedProps>) -> bool, P = Empty>(F, P);

impl<F> FromFn<F> {
    /**
    Wrap the given filter function.
    */
    pub const fn new(filter: F) -> FromFn<F> {
        FromFn(filter, Empty)
    }
}

impl<F, P> FromFn<F, P> {
    /**
    Wrap the given filter and pre-filter functions.

    Note the parameter ordering accepts the full filter *first*, and the pre-filter *second*.

    The pre-filter will become the filter's [`Filter::pre_matches`] implementation.
    */
    pub const fn new_with_pre_fn(filter: F, pre_matches: P) -> FromFn<F, P> {
        FromFn(filter, pre_matches)
    }

    /**
    Set a pre-filter function.

    The pre-filter will become the filter's [`Filter::pre_matches`] implementation.
    */
    pub fn with_pre_fn<U>(self, pre_matches: U) -> FromFn<F, U> {
        FromFn(self.0, pre_matches)
    }
}

impl<F: Fn(Event<&dyn ErasedProps>) -> bool> Filter for FromFn<F> {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        (self.0)(evt.to_event().erase())
    }
}

impl<F: Fn(Event<&dyn ErasedProps>) -> bool, P: Fn(Event<&dyn ErasedProps>) -> Option<bool>> Filter
    for FromFn<F, P>
{
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        (self.0)(evt.to_event().erase())
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        (self.1)(evt.to_event().erase())
    }
}

/**
Create a [`Filter`] from a function.
*/
pub const fn from_fn<F: Fn(Event<&dyn ErasedProps>) -> bool>(f: F) -> FromFn<F> {
    FromFn(f, Empty)
}

/**
Create a [`Filter`] from a pair of filter and pre-filter functions.

Note the parameter ordering accepts the full filter *first*, and the pre-filter *second*.

The pre-filter will become the filter's [`Filter::pre_matches`] implementation.
*/
pub const fn from_fn_with_pre_fn<
    F: Fn(Event<&dyn ErasedProps>) -> bool,
    P: Fn(Event<&dyn ErasedProps>) -> Option<bool>,
>(
    filter: F,
    pre_matches: P,
) -> FromFn<F, P> {
    FromFn(filter, pre_matches)
}

/**
A [`Filter`] that always matches any event.
*/
pub struct Always {}

impl Always {
    /**
    Create a filter that matches any event.
    */
    pub const fn new() -> Always {
        Always {}
    }
}

impl Filter for Always {
    fn matches<E: ToEvent>(&self, _: E) -> bool {
        true
    }

    fn pre_matches<E: ToEvent>(&self, _: E) -> Option<bool> {
        Some(true)
    }
}

/**
Create a [`Filter`] that matches any event.
*/
pub const fn always() -> Always {
    Always::new()
}

/**
A [`Filter`] that never matches any event.
*/
pub struct Never {}

impl Never {
    /**
    Create a filter that matches any event.
    */
    pub const fn new() -> Never {
        Never {}
    }
}

impl Filter for Never {
    fn matches<E: ToEvent>(&self, _: E) -> bool {
        false
    }

    fn pre_matches<E: ToEvent>(&self, _: E) -> Option<bool> {
        Some(false)
    }
}

/**
Create a [`Filter`] that never matches any event.
*/
pub const fn never() -> Never {
    Never::new()
}

impl<T: Filter, U: Filter> Filter for And<T, U> {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        let evt = evt.to_event();

        self.left().matches(&evt) && self.right().matches(&evt)
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        let lhs = self.left().pre_matches(&evt);
        if let Some(false) = lhs {
            return Some(false);
        }

        let rhs = self.right().pre_matches(&evt);
        if let Some(false) = rhs {
            return Some(false);
        }

        Some(lhs? && rhs?)
    }
}

impl<T: Filter, U: Filter> Filter for Or<T, U> {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        let evt = evt.to_event();

        self.left().matches(&evt) || self.right().matches(&evt)
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        let lhs = self.left().pre_matches(&evt);
        if let Some(true) = lhs {
            return Some(true);
        }

        let rhs = self.right().pre_matches(&evt);
        if let Some(true) = rhs {
            return Some(true);
        }

        Some(lhs? || rhs?)
    }
}

mod internal {
    use crate::{event::Event, props::ErasedProps};

    pub trait DispatchFilter {
        fn dispatch_matches(&self, evt: &Event<&dyn ErasedProps>) -> bool;
        fn dispatch_pre_matches(&self, evt: &Event<&dyn ErasedProps>) -> Option<bool>;
    }

    pub trait SealedFilter {
        fn erase_filter(&self) -> crate::internal::Erased<&dyn DispatchFilter>;
    }
}

/**
An object-safe [`Filter`].

A `dyn ErasedFilter` can be treated as `impl Filter`.
*/
pub trait ErasedFilter: internal::SealedFilter {}

impl<T: Filter> ErasedFilter for T {}

impl<T: Filter> internal::SealedFilter for T {
    fn erase_filter(&self) -> crate::internal::Erased<&dyn internal::DispatchFilter> {
        crate::internal::Erased(self)
    }
}

impl<T: Filter> internal::DispatchFilter for T {
    fn dispatch_matches(&self, evt: &Event<&dyn ErasedProps>) -> bool {
        self.matches(evt)
    }
    fn dispatch_pre_matches(&self, evt: &Event<&dyn ErasedProps>) -> Option<bool> {
        self.pre_matches(evt)
    }
}

impl<'a> Filter for dyn ErasedFilter + 'a {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        self.erase_filter()
            .0
            .dispatch_matches(&evt.to_event().erase())
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        self.erase_filter()
            .0
            .dispatch_pre_matches(&evt.to_event().erase())
    }
}

impl<'a> Filter for dyn ErasedFilter + Send + Sync + 'a {
    fn matches<E: ToEvent>(&self, evt: E) -> bool {
        (self as &(dyn ErasedFilter + 'a)).matches(evt)
    }

    fn pre_matches<E: ToEvent>(&self, evt: E) -> Option<bool> {
        (self as &(dyn ErasedFilter + 'a)).pre_matches(evt)
    }
}

#[cfg(test)]
mod tests {
    use crate::{path::Path, template::Template};

    use super::*;

    struct MyFilter {
        matches: bool,
        pre_matches: Option<bool>,
    }

    impl Filter for MyFilter {
        fn matches<E: ToEvent>(&self, _: E) -> bool {
            self.matches
        }

        fn pre_matches<E: ToEvent>(&self, _: E) -> Option<bool> {
            self.pre_matches
        }
    }

    #[test]
    fn option_filter() {
        for (case, matches) in [
            (
                Some(MyFilter {
                    matches: false,
                    pre_matches: None,
                }),
                false,
            ),
            (None, true),
        ] {
            assert_eq!(
                matches,
                case.matches(Event::new(
                    Path::new_raw("module"),
                    Template::literal("Event"),
                    Empty,
                    Empty,
                ))
            );
        }
    }

    #[test]
    fn and_filter() {
        for a in [true, false] {
            for b in [true, false] {
                let fa = MyFilter {
                    matches: a,
                    pre_matches: None,
                };
                let fb = MyFilter {
                    matches: b,
                    pre_matches: None,
                };

                assert_eq!(
                    a && b,
                    fa.and_when(fb).matches(Event::new(
                        Path::new_raw("module"),
                        Template::literal("Event"),
                        Empty,
                        Empty,
                    ))
                );
            }
        }
    }

    #[test]
    fn or_filter() {
        for a in [true, false] {
            for b in [true, false] {
                let fa = MyFilter {
                    matches: a,
                    pre_matches: None,
                };
                let fb = MyFilter {
                    matches: b,
                    pre_matches: None,
                };

                assert_eq!(
                    a || b,
                    fa.or_when(fb).matches(Event::new(
                        Path::new_raw("module"),
                        Template::literal("Event"),
                        Empty,
                        Empty,
                    ))
                );
            }
        }
    }

    #[test]
    fn from_fn_filter() {
        let f = from_fn(|evt| evt.mdl() == Path::new_raw("module"));

        assert!(f.matches(Event::new(
            Path::new_raw("module"),
            Template::literal("Event"),
            Empty,
            Empty,
        )));

        assert!(!f.matches(Event::new(
            Path::new_raw("not_module"),
            Template::literal("Event"),
            Empty,
            Empty,
        )));
    }

    #[test]
    fn always_filter() {
        let f = always();

        assert!(f.matches(Event::new(
            Path::new_raw("module"),
            Template::literal("Event"),
            Empty,
            Empty,
        )));
    }

    #[test]
    fn never_filter() {
        todo!()
    }

    #[test]
    fn erased_filter() {
        let f = MyFilter {
            matches: true,
            pre_matches: None,
        };
        let f = &f as &dyn ErasedFilter;

        assert!(f.matches(Event::new(
            Path::new_raw("module"),
            Template::literal("Event"),
            Empty,
            Empty,
        )));

        let f = MyFilter {
            matches: false,
            pre_matches: None,
        };
        let f = &f as &dyn ErasedFilter;

        assert!(!f.matches(Event::new(
            Path::new_raw("module"),
            Template::literal("Event"),
            Empty,
            Empty,
        )));
    }
}
