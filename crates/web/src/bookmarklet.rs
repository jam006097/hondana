const KINDLE_SOURCE: &str = include_str!("../../../bookmarklet/kindle.js");

pub fn kindle_href(app_origin: &str) -> String {
    let origin_literal = format!("{app_origin:?}");
    let program = format!("(()=>{{{KINDLE_SOURCE}\nhondanaRunKindle({origin_literal}, hondanaBrowserEnv());}})()");
    format!("javascript:{}", String::from(js_sys::encode_uri_component(&program)))
}
