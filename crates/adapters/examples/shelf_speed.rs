use std::io::Write;
use std::time::{Duration, Instant};

use hondana_adapters::{InMemoryRepository, library_from_json, library_to_json, parse_import};
use hondana_application::{LibraryRepository, import_holdings, view_groups};
use hondana_domain::{Grouping, Library, SortKey, Store, ViewQuery};

const BOOKS_PER_STORE: usize = 3000;
const SERIES: usize = 300;
const BUDGET_IMPORT: Duration = Duration::from_millis(120);
const BUDGET_SHOW: Duration = Duration::from_millis(120);
const BUDGET_SEARCH: Duration = Duration::from_millis(80);
const BUDGET_SAVE: Duration = Duration::from_millis(80);

fn place(n: usize) -> (usize, usize) {
    let series = n.checked_rem(SERIES).unwrap_or_default();
    let volume = n.checked_div(SERIES).unwrap_or_default().saturating_add(1);
    (series, volume)
}

fn kindle_payload() -> String {
    let items: Vec<String> = (0..BOOKS_PER_STORE)
        .map(|n| {
            let (series, volume) = place(n);
            format!(
                r#"{{"asin":"B{n:09}","title":"架空のシリーズ{series} {volume}","authors":"作者{series}","productUrl":"https://m.media-amazon.com/{n}.jpg","percentageRead":{}}}"#,
                series.checked_rem(100).unwrap_or_default()
            )
        })
        .collect();
    format!(
        r#"{{"format":"hondana-import","version":1,"store":"kindle","order":"recent","items":[{}]}}"#,
        items.join(",")
    )
}

fn kobo_payload() -> String {
    let items: Vec<String> = (0..BOOKS_PER_STORE)
        .map(|n| {
            let (series, volume) = place(n);
            format!(r#"{{"id":"k{n}","title":"架空のシリーズ{series}（{volume}）","authors":["作者{series}"]}}"#)
        })
        .collect();
    format!(
        r#"{{"format":"hondana-import","version":1,"store":"kobo","order":"recent","items":[{}]}}"#,
        items.join(",")
    )
}

fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let value = work();
    (value, start.elapsed())
}

fn main() {
    let mut out = std::io::stdout();
    let (kindle, kobo) = (kindle_payload(), kobo_payload());
    let mut repo = InMemoryRepository::new(Library::default());
    let ((), import_time) = timed(|| {
        for payload in [&kindle, &kobo] {
            if let Ok(found) = parse_import(payload) {
                let _count = import_holdings(&mut repo, found.store, found.holdings);
            }
        }
    });
    let shelf = |search: &str| ViewQuery {
        sort: SortKey::Recent,
        store: None,
        search: search.to_owned(),
        show_samples: true,
    };
    let (groups, show_time) = timed(|| view_groups(&repo, &shelf(""), Grouping::Series).unwrap_or_default());
    let (found, search_time) = timed(|| view_groups(&repo, &shelf("シリーズ12"), Grouping::Series).unwrap_or_default());
    let library = repo.load().unwrap_or_default();
    let (restored, save_time) = timed(|| library_from_json(&library_to_json(&library)));
    let books = library.count(Store::Kindle).saturating_add(library.count(Store::Kobo));
    let checks = [
        ("取り込み（両ストア）", import_time, BUDGET_IMPORT),
        ("一覧を作る", show_time, BUDGET_SHOW),
        ("検索", search_time, BUDGET_SEARCH),
        ("保存と読み戻し", save_time, BUDGET_SAVE),
    ];
    let _summary = writeln!(out, "{books}冊・{}まとまり・検索で{}件", groups.len(), found.len());
    let mut slow = false;
    for (name, took, budget) in checks {
        let mark = if took <= budget { "ok" } else { "遅い" };
        slow |= took > budget;
        let _written = writeln!(
            out,
            "{mark} {name}: {}ms（上限 {}ms）",
            took.as_millis(),
            budget.as_millis()
        );
    }
    if slow || restored.is_err() || groups.is_empty() {
        std::process::exit(1);
    }
}
