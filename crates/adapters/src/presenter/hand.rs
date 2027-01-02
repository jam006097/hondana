use hondana_domain::{Store, StoreItemId};

use super::shelf::{BookCardModel, ShelfItemModel};
use crate::store_code::store_code;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinChoice {
    pub value: String,
    pub name: String,
    pub label: String,
    pub books: Vec<(Store, StoreItemId)>,
}

#[must_use]
pub fn card_books(card: &BookCardModel) -> Vec<(Store, StoreItemId)> {
    card.links
        .iter()
        .filter_map(|link| {
            let id = StoreItemId::parse(&link.item_id).ok()?;
            Some((link.store, id))
        })
        .collect()
}

fn all_books(cards: &[BookCardModel]) -> Vec<(Store, StoreItemId)> {
    cards.iter().flat_map(card_books).collect()
}

fn choice_value(books: &[(Store, StoreItemId)]) -> String {
    books.first().map_or_else(String::new, |(store, id)| {
        format!("{}:{}", store_code(*store), id.as_str())
    })
}

fn join_choice(item: &ShelfItemModel) -> JoinChoice {
    let (name, label, books) = match item {
        ShelfItemModel::Book(card) => {
            (card.title.clone(), card.title.clone(), card_books(card))
        }
        ShelfItemModel::Bundle(bundle) => (
            bundle.name.clone(),
            format!("{}（{}冊）", bundle.name, bundle.cards.len()),
            all_books(&bundle.cards),
        ),
    };
    JoinChoice {
        value: choice_value(&books),
        name,
        label,
        books,
    }
}

#[must_use]
pub fn join_choices(items: &[ShelfItemModel], except: &str) -> Vec<JoinChoice> {
    items
        .iter()
        .filter(|item| match item {
            ShelfItemModel::Bundle(bundle) => bundle.key != except,
            ShelfItemModel::Book(_) => true,
        })
        .map(join_choice)
        .collect()
}

fn taken(items: &[ShelfItemModel], name: &str) -> bool {
    items.iter().any(|item| match item {
        ShelfItemModel::Bundle(bundle) => bundle.name == name,
        ShelfItemModel::Book(_) => false,
    })
}

#[must_use]
pub fn split_name(items: &[ShelfItemModel], name: &str) -> String {
    (2..=items.len().saturating_add(2))
        .map(|n| format!("{name}（その{n}）"))
        .find(|candidate| !taken(items, candidate))
        .unwrap_or_else(|| name.to_owned())
}

#[must_use]
pub fn pick_label(title: &str) -> String {
    format!("{title}を選ぶ")
}

#[must_use]
pub fn edit_grouping_label(editing: bool) -> &'static str {
    if editing {
        "直し終わる"
    } else {
        "まとめ方を直す"
    }
}

#[must_use]
pub fn shelf_choices(items: &[ShelfItemModel]) -> Vec<JoinChoice> {
    items.iter().map(join_choice).collect()
}

#[must_use]
pub fn series_name_for(picked: &[JoinChoice]) -> String {
    picked
        .iter()
        .find(|choice| choice.label != choice.name)
        .or_else(|| picked.first())
        .map_or_else(String::new, |choice| choice.name.clone())
}

#[must_use]
pub fn series_name_from(typed: &str) -> Option<String> {
    let name = typed.trim();
    (!name.is_empty()).then(|| name.to_owned())
}
