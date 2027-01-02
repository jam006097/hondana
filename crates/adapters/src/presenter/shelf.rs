use hondana_domain::{
    Author, Bundle, Holding, Library, NextRead, Percent, ShelfEntry,
    ShelfGroup, Store, StoreItemId,
};

use crate::store_code::store_code;

const SAMPLE_MARK: &str = "サンプル";
const READ_UP_TO: &str = "まで読んだ";
const SEE_SERIES: &str = "シリーズの本を見る";
const STACKED_COVERS: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LinkModel {
    pub label: String,
    pub store_name: &'static str,
    pub href: String,
    pub css_class: &'static str,
    pub store: Store,
    pub item_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BookCardModel {
    pub title: String,
    pub authors: String,
    pub cover_src: Option<String>,
    pub progress: Option<String>,
    pub sample_mark: Option<&'static str>,
    pub links: Vec<LinkModel>,
    pub spoken: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StoreCountModel {
    pub label: String,
    pub css_class: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NextReadModel {
    pub label: String,
    pub spoken: String,
    pub link: LinkModel,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BundleModel {
    pub key: String,
    pub name: String,
    pub count_label: String,
    pub authors: String,
    pub summary: String,
    pub stores: Vec<StoreCountModel>,
    pub covers: Vec<String>,
    pub cards: Vec<BookCardModel>,
    pub missing: Option<String>,
    pub spoken: String,
    pub next: Option<Box<NextReadModel>>,
    pub by_hand: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ShelfItemModel {
    Book(BookCardModel),
    Bundle(BundleModel),
}

fn store_class(store: Store) -> &'static str {
    match store {
        Store::Kindle => "badge kindle",
        Store::Kobo => "badge kobo",
        Store::Honto => "badge honto",
    }
}

fn open_words(store: Store, holding: &Holding) -> String {
    match (store, holding.percent_read()) {
        (Store::Kindle, Some(percent)) => {
            format!("Kindleで開く（{}%）", percent.value())
        }
        (Store::Kindle, None) => String::from("Kindleで開く"),
        (Store::Kobo, _) => String::from("楽天Koboで開く"),
        (Store::Honto, _) => String::from("hontoで開く"),
    }
}

fn link_model(title: &str, holding: &Holding) -> LinkModel {
    let store = holding.store();
    LinkModel {
        label: format!("{title}を{}", open_words(store, holding)),
        store_name: store.label(),
        store,
        item_id: holding.item_id().as_str().to_owned(),
        href: holding.open_url().as_str().to_owned(),
        css_class: store_class(store),
    }
}

fn author_names(entry: &ShelfEntry) -> String {
    let names: Vec<&str> = entry.authors().iter().map(Author::as_str).collect();
    names.join("、")
}

fn reading_progress(entry: &ShelfEntry) -> Option<String> {
    let furthest = entry
        .holdings()
        .iter()
        .filter_map(Holding::percent_read)
        .map(Percent::value)
        .max()?;
    Some(format!("{furthest}%"))
}

fn spoken_card(entry: &ShelfEntry, title: &str, authors: &str) -> String {
    let progress = reading_progress(entry).map(|p| format!("{p}{READ_UP_TO}"));
    let sample = entry.is_sample().then(|| SAMPLE_MARK.to_owned());
    let mut parts = vec![title.to_owned()];
    parts.extend((!authors.is_empty()).then(|| authors.to_owned()));
    parts.extend(progress);
    parts.extend(sample);
    let store = entry.holdings().first().map_or_else(String::new, |first| {
        format!("。{}で開く", first.store().label())
    });
    format!("{}{store}", parts.join("、"))
}

pub fn card_model(entry: &ShelfEntry) -> BookCardModel {
    let title = entry.title().as_str();
    let authors = author_names(entry);
    BookCardModel {
        title: title.to_owned(),
        spoken: spoken_card(entry, title, &authors),
        authors,
        cover_src: entry.cover_url().map(|url| url.as_str().to_owned()),
        progress: reading_progress(entry),
        sample_mark: entry.is_sample().then_some(SAMPLE_MARK),
        links: entry
            .holdings()
            .iter()
            .map(|holding| link_model(title, holding))
            .collect(),
    }
}

fn store_counts(bundle: &Bundle) -> Vec<StoreCountModel> {
    Store::ALL
        .into_iter()
        .map(|store| (store, bundle.count(store)))
        .filter(|(_, count)| *count > 0)
        .map(|(store, count)| StoreCountModel {
            label: format!("{} {count}冊", store.label()),
            css_class: store_class(store),
        })
        .collect()
}

const MISSING_LISTED: usize = 5;
const ARRIVALS_SHOWN: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrivalsModel {
    pub heading: String,
    pub cards: Vec<BookCardModel>,
}

fn holds(entry: &ShelfEntry, store: Store, item: &StoreItemId) -> bool {
    entry
        .holdings()
        .iter()
        .any(|h| h.store() == store && h.item_id() == item)
}

pub fn arrivals(
    entries: &[ShelfEntry],
    came: &[(Store, StoreItemId)],
) -> Option<ArrivalsModel> {
    let mut found: Vec<&ShelfEntry> = Vec::new();
    for (store, item) in came {
        let entry = entries.iter().find(|e| holds(e, *store, item));
        if let Some(entry) = entry.filter(|e| !found.contains(e)) {
            found.push(entry);
        }
    }
    (!found.is_empty()).then(|| ArrivalsModel {
        heading: format!("新しく入った本（{}冊）", found.len()),
        cards: found
            .into_iter()
            .take(ARRIVALS_SHOWN)
            .map(card_model)
            .collect(),
    })
}
pub const RECENT_ROW_LIMIT: usize = 8;

pub fn recent_row(entries: &[ShelfEntry]) -> Vec<BookCardModel> {
    let mut placed: Vec<&ShelfEntry> = entries
        .iter()
        .filter(|e| e.recent_rank().is_some())
        .collect();
    placed.sort_by_key(|e| e.recent_rank());
    placed
        .into_iter()
        .take(RECENT_ROW_LIMIT)
        .map(card_model)
        .collect()
}

pub fn missing_volumes_text(missing: &[u32]) -> Option<String> {
    if missing.is_empty() {
        return None;
    }
    let listed: Vec<String> = missing
        .iter()
        .take(MISSING_LISTED)
        .map(u32::to_string)
        .collect();
    let names = listed.join("・");
    Some(if missing.len() > MISSING_LISTED {
        format!("{names}巻など{}冊が抜けています", missing.len())
    } else {
        format!("{names}巻が抜けています")
    })
}

fn bundle_count_label(bundle: &Bundle) -> String {
    match (bundle.owned_count(), bundle.sample_count()) {
        (owned, 0) => format!("{owned}冊"),
        (0, samples) => format!("{SAMPLE_MARK} {samples}冊"),
        (owned, samples) => format!("{owned}冊＋{SAMPLE_MARK} {samples}"),
    }
}

fn next_read_model(bundle: &Bundle) -> Option<NextReadModel> {
    let (entry, going_on) = match bundle.next_to_read()? {
        NextRead::Continue(entry) => (entry, true),
        NextRead::Next(entry) => (entry, false),
    };
    let number = entry.series().volume()?.whole_number()?;
    let label = if going_on {
        format!("{number}巻の続きを開く")
    } else {
        format!("{number}巻を開く")
    };
    let link = link_model(entry.title().as_str(), entry.holdings().first()?);
    Some(NextReadModel {
        spoken: format!("{}の{label}", bundle.name()),
        label,
        link,
    })
}

fn spoken_bundle(name: &str, summary: &str, missing: Option<&str>) -> String {
    let gap = missing.map_or_else(String::new, |text| format!("、{text}"));
    format!("{name}、{summary}{gap}。{SEE_SERIES}")
}

fn bundle_model(
    bundle: &Bundle,
    authors: String,
    missing: Option<String>,
) -> ShelfItemModel {
    let count_label = bundle_count_label(bundle);
    let summary = if authors.is_empty() {
        count_label.clone()
    } else {
        format!("{count_label}・{authors}")
    };
    let covers = bundle.entries().iter().filter_map(ShelfEntry::cover_url);
    ShelfItemModel::Bundle(BundleModel {
        key: format!("{}\n{authors}", bundle.name()),
        name: bundle.name().to_owned(),
        count_label,
        authors,
        summary: summary.clone(),
        stores: store_counts(bundle),
        covers: covers
            .take(STACKED_COVERS)
            .map(|url| url.as_str().to_owned())
            .collect(),
        cards: bundle.entries().iter().map(card_model).collect(),
        spoken: spoken_bundle(bundle.name(), &summary, missing.as_deref()),
        missing,
        next: None,
        by_hand: bundle.by_hand(),
    })
}

fn series_model(bundle: &Bundle) -> ShelfItemModel {
    let authors = bundle
        .entries()
        .first()
        .map_or_else(String::new, author_names);
    let missing = missing_volumes_text(&bundle.missing_volumes());
    let mut item = bundle_model(bundle, authors, missing);
    if let ShelfItemModel::Bundle(model) = &mut item {
        model.next = next_read_model(bundle).map(Box::new);
    }
    item
}

pub fn find_bundle<'a>(
    items: &'a [ShelfItemModel],
    key: &str,
) -> Option<&'a BundleModel> {
    items.iter().find_map(|item| match item {
        ShelfItemModel::Bundle(bundle) if bundle.key == key => Some(bundle),
        ShelfItemModel::Bundle(_) | ShelfItemModel::Book(_) => None,
    })
}

pub fn shelf_item_model(group: &ShelfGroup) -> ShelfItemModel {
    match group {
        ShelfGroup::Single(entry) => ShelfItemModel::Book(card_model(entry)),
        ShelfGroup::Series(bundle) => series_model(bundle),
        ShelfGroup::Author(bundle) => bundle_model(bundle, String::new(), None),
    }
}

pub fn shown_books(items: &[ShelfItemModel]) -> usize {
    items
        .iter()
        .map(|item| match item {
            ShelfItemModel::Book(_) => 1,
            ShelfItemModel::Bundle(bundle) => bundle.cards.len(),
        })
        .sum()
}

fn sample_count_text(library: &Library) -> Option<String> {
    let samples = library.sample_count();
    (samples > 0).then(|| format!("{SAMPLE_MARK} {samples}冊"))
}

pub fn samples_toggle_label(library: &Library) -> Option<String> {
    let samples = library.sample_count();
    (samples > 0).then(|| format!("サンプルも表示 {samples}"))
}

pub fn counts_text(library: &Library, shown: usize) -> String {
    Store::ALL
        .into_iter()
        .filter(|store| library.count(*store) > 0)
        .map(|store| format!("{} {}冊", store.label(), library.count(store)))
        .chain(sample_count_text(library))
        .chain(std::iter::once(format!("表示 {shown}冊")))
        .collect::<Vec<_>>()
        .join("・")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreFilterModel {
    pub value: &'static str,
    pub label: String,
    pub store: Option<Store>,
}

pub fn store_filters(library: &Library) -> Vec<StoreFilterModel> {
    let all = StoreFilterModel {
        value: "all",
        label: String::from("すべて"),
        store: None,
    };
    let per_store = Store::ALL
        .into_iter()
        .filter(|store| library.count(*store) > 0)
        .map(|store| StoreFilterModel {
            value: store_code(store),
            label: format!("{} {}", store.label(), library.count(store)),
            store: Some(store),
        });
    std::iter::once(all).chain(per_store).collect()
}

#[must_use]
pub fn store_choice_in(
    chosen: Option<Store>,
    filters: &[StoreFilterModel],
) -> Option<Store> {
    chosen.filter(|store| filters.iter().any(|f| f.store == Some(*store)))
}

#[must_use]
pub fn gaps_toggle_label(series_with_gaps: usize) -> Option<String> {
    (series_with_gaps > 0)
        .then(|| format!("抜けのあるシリーズ（{series_with_gaps}）"))
}
