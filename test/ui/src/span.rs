use ::std::time::Duration;

use emit::{Ctxt, Emitter, Kind, Props, SpanKind, event::ToEvent};

#[cfg(feature = "std")]
use ::std::collections::BTreeMap;

#[cfg(feature = "std")]
use futures::FutureExt;

use crate::util::*;

#[allow(unused_imports)]
use crate::shadow::*;

#[test]
fn span_basic() {
    fn assert_event_base(evt: &emit::Event<impl Props>) {
        assert_eq!(module_path!(), evt.mdl());

        assert!(evt.props().get("user").is_some());

        assert_eq!(
            "greet {user}",
            evt.props().pull::<&str, _>("span_name").unwrap()
        );

        assert_eq!(Kind::Span, evt.props().pull::<Kind, _>("evt_kind").unwrap());

        assert!(evt.props().pull::<emit::TraceId, _>("trace_id").is_some());
        assert!(evt.props().pull::<emit::SpanId, _>("span_id").is_some());
    }

    fn assert_event(evt: &emit::Event<impl Props>) {
        assert_event_base(&evt);

        assert!(evt.extent().unwrap().is_range());

        assert_eq!("greet Rust", evt.msg().to_string());
        assert_eq!("greet {user}", evt.tpl().to_string());
    }

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_event(&evt);

            CALLED.record();
        },
        |evt| {
            assert_event_base(&evt);

            true
        },
    );

    static DEBUG_CALLED: StaticCalled = StaticCalled::new();
    static DEBUG_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_event(&evt);

            assert_eq!(
                emit::Level::Debug,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );

            DEBUG_CALLED.record();
        },
        |evt| {
            assert_event_base(&evt);

            true
        },
    );

    static INFO_CALLED: StaticCalled = StaticCalled::new();
    static INFO_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_event(&evt);

            assert_eq!(
                emit::Level::Info,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );

            INFO_CALLED.record();
        },
        |evt| {
            assert_event_base(&evt);

            true
        },
    );

    static WARN_CALLED: StaticCalled = StaticCalled::new();
    static WARN_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_event(&evt);

            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );

            WARN_CALLED.record();
        },
        |evt| {
            assert_event_base(&evt);

            true
        },
    );

    static ERROR_CALLED: StaticCalled = StaticCalled::new();
    static ERROR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_event(&evt);

            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );

            ERROR_CALLED.record();
        },
        |evt| {
            assert_event_base(&evt);

            true
        },
    );

    #[emit::span(rt: RT, "greet {user}")]
    fn exec(user: &str) {
        RT.ctxt().with_current(|props| {
            assert_eq!(user, props.pull::<&str, _>("user").unwrap());
        });

        let _ = user;
    }

    #[emit::debug_span(rt: DEBUG_RT, "greet {user}")]
    fn exec_debug(user: &str) {
        DEBUG_RT.ctxt().with_current(|props| {
            assert_eq!(user, props.pull::<&str, _>("user").unwrap());
        });

        let _ = user;
    }

    #[emit::info_span(rt: INFO_RT, "greet {user}")]
    fn exec_info(user: &str) {
        INFO_RT.ctxt().with_current(|props| {
            assert_eq!(user, props.pull::<&str, _>("user").unwrap());
        });

        let _ = user;
    }

    #[emit::info_span(rt: INFO_RT, "greet {user}", user: ::std::string::String::from("Rust"))]
    fn exec_info_temporary() {
        INFO_RT.ctxt().with_current(|props| {
            assert_eq!("Rust", props.pull::<&str, _>("user").unwrap());
        });
    }

    #[emit::warn_span(rt: WARN_RT, "greet {user}")]
    fn exec_warn(user: &str) {
        WARN_RT.ctxt().with_current(|props| {
            assert_eq!(user, props.pull::<&str, _>("user").unwrap());
        });

        let _ = user;
    }

    #[emit::error_span(rt: ERROR_RT, "greet {user}")]
    fn exec_error(user: &str) {
        ERROR_RT.ctxt().with_current(|props| {
            assert_eq!(user, props.pull::<&str, _>("user").unwrap());
        });

        let _ = user;
    }

    exec("Rust");
    exec_debug("Rust");
    exec_info_temporary();
    exec_info("Rust");
    exec_warn("Rust");
    exec_error("Rust");

    RT.emitter().blocking_flush(Duration::from_secs(1));
    DEBUG_RT.emitter().blocking_flush(Duration::from_secs(1));
    INFO_RT.emitter().blocking_flush(Duration::from_secs(1));
    WARN_RT.emitter().blocking_flush(Duration::from_secs(1));
    ERROR_RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
    assert!(DEBUG_CALLED.was_called());
    assert!(INFO_CALLED.was_called());
    assert!(WARN_CALLED.was_called());
    assert!(ERROR_CALLED.was_called());
}

#[tokio::test]
async fn span_basic_async() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("greet Rust", evt.msg().to_string());
            assert_eq!("greet {user}", evt.tpl().to_string());
            assert_eq!(module_path!(), evt.mdl());

            assert!(evt.extent().unwrap().is_range());
            assert!(evt.props().pull::<emit::TraceId, _>("trace_id").is_some());
            assert!(evt.props().pull::<emit::SpanId, _>("span_id").is_some());

            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, "greet {user}")]
    async fn exec(user: &str) {
        let _ = user;
    }

    #[emit::span(rt: RT, "greet {user}", user: ::std::string::String::from("Rust"))]
    async fn exec_temporary() {}

    exec("Rust").await;
    exec_temporary().await;

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
}

#[test]
fn span_rt_ref() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |_| {
            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: &RT, "test")]
    fn exec() {}

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert_eq!(1, CALLED.called_times());
}

#[test]
fn span_by_value_arg() {
    static RT: StaticRuntime = static_runtime(|_| {}, |_| true);

    fn take_string(_: ::std::string::String) {}

    #[emit::span(rt: &RT, "test")]
    fn exec(arg: ::std::string::String) {
        take_string(arg);
    }

    exec("Owned".to_owned());

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[tokio::test]
async fn async_span_by_value_arg() {
    static RT: StaticRuntime = static_runtime(|_| {}, |_| true);

    fn take_string(_: ::std::string::String) {}

    #[emit::span(rt: &RT, "test")]
    async fn exec(arg: ::std::string::String) {
        take_string(arg);

        tokio::time::sleep(Default::default()).await;
    }

    exec("Owned".to_owned()).await;

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_guard() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |_| {
            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, guard: span, "test")]
    fn exec() {
        let span: emit::span::SpanGuard<_, _, _> = span;
        span.complete();
    }

    exec();

    assert!(CALLED.was_called());
}

#[test]
fn span_guard_props() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(true, evt.props().pull::<bool, _>("extra").unwrap());

            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, guard: span, "test")]
    fn exec() {
        let span = span.push_prop("extra", true);

        span.complete();
    }

    exec();

    assert!(CALLED.was_called());
}

#[test]
fn span_name() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("{test}", evt.props().pull::<&str, _>("span_name").unwrap());
        },
        |evt| {
            assert_eq!("{test}", evt.props().pull::<&str, _>("span_name").unwrap());

            true
        },
    );

    #[emit::span(rt: RT, "{test}", test: 42)]
    fn exec() {}

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_name_custom() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("custom", evt.props().pull::<&str, _>("span_name").unwrap());
        },
        |evt| {
            assert_eq!("custom", evt.props().pull::<&str, _>("span_name").unwrap());

            true
        },
    );

    #[emit::span(rt: RT, name: "custom", "span")]
    fn exec() {}

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_name_escape() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "{{test}}",
                evt.props().pull::<&str, _>("span_name").unwrap()
            );
        },
        |evt| {
            assert_eq!(
                "{{test}}",
                evt.props().pull::<&str, _>("span_name").unwrap()
            );

            true
        },
    );

    #[emit::span(rt: RT, "{{test}}")]
    fn exec() {}

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_kind() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::SpanKind::Server,
                evt.props().pull("span_kind").unwrap(),
            );
        },
        |evt| {
            assert_eq!(
                emit::SpanKind::Server,
                evt.props().pull("span_kind").unwrap(),
            );
            true
        },
    );

    #[emit::span(rt: RT, kind: "server", "handling request")]
    fn exec() {}

    exec();
    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_mdl() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("custom_module", evt.mdl());
        },
        |evt| {
            assert_eq!("custom_module", evt.mdl());

            true
        },
    );

    #[emit::span(rt: RT, mdl: emit::path!("custom_module"), "test")]
    fn exec() {}

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_fn_name() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("exec", evt.props().pull::<&str, _>("fn_name").unwrap());
            assert_eq!(
                "exec",
                evt.props().pull::<&str, _>("other_fn_name").unwrap()
            );
        },
        |evt| {
            assert_eq!("exec", evt.props().pull::<&str, _>("fn_name").unwrap());
            assert_eq!(
                "exec",
                evt.props().pull::<&str, _>("other_fn_name").unwrap()
            );

            true
        },
    );

    #[emit::span(rt: RT, fn_name, "test", other_fn_name: fn_name)]
    fn exec() {
        let _: &'static str = fn_name;

        RT.ctxt().with_current(|props| {
            assert!(props.get("fn_name").is_none());
        })
    }

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[tokio::test]
async fn async_span_fn_name() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("exec", evt.props().pull::<&str, _>("fn_name").unwrap());
            assert_eq!(
                "exec",
                evt.props().pull::<&str, _>("other_fn_name").unwrap()
            );
        },
        |evt| {
            assert_eq!("exec", evt.props().pull::<&str, _>("fn_name").unwrap());
            assert_eq!(
                "exec",
                evt.props().pull::<&str, _>("other_fn_name").unwrap()
            );

            true
        },
    );

    #[emit::span(rt: RT, fn_name, "test", other_fn_name: fn_name)]
    async fn exec() {
        let _: &'static str = fn_name;

        tokio::time::sleep(Default::default()).await;

        RT.ctxt().with_current(|props| {
            assert!(props.get("fn_name").is_none());
        })
    }

    exec().await;

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_evt_props_basic() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
            assert_eq!(true, evt.props().pull::<bool, _>("b").unwrap());
        },
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
            assert!(evt.props().get("b").is_none());

            true
        },
    );

    #[emit::span(rt: RT, guard: span, evt_props: [("a", 42)], "test")]
    fn exec() {
        let _span = span.push_prop("b", true);
    }

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_evt_props_macro() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
            assert_eq!(true, evt.props().pull::<bool, _>("b").unwrap());
        },
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
            assert!(evt.props().get("b").is_none());

            true
        },
    );

    #[emit::span(rt: RT, guard: span, evt_props: emit::props! { a: 42 }, "test")]
    fn exec() {
        let _span = span.push_prop("b", true);
    }

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[tokio::test]
async fn async_span_evt_props_macro() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
            assert_eq!(true, evt.props().pull::<bool, _>("b").unwrap());
        },
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
            assert!(evt.props().get("b").is_none());

            true
        },
    );

    #[emit::span(rt: RT, guard: span, evt_props: emit::props! { a: 42 }, "test")]
    async fn exec() {
        tokio::time::sleep(Default::default()).await;

        let _span = span.push_prop("b", true);
    }

    exec().await;

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
#[cfg(feature = "std")]
fn span_evt_props() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
        },
        |evt| {
            assert!(evt.props().get("a").is_none());

            true
        },
    );

    #[emit::span(rt: RT, guard: span, evt_props: BTreeMap::new(), "test")]
    fn exec() {
        span.props_mut().and_then(|props| props.insert("a", 42));
    }

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
#[cfg(feature = "std")]
fn span_all() {
    use ::std::io;

    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
        },
        |evt| {
            assert!(evt.props().get("a").is_none());

            true
        },
    );

    #[emit::span(
        rt: RT,
        guard: span,
        evt_props: BTreeMap::new(),
        ok_lvl: emit::Level::Info,
        catch_unwind: true,
        "test",
    )]
    fn exec() -> ::std::result::Result<(), io::Error> {
        span.props_mut().and_then(|props| props.insert("a", 42));

        ::std::result::Result::Ok(())
    }

    let _ = exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[tokio::test]
#[cfg(feature = "std")]
async fn async_span_all() {
    use ::std::io;

    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
        },
        |evt| {
            assert!(evt.props().get("a").is_none());

            true
        },
    );

    #[emit::span(
        rt: RT,
        guard: span,
        evt_props: BTreeMap::new(),
        ok_lvl: emit::Level::Info,
        catch_unwind: true,
        "test",
    )]
    async fn exec() -> ::std::result::Result<(), io::Error> {
        span.props_mut().and_then(|props| props.insert("a", 42));

        tokio::time::sleep(Default::default()).await;

        ::std::result::Result::Ok(())
    }

    let _ = exec().await;

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[tokio::test]
#[cfg(feature = "std")]
async fn async_span_evt_props() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
        },
        |evt| {
            assert!(evt.props().get("a").is_none());

            true
        },
    );

    #[emit::span(rt: RT, guard: span, evt_props: BTreeMap::new(), "test")]
    async fn exec() {
        span.props_mut().and_then(|props| props.insert("a", 42));

        tokio::time::sleep(Default::default()).await;
    }

    exec().await;

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
#[cfg(feature = "std")]
fn span_evt_props_fn_name() {
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("exec", evt.props().pull::<&str, _>("fn_name").unwrap());
            assert_eq!(42, evt.props().pull::<i32, _>("a").unwrap());
        },
        |evt| {
            assert_eq!("exec", evt.props().pull::<&str, _>("fn_name").unwrap());
            assert!(evt.props().get("a").is_none());

            true
        },
    );

    #[emit::span(rt: RT, guard: span, evt_props: BTreeMap::new(), fn_name, "test")]
    fn exec() {
        span.props_mut().and_then(|props| props.insert("a", 42));
    }

    exec();

    RT.emitter().blocking_flush(Duration::from_secs(1));
}

#[test]
fn span_filter() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(|_| CALLED.record(), |evt| evt.mdl() == "true");

    #[emit::span(rt: RT, mdl: emit::path!("true"), "test")]
    fn exec_true() {}

    #[emit::span(rt: RT, mdl: emit::path!("false"), "test")]
    fn exec_false() {}

    exec_true();
    exec_false();

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert_eq!(1, CALLED.called_times());
}

#[test]
fn span_when() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(|_| CALLED.record(), |evt| evt.mdl() == "tralse");

    #[emit::span(rt: RT, when: emit::filter::from_fn(|evt| evt.mdl() == "false"), mdl: emit::path!("true"), "test")]
    fn exec_true() {}

    #[emit::span(rt: RT, when: emit::filter::from_fn(|evt| evt.mdl() == "false"), mdl: emit::path!("false"), "test")]
    fn exec_false() {}

    exec_true();
    exec_false();

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert_eq!(1, CALLED.called_times());
}

#[test]
fn span_explicit_ids() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(emit::TraceId::from_u128(1), evt.props().pull("trace_id"));
            assert_eq!(emit::SpanId::from_u64(2), evt.props().pull("span_parent"));
            assert_eq!(emit::SpanId::from_u64(3), evt.props().pull("span_id"));

            CALLED.record();
        },
        |evt| {
            assert_eq!(emit::TraceId::from_u128(1), evt.props().pull("trace_id"));
            assert_eq!(emit::SpanId::from_u64(2), evt.props().pull("span_parent"));
            assert_eq!(emit::SpanId::from_u64(3), evt.props().pull("span_id"));

            true
        },
    );

    #[emit::span(rt: RT, "test", trace_id, span_parent, span_id)]
    fn exec(trace_id: &str, span_parent: &str, span_id: &str) {
        let ctxt = emit::SpanCtxt::current(RT.ctxt());

        assert_eq!(emit::TraceId::from_u128(1), ctxt.trace_id().copied());
        assert_eq!(emit::SpanId::from_u64(2), ctxt.span_parent().copied());
        assert_eq!(emit::SpanId::from_u64(3), ctxt.span_id().copied());
    }

    exec(
        "00000000000000000000000000000001",
        "0000000000000002",
        "0000000000000003",
    );

    assert!(CALLED.was_called());
}

#[tokio::test]
async fn async_span_explicit_ids() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(emit::TraceId::from_u128(1), evt.props().pull("trace_id"));
            assert_eq!(emit::SpanId::from_u64(2), evt.props().pull("span_parent"));
            assert_eq!(emit::SpanId::from_u64(3), evt.props().pull("span_id"));

            CALLED.record();
        },
        |evt| {
            assert_eq!(emit::TraceId::from_u128(1), evt.props().pull("trace_id"));
            assert_eq!(emit::SpanId::from_u64(2), evt.props().pull("span_parent"));
            assert_eq!(emit::SpanId::from_u64(3), evt.props().pull("span_id"));

            true
        },
    );

    #[emit::span(rt: RT, "test", trace_id, span_parent, span_id)]
    async fn exec(trace_id: &str, span_parent: &str, span_id: &str) {
        let ctxt = emit::SpanCtxt::current(RT.ctxt());

        tokio::time::sleep(Default::default()).await;

        assert_eq!(emit::TraceId::from_u128(1), ctxt.trace_id().copied());
        assert_eq!(emit::SpanId::from_u64(2), ctxt.span_parent().copied());
        assert_eq!(emit::SpanId::from_u64(3), ctxt.span_id().copied());
    }

    exec(
        "00000000000000000000000000000001",
        "0000000000000002",
        "0000000000000003",
    )
    .await;

    assert!(CALLED.was_called());
}

#[test]
fn span_explicit_ids_ctxt() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(emit::TraceId::from_u128(1), evt.props().pull("trace_id"));
            assert_eq!(emit::SpanId::from_u64(2), evt.props().pull("span_parent"));
            assert_eq!(emit::SpanId::from_u64(3), evt.props().pull("span_id"));

            CALLED.record();
        },
        |evt| {
            assert_eq!(emit::TraceId::from_u128(1), evt.props().pull("trace_id"));
            assert_eq!(emit::SpanId::from_u64(2), evt.props().pull("span_parent"));
            assert_eq!(emit::SpanId::from_u64(3), evt.props().pull("span_id"));

            true
        },
    );

    #[emit::span(rt: RT, "test", trace_id: ctxt.trace_id(), span_parent: ctxt.span_parent(), span_id: ctxt.span_id())]
    fn exec(ctxt: emit::SpanCtxt) {
        let current = emit::SpanCtxt::current(RT.ctxt());

        assert_eq!(ctxt, current);
    }

    exec(emit::SpanCtxt::new(
        emit::TraceId::from_u128(1),
        emit::SpanId::from_u64(2),
        emit::SpanId::from_u64(3),
    ));

    assert!(CALLED.was_called());
}

#[test]
#[cfg(feature = "std")]
fn span_ok_lvl() {
    use ::std::io;

    static OK_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Info,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |evt| {
            assert!(evt.props().get("lvl").is_none());

            true
        },
    );

    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                ::std::option::Option::Some(emit::Level::Error),
                evt.props().pull("lvl")
            );
        },
        |evt| {
            assert!(evt.props().get("lvl").is_none());

            true
        },
    );

    #[emit::span(rt: OK_RT, ok_lvl: emit::Level::Info, "test")]
    fn exec_ok() -> ::std::result::Result<bool, io::Error> {
        ::std::result::Result::Ok(true)
    }

    #[emit::span(rt: ERR_RT, ok_lvl: emit::Level::Info, "test")]
    fn exec_err() -> ::std::result::Result<bool, io::Error> {
        ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"))
    }

    assert!(exec_ok().unwrap());
    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_lvl() {
    use ::std::io;

    static OK_RT: StaticRuntime = static_runtime(
        |evt| {
            assert!(evt.props().get("lvl").is_none());
        },
        |_| true,
    );

    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::span(rt: OK_RT, err_lvl: emit::Level::Warn, "test")]
    fn exec_ok() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Ok(())
    }

    #[emit::span(rt: ERR_RT, err_lvl: emit::Level::Warn, "test")]
    fn exec_err() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"))
    }

    exec_ok().unwrap();
    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_lvl_explicit_return() {
    use ::std::io;

    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::span(rt: RT, err_lvl: emit::Level::Warn, "test")]
    fn exec(fail: bool) -> ::std::result::Result<bool, io::Error> {
        if fail {
            return ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"));
        }

        ::std::result::Result::Ok(true)
    }

    exec(true).unwrap_err();
}

#[tokio::test]
#[cfg(feature = "std")]
async fn span_err_lvl_explicit_return_async() {
    use ::std::io;

    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::span(rt: RT, err_lvl: emit::Level::Warn, "test")]
    async fn exec(fail: bool) -> ::std::result::Result<bool, io::Error> {
        if fail {
            return ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"));
        }

        ::std::result::Result::Ok(true)
    }

    exec(true).await.unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_lvl_impl_return() {
    use ::std::io;

    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::span(rt: RT, err_lvl: emit::Level::Warn, "test")]
    fn exec(fail: bool) -> ::std::result::Result<bool, impl ::std::error::Error + 'static> {
        if fail {
            return ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"));
        }

        ::std::result::Result::Ok(true)
    }

    exec(true).unwrap_err();
}

#[tokio::test]
#[cfg(feature = "std")]
async fn span_err_lvl_impl_return_async() {
    use ::std::io;

    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::span(rt: RT, err_lvl: emit::Level::Warn, "test")]
    async fn exec(fail: bool) -> ::std::result::Result<bool, impl ::std::error::Error + 'static> {
        if fail {
            return ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"));
        }

        ::std::result::Result::Ok(true)
    }

    exec(true).await.unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err() {
    use ::std::io;

    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    fn as_err(err: &anyhow::Error) -> &(dyn ::std::error::Error + 'static) {
        err.as_ref()
    }

    #[emit::span(rt: ERR_RT, err: as_err, "test")]
    fn exec_err() -> ::std::result::Result<(), anyhow::Error> {
        ::std::result::Result::Err(anyhow::Error::from(io::Error::new(
            io::ErrorKind::Other,
            "failed",
        )))
    }

    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_shadow() {
    static ERR_RT: StaticRuntime = static_runtime(|_| {}, |_| true);

    fn err(err: &anyhow::Error) -> &(dyn ::std::error::Error + 'static) {
        err.as_ref()
    }

    #[emit::span(rt: ERR_RT, err, "test")]
    fn exec_err() -> ::std::result::Result<(), anyhow::Error> {
        ::std::result::Result::Err(anyhow::Error::msg("failed"))
    }

    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_inline() {
    static ERR_RT: StaticRuntime = static_runtime(|_| {}, |_| true);

    type EmitError = dyn ::std::error::Error + 'static;

    #[emit::span(rt: ERR_RT, err: (|err| AsRef::<EmitError>::as_ref(err)), "test")]
    fn exec_err() -> ::std::result::Result<(), anyhow::Error> {
        ::std::result::Result::Err(anyhow::Error::msg("failed"))
    }

    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_err_lvl() {
    use ::std::io;

    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    fn as_err(err: &anyhow::Error) -> &(dyn ::std::error::Error + 'static) {
        err.as_ref()
    }

    #[emit::span(rt: ERR_RT, err_lvl: "warn", err: as_err, "test")]
    fn exec_err() -> ::std::result::Result<(), anyhow::Error> {
        ::std::result::Result::Err(anyhow::Error::from(io::Error::new(
            io::ErrorKind::Other,
            "failed",
        )))
    }

    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_str() {
    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("failed", evt.props().get("err").unwrap().to_string());
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::span(rt: ERR_RT, err_lvl: "warn", err: (|_| "failed"), "test")]
    fn exec_err() -> ::std::result::Result<(), ()> {
        ::std::result::Result::Err(())
    }

    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_err_anyhow_as_ref() {
    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!("failed", evt.props().get("err").unwrap().to_string());
            assert_eq!(
                emit::Level::Warn,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::span(rt: ERR_RT, err_lvl: "warn", err: emit::err::as_ref, "test")]
    fn exec_err() -> ::std::result::Result<(), anyhow::Error> {
        ::std::result::Result::Err(anyhow::Error::msg("failed"))
    }

    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn info_span_ok_lvl() {
    use ::std::io;

    static OK_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Debug,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Info,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::info_span(rt: OK_RT, ok_lvl: emit::Level::Debug, "test")]
    fn exec_ok() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Ok(())
    }

    #[emit::info_span(rt: ERR_RT, ok_lvl: emit::Level::Debug, "test")]
    fn exec_err() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"))
    }

    exec_ok().unwrap();
    exec_err().unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn info_span_err_lvl() {
    use ::std::io;

    static OK_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Info,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::info_span(rt: OK_RT, err_lvl: emit::Level::Error, "test")]
    fn exec_ok() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Ok(())
    }

    #[emit::info_span(rt: ERR_RT, err_lvl: emit::Level::Error, "test")]
    fn exec_err() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"))
    }

    exec_ok().unwrap();
    exec_err().unwrap_err();
}

#[tokio::test]
#[cfg(feature = "std")]
async fn info_span_err_lvl_async() {
    use ::std::io;

    static OK_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Info,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    static ERR_RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "failed",
                evt.props()
                    .pull::<&(dyn ::std::error::Error + 'static), _>("err")
                    .unwrap()
                    .to_string()
            );
            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
        },
        |_| true,
    );

    #[emit::info_span(rt: OK_RT, err_lvl: emit::Level::Error, "test")]
    async fn exec_ok() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Ok(())
    }

    #[emit::info_span(rt: ERR_RT, err_lvl: emit::Level::Error, "test")]
    async fn exec_err() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Err(io::Error::new(io::ErrorKind::Other, "failed"))
    }

    exec_ok().await.unwrap();
    exec_err().await.unwrap_err();
}

#[test]
#[cfg(feature = "std")]
fn span_panic_default() {
    use ::std::panic;

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            // NOTE: We're panicking here, so can't assert
            if evt.props().pull("lvl") == ::std::option::Option::Some(emit::Level::Error) {
                CALLED.record();
            }
        },
        |evt| {
            assert!(evt.props().get("lvl").is_none());

            true
        },
    );

    #[emit::span(rt: RT, "test")]
    fn exec() {
        panic!("explicit panic")
    }

    let _ = panic::catch_unwind(panic::AssertUnwindSafe(|| exec()));

    assert!(CALLED.was_called());
}

#[test]
#[cfg(feature = "std")]
fn span_catch_unwind() {
    use ::std::panic;

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
            assert_eq!(
                "explicit panic",
                evt.props().get("err").unwrap().to_string()
            );

            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, catch_unwind: true, "greet {user}")]
    fn exec(user: &str) {
        panic!("explicit panic")
    }

    let _ = panic::catch_unwind(panic::AssertUnwindSafe(|| exec("Rust")));

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
}

#[test]
#[cfg(feature = "std")]
fn span_catch_unwind_result() {
    use ::std::{io, panic};

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
            assert_eq!(
                "explicit panic",
                evt.props().get("err").unwrap().to_string()
            );

            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, catch_unwind: true, err_lvl: "warn", "greet {user}")]
    fn exec(user: &str) -> ::std::result::Result<(), io::Error> {
        panic!("explicit panic")
    }

    let _ = panic::catch_unwind(panic::AssertUnwindSafe(|| exec("Rust")));

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
}

#[tokio::test]
#[cfg(feature = "std")]
async fn span_panic_default_async() {
    use ::std::panic;

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            // NOTE: We're panicking here, so can't assert
            if evt.props().pull("lvl") == ::std::option::Option::Some(emit::Level::Error) {
                CALLED.record();
            }
        },
        |evt| {
            assert!(evt.props().get("lvl").is_none());

            true
        },
    );

    #[emit::span(rt: RT, "test")]
    async fn exec() {
        panic!("explicit panic")
    }

    let _ = tokio::spawn(async {
        exec().await;
    })
    .await;

    assert!(CALLED.was_called());
}

#[test]
#[cfg(feature = "std")]
fn span_panic_lvl() {
    use ::std::panic;

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            // NOTE: We're panicking here, so can't assert
            if evt.props().pull("lvl") == ::std::option::Option::Some(emit::Level::Warn) {
                CALLED.record();
            }
        },
        |evt| {
            assert!(evt.props().get("lvl").is_none());

            true
        },
    );

    #[emit::span(rt: RT, panic_lvl: emit::Level::Warn, "test")]
    fn exec() {
        panic!("explicit panic")
    }

    let _ = panic::catch_unwind(panic::AssertUnwindSafe(|| exec()));

    assert!(CALLED.was_called());
}

#[test]
#[cfg(feature = "std")]
fn span_panic_lvl_guard() {
    use ::std::panic;

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            // NOTE: We're panicking here, so can't assert
            if evt.props().pull("lvl") == ::std::option::Option::Some(emit::Level::Warn) {
                CALLED.record();
            }
        },
        |evt| {
            assert!(evt.props().get("lvl").is_none());

            true
        },
    );

    #[emit::span(rt: RT, guard: span, panic_lvl: emit::Level::Warn, "test")]
    fn exec() {
        let _ = span;

        panic!("explicit panic")
    }

    let _ = panic::catch_unwind(panic::AssertUnwindSafe(|| exec()));

    assert!(CALLED.was_called());
}

#[tokio::test]
#[cfg(feature = "std")]
async fn span_panic_lvl_async() {
    use ::std::panic;

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            // NOTE: We're panicking here, so can't assert
            if evt.props().pull("lvl") == ::std::option::Option::Some(emit::Level::Warn) {
                CALLED.record();
            }
        },
        |evt| {
            assert!(evt.props().get("lvl").is_none());

            true
        },
    );

    #[emit::span(rt: RT, panic_lvl: emit::Level::Warn, "test")]
    async fn exec() {
        panic!("explicit panic")
    }

    let _ = tokio::spawn(async {
        exec().await;
    })
    .await;

    assert!(CALLED.was_called());
}

#[tokio::test]
#[cfg(feature = "std")]
async fn span_catch_unwind_async() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
            assert_eq!(
                "explicit panic",
                evt.props().get("err").unwrap().to_string()
            );

            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, catch_unwind: true, "greet {user}")]
    async fn exec(user: &str) {
        panic!("explicit panic")
    }

    let _ = exec("Rust").catch_unwind().await;

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
}

#[tokio::test]
#[cfg(feature = "std")]
async fn span_catch_unwind_result_async() {
    use ::std::io;

    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                emit::Level::Error,
                evt.props().pull::<emit::Level, _>("lvl").unwrap()
            );
            assert_eq!(
                "explicit panic",
                evt.props().get("err").unwrap().to_string()
            );

            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, catch_unwind: true, err_lvl: "warn", "greet {user}")]
    async fn exec(user: &str) -> ::std::result::Result<(), io::Error> {
        panic!("explicit panic")
    }

    let _ = exec("Rust").catch_unwind().await;

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
}

#[test]
fn span_setup() {
    static SETUP_CALLED: StaticCalled = StaticCalled::new();
    static DROP_CALLED: StaticCalled = StaticCalled::new();

    static RT: StaticRuntime = static_runtime(|_| {}, |_| true);

    struct Guard;

    impl Drop for Guard {
        fn drop(&mut self) {
            DROP_CALLED.record();
        }
    }

    fn setup() -> Guard {
        SETUP_CALLED.record();
        Guard
    }

    #[emit::span(rt: RT, setup, "greet {user}")]
    fn exec(user: &str) {
        assert!(SETUP_CALLED.was_called());
        assert!(!DROP_CALLED.was_called());
    }

    exec("Rust");

    assert!(SETUP_CALLED.was_called());
    assert!(DROP_CALLED.was_called());
}

#[tokio::test]
async fn span_setup_async() {
    static SETUP_CALLED: StaticCalled = StaticCalled::new();
    static DROP_CALLED: StaticCalled = StaticCalled::new();

    static RT: StaticRuntime = static_runtime(|_| {}, |_| true);

    struct Guard;

    impl Drop for Guard {
        fn drop(&mut self) {
            DROP_CALLED.record();
        }
    }

    fn setup() -> Guard {
        SETUP_CALLED.record();
        Guard
    }

    #[emit::span(rt: RT, setup, "greet {user}")]
    async fn exec(user: &str) {
        tokio::time::sleep(Duration::from_millis(1)).await;

        assert!(SETUP_CALLED.was_called());
        assert!(!DROP_CALLED.was_called());
    }

    exec("Rust").await;

    assert!(SETUP_CALLED.was_called());
    assert!(DROP_CALLED.was_called());
}

#[test]
fn span_props_for_ctxt() {
    struct TestCtxt {
        inner: SimpleCtxt,
    }

    impl Ctxt for TestCtxt {
        type Frame = SimpleCtxtFrame;
        type Current = SimpleCtxtProps;

        fn open_root<P: Props>(&self, props: P) -> Self::Frame {
            self.inner.open_root(props)
        }

        fn open_push_for<E: ToEvent, P: Props>(&self, evt: E, props: P) -> Self::Frame {
            let evt = evt.to_event();

            assert_eq!(true, evt.props().pull::<bool, _>("evt_prop").unwrap());
            assert_eq!(true, evt.props().pull::<bool, _>("ctxt_prop").unwrap());
            assert_eq!("my_span", evt.props().pull::<&str, _>("span_name").unwrap());
            assert_eq!(
                SpanKind::Server,
                evt.props().pull::<SpanKind, _>("span_kind").unwrap()
            );
            assert_eq!("{span_name} started", evt.tpl().to_string());

            assert!(evt.props().get("trace_id").is_some());
            assert!(evt.props().get("span_id").is_some());

            CALLED.record();

            self.inner.open_push_for(evt, props)
        }

        fn with_current<R, F: FnOnce(&Self::Current) -> R>(&self, with: F) -> R {
            self.inner.with_current(with)
        }

        fn enter(&self, frame: &mut Self::Frame) {
            self.inner.enter(frame)
        }

        fn exit(&self, frame: &mut Self::Frame) {
            self.inner.exit(frame)
        }

        fn close(&self, frame: Self::Frame) {
            self.inner.close(frame)
        }
    }

    static CALLED: StaticCalled = StaticCalled::new();

    static RT: emit::runtime::Runtime<
        emit::Empty,
        emit::Empty,
        TestCtxt,
        CountingClock,
        CountingRng,
    > = emit::runtime::Runtime::build(
        emit::Empty,
        emit::Empty,
        TestCtxt {
            inner: SimpleCtxt::new(),
        },
        CountingClock::new(),
        CountingRng::new(),
    );

    #[emit::span(
        rt: RT,
        name: "my_span",
        kind: "server",
        evt_props: emit::props! {
            evt_prop: true,
        },
        "test",
        ctxt_prop: true,
    )]
    fn exec() {}

    emit::Frame::push(
        RT.ctxt(),
        emit::props! {
            ambient_prop: true,
        },
    )
    .call(|| {
        exec();
    });

    assert!(CALLED.was_called());
}

#[test]
#[cfg(feature = "std")]
fn span_props_precedence() {
    use ::std::io;

    static RT: StaticRuntime = static_runtime(
        |evt| {
            assert_eq!(
                "outer_ctxt",
                evt.props().pull::<&str, _>("outer_ctxt").unwrap()
            );

            assert_eq!(
                "inner_ctxt",
                evt.props()
                    .pull::<&str, _>("outer_ctxt_inner_ctxt")
                    .unwrap()
            );
            assert_eq!(
                "inner_ctxt",
                evt.props().pull::<&str, _>("inner_ctxt").unwrap()
            );

            assert_eq!("my_span", evt.props().pull::<&str, _>("span_name").unwrap());
            assert_eq!("server", evt.props().pull::<&str, _>("span_kind").unwrap());
            assert_eq!("span", evt.props().pull::<&str, _>("lvl").unwrap());
        },
        |evt| {
            assert_eq!(
                "outer_ctxt",
                evt.props().pull::<&str, _>("outer_ctxt").unwrap()
            );

            assert_eq!(
                "inner_ctxt",
                evt.props()
                    .pull::<&str, _>("outer_ctxt_inner_ctxt")
                    .unwrap()
            );
            assert_eq!(
                "inner_ctxt",
                evt.props().pull::<&str, _>("inner_ctxt").unwrap()
            );

            assert_eq!("my_span", evt.props().pull::<&str, _>("span_name").unwrap());
            assert_eq!("server", evt.props().pull::<&str, _>("span_kind").unwrap());
            assert_eq!("inner_ctxt", evt.props().pull::<&str, _>("lvl").unwrap());

            true
        },
    );

    #[emit::span(
        rt: RT,
        ok_lvl: "span",
        name: "my_span",
        kind: "server",
        evt_props: emit::props! {
            span_name: "inner_name",
            kind: "inner_kind",
        },
        "test",
        outer_ctxt_inner_ctxt: "inner_ctxt",
        inner_ctxt: "inner_ctxt",
        lvl: "inner_ctxt",
    )]
    fn exec() -> ::std::result::Result<(), io::Error> {
        ::std::result::Result::Ok(())
    }

    emit::Frame::push(
        RT.ctxt(),
        emit::props! {
            span_name: "outer_name",
            kind: "outer_kind",
            outer_ctxt_inner_ctxt: "outer_ctxt",
            outer_ctxt: "outer_ctxt",
            lvl: "outer_ctxt",
        },
    )
    .call(|| {
        let _ = exec();
    });
}

#[test]
fn span_impl_trait_return() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |_| {
            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, "greet {user}")]
    fn exec(user: &str) -> impl ::std::fmt::Display {
        let _ = user;

        "done"
    }

    let _ = exec("Rust");

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
}

#[tokio::test]
async fn span_impl_trait_return_async() {
    static CALLED: StaticCalled = StaticCalled::new();
    static RT: StaticRuntime = static_runtime(
        |_| {
            CALLED.record();
        },
        |_| true,
    );

    #[emit::span(rt: RT, "greet {user}")]
    async fn exec(user: &str) -> impl ::std::fmt::Display {
        let _ = user;

        "done"
    }

    let _ = exec("Rust").await;

    RT.emitter().blocking_flush(Duration::from_secs(1));

    assert!(CALLED.was_called());
}
