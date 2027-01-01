use hondana_adapters::presenter::{
    Focus, KeyAction, Keys, Tile, key_action, may_act,
};
use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Element, FocusOptions, HtmlElement, HtmlInputElement, KeyboardEvent,
    ScrollIntoViewOptions, ScrollLogicalPosition,
};

use super::series::OpenedSeries;

const TILES: &str = ".recent-row a.open-cover, .shelf a.open-cover, \
    .shelf .bundle-open";
const SEARCH: &str = "input[type=\"search\"]";

fn shown(element: &Element) -> bool {
    matches!(element.closest("[hidden]"), Ok(None))
}

fn shown_tiles() -> Vec<HtmlElement> {
    let Ok(found) = document().query_selector_all(TILES) else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|n| found.item(n))
        .filter_map(|node| node.dyn_into::<HtmlElement>().ok())
        .filter(|tile| shown(tile))
        .collect()
}

fn tile_box(tile: &HtmlElement) -> Tile {
    let place = tile.closest("li").ok().flatten();
    let rect = place.map_or_else(
        || tile.get_bounding_client_rect(),
        |item| item.get_bounding_client_rect(),
    );
    Tile {
        left: rect.left(),
        top: rect.top(),
        width: rect.width(),
        height: rect.height(),
    }
}

fn focus_among(tiles: &[HtmlElement]) -> Focus {
    let active = document().active_element();
    let tile = active.as_ref().and_then(|element| {
        tiles
            .iter()
            .position(|tile| tile.is_same_node(Some(element)))
    });
    let tag = active.map_or_else(String::new, |element| element.tag_name());
    Focus::of(&tag, tile)
}

fn choose(tile: &HtmlElement) {
    let quiet = FocusOptions::new();
    quiet.set_prevent_scroll(true);
    let _focused = tile.focus_with_options(&quiet);
    let near = ScrollIntoViewOptions::new();
    near.set_block(ScrollLogicalPosition::Nearest);
    near.set_inline(ScrollLogicalPosition::Nearest);
    tile.scroll_into_view_with_scroll_into_view_options(&near);
}

fn focus_search() {
    let field = document().query_selector(SEARCH).ok().flatten();
    if let Some(search) =
        field.and_then(|f| f.dyn_into::<HtmlInputElement>().ok())
    {
        let _focused = search.focus();
        search.select();
    }
}

fn find_books(opened: OpenedSeries) {
    if opened.is_open() {
        opened.close();
        set_timeout(focus_search, std::time::Duration::ZERO);
    } else {
        focus_search();
    }
}

fn act(event: &KeyboardEvent, opened: OpenedSeries) {
    let key = event.key();
    let keys = Keys {
        key: &key,
        command: event.meta_key(),
        held: event.ctrl_key() || event.alt_key() || event.shift_key(),
        composing: event.is_composing(),
    };
    if !may_act(keys) {
        return;
    }
    let tiles = shown_tiles();
    let boxes: Vec<Tile> = tiles.iter().map(tile_box).collect();
    match key_action(keys, focus_among(&tiles), &boxes) {
        Some(KeyAction::FindBooks) => {
            event.prevent_default();
            find_books(opened);
        }
        Some(KeyAction::Choose(n)) => {
            event.prevent_default();
            tiles.get(n).into_iter().for_each(choose);
        }
        None => {}
    }
}

pub(super) fn listen_for_keys(opened: OpenedSeries) {
    let keys = window_event_listener(ev::keydown, move |event| {
        act(&event, opened);
    });
    on_cleanup(move || keys.remove());
}
