use hondana_adapters::presenter::bookmarklet_program;

const KINDLE_SOURCE: &str = include_str!("../../../bookmarklet/kindle.js");
const JAVASCRIPT_SCHEME: &str = "javascript:";

pub fn kindle_href(app_origin: &str) -> String {
    let program = bookmarklet_program(KINDLE_SOURCE, app_origin);
    let encoded = String::from(js_sys::encode_uri_component(&program));
    [JAVASCRIPT_SCHEME, encoded.as_str()].concat()
}
