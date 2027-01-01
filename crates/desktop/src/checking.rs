pub const UNREACHABLE_CHECK: &str = "HONDANA_LIVE_CHECK_UNREACHABLE";
pub const UPDATE_CHECK: &str = "HONDANA_UPDATE_CHECK";
pub const MENU_CHECK: &str = "HONDANA_PRESS_MENU";
const SIGNED_OUT_CHECK: &str = "HONDANA_LIVE_CHECK_SIGNED_OUT";

pub fn checking(what: &str) -> bool {
    cfg!(debug_assertions) && std::env::var_os(what).is_some()
}

pub fn starts_signed_out() -> bool {
    checking(SIGNED_OUT_CHECK)
}
