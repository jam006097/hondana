use hondana_adapters::desktop::{LOGIN_EVENT, LoginReport, MENU_CHECK_EVENT};
use hondana_adapters::presenter::Words;
use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;

const OPEN_STORE_WINDOW: &str = "open_store_window";
const COLLECT_FROM_STORE: &str = "collect_from_store";
const OPEN_IN_READER: &str = "open_in_reader";
const OPEN_KINDLE_BOOK: &str = "open_kindle_book";
const PREPARE_READER: &str = "prepare_reader";
const CHECK_LOGIN: &str = "check_login";
const OPEN_STORE_PAGE: &str = "open_store_page";
const CHECK_FOR_UPDATE: &str = "check_for_update";
const INSTALL_UPDATE: &str = "install_update";
const RUNNING_VERSION: &str = "plugin:app|version";
const NO_REPLY: &str = Words::NO_REPLY;

fn property(target: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(target, &JsValue::from_str(name))
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}

fn tauri_function(part: &str, name: &str) -> Option<Function> {
    let window = web_sys::window()?;
    let tauri = property(&window, "__TAURI__")?;
    let part = property(&tauri, part)?;
    property(&part, name)?.dyn_into::<Function>().ok()
}

fn invoke_function() -> Option<Function> {
    tauri_function("core", "invoke")
}

fn arguments(named: &[(&str, &str)]) -> Object {
    let args = Object::new();
    for (name, value) in named {
        let _set = Reflect::set(
            &args,
            &JsValue::from_str(name),
            &JsValue::from_str(value),
        );
    }
    args
}

async fn settle(reply: Result<JsValue, JsValue>) -> Result<JsValue, String> {
    let promise = Promise::resolve(&reply.map_err(|_| NO_REPLY.to_owned())?);
    JsFuture::from(promise).await.map_err(|error| {
        error.as_string().unwrap_or_else(|| NO_REPLY.to_owned())
    })
}

async fn call(
    command: &str,
    named: &[(&str, &str)],
) -> Result<JsValue, String> {
    let invoke = invoke_function().ok_or_else(|| NO_REPLY.to_owned())?;
    settle(invoke.call2(
        &JsValue::NULL,
        &JsValue::from_str(command),
        &arguments(named),
    ))
    .await
}

async fn call_without_arguments(command: &str) -> Result<JsValue, String> {
    let invoke = invoke_function().ok_or_else(|| NO_REPLY.to_owned())?;
    settle(invoke.call1(&JsValue::NULL, &JsValue::from_str(command))).await
}

pub async fn check_for_update() -> Result<Option<String>, String> {
    let reply = call_without_arguments(CHECK_FOR_UPDATE).await?;
    Ok(reply.as_string())
}

pub async fn running_version() -> Option<String> {
    call_without_arguments(RUNNING_VERSION)
        .await
        .ok()?
        .as_string()
}

fn listen(event: &str, heard: impl Fn(JsValue) + 'static) {
    let Some(listen) = tauri_function("event", "listen") else {
        return;
    };
    let heard = Closure::<dyn Fn(JsValue)>::new(heard).into_js_value();
    let name = JsValue::from_str(event);
    let _listening = listen.call2(&JsValue::NULL, &name, &heard);
}

pub fn on_menu_check(chosen: impl Fn() + 'static) {
    listen(MENU_CHECK_EVENT, move |_| chosen());
}

pub fn on_login_report(heard: impl Fn(LoginReport) + 'static) {
    listen(LOGIN_EVENT, move |event| {
        let payload = property(&event, "payload");
        let told = payload.and_then(|payload| payload.as_string());
        if let Some(report) = told.as_deref().and_then(LoginReport::parse) {
            heard(report);
        }
    });
}

pub async fn install_update() -> Result<(), String> {
    call_without_arguments(INSTALL_UPDATE).await.map(|_| ())
}

pub async fn open_store_window(store_code: &str) -> Result<(), String> {
    call(OPEN_STORE_WINDOW, &[("store", store_code)])
        .await
        .map(|_| ())
}

pub async fn collect_from_store(store_code: &str) -> Result<String, String> {
    call(COLLECT_FROM_STORE, &[("store", store_code)])
        .await?
        .as_string()
        .ok_or_else(|| NO_REPLY.to_owned())
}

pub async fn open_kindle_book(url: &str) -> Result<(), String> {
    call(OPEN_KINDLE_BOOK, &[("url", url)]).await.map(|_| ())
}

pub async fn prepare_reader(store_code: &str) {
    let _ready = call(PREPARE_READER, &[("store", store_code)]).await;
}

pub async fn check_login(store_code: &str) {
    let _asked = call(CHECK_LOGIN, &[("store", store_code)]).await;
}

pub async fn open_in_reader(
    store_code: &str,
    book_id: &str,
) -> Result<(), String> {
    call(OPEN_IN_READER, &[("store", store_code), ("id", book_id)])
        .await
        .map(|_| ())
}

pub fn open_store_page(url: &str) {
    let Some(invoke) = invoke_function() else {
        return;
    };
    let _pending = invoke.call2(
        &JsValue::NULL,
        &JsValue::from_str(OPEN_STORE_PAGE),
        &arguments(&[("url", url)]),
    );
}
