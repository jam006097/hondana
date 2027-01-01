use hondana_domain::{HandGrouping, Placement, Store, StoreItemId};
use serde::{Deserialize, Serialize};

use crate::store_code::{store_code, store_from_code};

const HAND_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct StoredHand {
    version: u32,
    placed: Vec<StoredPlacement>,
}

#[derive(Serialize, Deserialize)]
struct StoredPlacement {
    store: String,
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    into: Option<String>,
}

fn to_stored(book: &(Store, StoreItemId), at: &Placement) -> StoredPlacement {
    let into = match at {
        Placement::Alone => None,
        Placement::Into(name) => Some(name.clone()),
    };
    StoredPlacement {
        store: store_code(book.0).to_owned(),
        id: book.1.as_str().to_owned(),
        into,
    }
}

fn restore(hand: &mut HandGrouping, stored: StoredPlacement) {
    let Some(store) = store_from_code(&stored.store) else {
        return;
    };
    let Ok(id) = StoreItemId::parse(&stored.id) else {
        return;
    };
    let at = stored.into.map_or(Placement::Alone, Placement::Into);
    hand.place([(store, id)], &at);
}

#[must_use]
pub fn hand_to_json(hand: &HandGrouping) -> String {
    let placed = hand
        .placements()
        .map(|(book, at)| to_stored(book, at))
        .collect();
    serde_json::to_string(&StoredHand {
        version: HAND_VERSION,
        placed,
    })
    .unwrap_or_default()
}

#[must_use]
pub fn hand_from_json(json: &str) -> HandGrouping {
    let mut hand = HandGrouping::default();
    let Ok(stored) = serde_json::from_str::<StoredHand>(json) else {
        return hand;
    };
    if stored.version == HAND_VERSION {
        for placement in stored.placed {
            restore(&mut hand, placement);
        }
    }
    hand
}
