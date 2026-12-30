use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

const READ_LOCAL_LIBRARIES: &str = "read_local_libraries";
const OPEN_STORE_PAGE: &str = "open_store_page";

fn property(target: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(target, &JsValue::from_str(name))
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}

fn invoke_function() -> Option<Function> {
    let window = web_sys::window()?;
    let tauri = property(&window, "__TAURI__")?;
    let core = property(&tauri, "core")?;
    property(&core, "invoke")?.dyn_into::<Function>().ok()
}

pub fn is_desktop() -> bool {
    invoke_function().is_some()
}

pub async fn read_local_libraries() -> Option<String> {
    let invoke = invoke_function()?;
    let reply = invoke
        .call1(&JsValue::NULL, &JsValue::from_str(READ_LOCAL_LIBRARIES))
        .ok()?;
    let promise = Promise::resolve(&reply);
    JsFuture::from(promise).await.ok()?.as_string()
}

pub fn open_store_page(url: &str) {
    let Some(invoke) = invoke_function() else { return };
    let args = Object::new();
    if Reflect::set(&args, &JsValue::from_str("url"), &JsValue::from_str(url)).is_ok() {
        let _pending = invoke.call2(&JsValue::NULL, &JsValue::from_str(OPEN_STORE_PAGE), &args);
    }
}
