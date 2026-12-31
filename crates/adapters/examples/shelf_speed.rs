use std::io::Write;
use std::time::{Duration, Instant};

use hondana_adapters::{
    InMemoryRepository, library_from_json, library_to_json, parse_import,
};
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

fn payload(store: &str, item: impl Fn(usize) -> String) -> String {
    let items: Vec<String> = (0..BOOKS_PER_STORE).map(item).collect();
    let head = r#""format":"hondana-import","version":1,"order":"recent""#;
    let items = items.join(",");
    format!(r#"{{{head},"store":"{store}","items":[{items}]}}"#)
}

fn kindle_item(n: usize) -> String {
    let (series, volume) = place(n);
    let percent = series.checked_rem(100).unwrap_or_default();
    format!(
        r#"{{"asin":"B{n:09}",
        "title":"架空のシリーズ{series} {volume}",
        "authors":"作者{series}",
        "productUrl":"https://m.media-amazon.com/{n}.jpg",
        "percentageRead":{percent}}}"#
    )
}

fn kobo_item(n: usize) -> String {
    let (series, volume) = place(n);
    format!(
        r#"{{"id":"k{n}",
        "title":"架空のシリーズ{series}（{volume}）",
        "authors":["作者{series}"]}}"#
    )
}

fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let value = work();
    (value, start.elapsed())
}

struct Lap {
    name: &'static str,
    took: Duration,
    budget: Duration,
}

impl Lap {
    fn in_time(&self) -> bool {
        self.took <= self.budget
    }

    fn line(&self) -> String {
        let mark = if self.in_time() { "ok" } else { "遅い" };
        let (took, budget) = (self.took.as_millis(), self.budget.as_millis());
        format!("{mark} {}: {took}ms（上限 {budget}ms）", self.name)
    }
}

fn lap<T>(
    name: &'static str,
    budget: Duration,
    work: impl FnOnce() -> T,
) -> (T, Lap) {
    let (value, took) = timed(work);
    (value, Lap { name, took, budget })
}

fn import_both(kindle: &str, kobo: &str) -> InMemoryRepository {
    let mut repo = InMemoryRepository::new(Library::default());
    for payload in [kindle, kobo] {
        if let Ok(found) = parse_import(payload) {
            let _count =
                import_holdings(&mut repo, found.store, found.holdings);
        }
    }
    repo
}

fn groups(repo: &InMemoryRepository, search: &str) -> usize {
    let query = ViewQuery {
        sort: SortKey::Recent,
        store: None,
        search: search.to_owned(),
        show_samples: true,
    };
    view_groups(repo, &query, Grouping::Series)
        .unwrap_or_default()
        .len()
}

fn report(summary: String, laps: &[Lap]) {
    let lines = laps.iter().map(Lap::line);
    let report: Vec<String> = [summary].into_iter().chain(lines).collect();
    let _written = writeln!(std::io::stdout(), "{}", report.join("\n"));
}

fn main() {
    let kindle = payload("kindle", kindle_item);
    let kobo = payload("kobo", kobo_item);
    let (repo, import) =
        lap("取り込み（両ストア）", BUDGET_IMPORT, || {
            import_both(&kindle, &kobo)
        });
    let (shown, show) =
        lap("一覧を作る", BUDGET_SHOW, || groups(&repo, ""));
    let (found, search) =
        lap("検索", BUDGET_SEARCH, || groups(&repo, "シリーズ12"));
    let library = repo.load().unwrap_or_default();
    let (restored, save) = lap("保存と読み戻し", BUDGET_SAVE, || {
        library_from_json(&library_to_json(&library))
    });
    let books: usize =
        Store::ALL.map(|store| library.count(store)).iter().sum();
    let laps = [import, show, search, save];
    let summary = format!("{books}冊・{shown}まとまり・検索で{found}件");
    report(summary, &laps);
    let complete = books == BOOKS_PER_STORE.saturating_mul(2);
    let works = complete && shown > 0 && found > 0 && restored.is_ok();
    if !(works && laps.iter().all(Lap::in_time)) {
        std::process::exit(1);
    }
}
