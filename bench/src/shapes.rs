use emit::{Str, Value};

pub const KEYS: [&str; 80] = [
    "user_id",
    "order_id",
    "tenant",
    "region",
    "attempt",
    "elapsed_ms",
    "status_code",
    "method",
    "path",
    "host",
    "customer",
    "product_id",
    "quantity",
    "currency",
    "total",
    "session",
    "request_id",
    "retries",
    "queue",
    "partition",
    "offset",
    "topic",
    "consumer_group",
    "lag",
    "shard",
    "replica",
    "database",
    "table",
    "rows",
    "query",
    "index_name",
    "cache_hit",
    "cache_key",
    "ttl",
    "bytes_read",
    "bytes_written",
    "file_name",
    "line",
    "version",
    "build",
    "commit",
    "branch",
    "environment",
    "cluster",
    "node",
    "pod",
    "container",
    "image",
    "cpu",
    "memory",
    "disk",
    "latency",
    "throughput",
    "error_code",
    "reason",
    "category",
    "priority",
    "deadline",
    "started_by",
    "source_ip",
    "port",
    "protocol",
    "user_agent",
    "referrer",
    // Keys from this point are never part of a set of up to 64 properties
    "locale",
    "timezone",
    "feature",
    "variant",
    "experiment",
    "campaign",
    "coupon",
    "discount",
    "warehouse",
    "carrier",
    "tracking_no",
    "weight",
    "supplier",
    "invoice",
    "payment_method",
    "refund",
];

pub const MISSING_KEYS: [&str; 4] = ["lvl", "ctxt_discard", "evt_kind", "metric_name"];

pub const SIZES: [usize; 4] = [1, 4, 16, 64];

pub const SHORT_TEXT: &str = "some text";
pub const LONG_TEXT: &str = "some text that is too long to be stored inline in an owned value";

pub type PropList = Vec<(Str<'static>, Value<'static>)>;

#[derive(Debug, Clone, Copy)]
pub enum Values {
    Int,
    ShortText,
    LongText,
    Mixed,
}

impl Values {
    pub const ALL: [Self; 4] = [Self::Int, Self::ShortText, Self::LongText, Self::Mixed];

    pub fn name(&self) -> &'static str {
        match self {
            Values::Int => "int",
            Values::ShortText => "short_text",
            Values::LongText => "long_text",
            Values::Mixed => "mixed",
        }
    }

    fn get(&self, i: usize) -> Value<'static> {
        match self {
            Values::Int => Value::from(i as i64),
            Values::ShortText => Value::from(SHORT_TEXT),
            Values::LongText => Value::from(LONG_TEXT),
            Values::Mixed => match i % 5 {
                0 => Value::from(i as i64),
                1 => Value::from(SHORT_TEXT),
                2 => Value::from(i as f64 + 0.5),
                3 => Value::from(i % 2 == 0),
                _ => Value::from(LONG_TEXT),
            },
        }
    }
}

pub fn prop_list(keys: &[&'static str], values: Values) -> PropList {
    keys.iter()
        .enumerate()
        .map(|(i, k)| (Str::new(k), values.get(i)))
        .collect()
}

pub struct Input {
    pub int: i64,
    pub uint: u64,
    pub float: f64,
    pub flag: bool,
    pub short: &'static str,
    pub long: &'static str,
}

impl Input {
    pub const fn new() -> Self {
        Input {
            int: -42,
            uint: 42,
            float: 4.2,
            flag: true,
            short: SHORT_TEXT,
            long: LONG_TEXT,
        }
    }
}

#[macro_export]
macro_rules! with_shapes {
    ($i:ident, $callback:ident ! { $($args:tt)* }) => {
        $callback! {
            { $($args)* }
            $i
            p0 ("run") {}
            p1 ("run {user_id}") {
                user_id: $i.int,
            }
            p3 ("run {user_id}") {
                user_id: $i.int,
                region: $i.short,
                ratio: $i.float,
            }
            // The same as `p3`, but with values that need to allocate to be owned
            p3_text ("run {user_id}") {
                user_id: $i.long,
                region: $i.long,
                ratio: $i.long,
            }
            p5 ("run {user_id}") {
                user_id: $i.int,
                region: $i.short,
                ratio: $i.float,
                cache_hit: $i.flag,
                attempt: $i.uint,
            }
            p10 ("run {user_id}") {
                user_id: $i.int,
                region: $i.short,
                ratio: $i.float,
                cache_hit: $i.flag,
                attempt: $i.uint,
                order_id: $i.int,
                method: $i.short,
                elapsed_ms: $i.float,
                sampled: $i.flag,
                status_code: $i.uint,
            }
            p20 ("run {user_id}") {
                user_id: $i.int,
                region: $i.short,
                ratio: $i.float,
                cache_hit: $i.flag,
                attempt: $i.uint,
                order_id: $i.int,
                method: $i.short,
                elapsed_ms: $i.float,
                sampled: $i.flag,
                status_code: $i.uint,
                product_id: $i.int,
                tenant: $i.short,
                total: $i.float,
                is_guest: $i.flag,
                quantity: $i.uint,
                session: $i.int,
                host: $i.short,
                discount: $i.float,
                expedited: $i.flag,
                bytes_read: $i.uint,
            }
        }
    };
}
