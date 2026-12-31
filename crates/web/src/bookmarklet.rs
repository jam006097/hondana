use hondana_adapters::presenter::{Bookmarklet, bookmarklet_program};

const COMMON_SOURCE: &str = include_str!("../../../bookmarklet/common.js");
const KINDLE_SOURCE: &str = include_str!("../../../bookmarklet/kindle.js");
const KOBO_SOURCE: &str = include_str!("../../../bookmarklet/kobo.js");
const HONTO_SOURCE: &str = include_str!("../../../bookmarklet/honto.js");
const JAVASCRIPT_SCHEME: &str = "javascript:";

fn store_source(kind: Bookmarklet) -> &'static str {
    match kind {
        Bookmarklet::Kindle => KINDLE_SOURCE,
        Bookmarklet::Kobo => KOBO_SOURCE,
        Bookmarklet::Honto => HONTO_SOURCE,
    }
}

pub fn href(kind: Bookmarklet, app_origin: &str) -> String {
    let source = [COMMON_SOURCE, store_source(kind)].concat();
    let program = bookmarklet_program(kind, &source, app_origin);
    let encoded = String::from(js_sys::encode_uri_component(&program));
    [JAVASCRIPT_SCHEME, encoded.as_str()].concat()
}
