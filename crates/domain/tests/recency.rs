#![allow(clippy::unwrap_used)]

use hondana_domain::{Holding, Library, Store, StoreItemId, ViewQuery};
use hondana_testkit::{honto, kindle, kobo};

fn kindle_order(titles: &[&str]) -> Vec<Holding> {
    (0..)
        .zip(titles)
        .map(|(rank, title)| kindle(title, title).recent(rank).build().unwrap())
        .collect()
}

fn titles(library: &Library) -> Vec<String> {
    library
        .view(&ViewQuery::default())
        .iter()
        .map(|entry| entry.title().as_str().to_owned())
        .collect()
}

fn id(raw: &str) -> StoreItemId {
    StoreItemId::parse(raw).unwrap()
}

fn shelf_of_three_stores() -> Library {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, kindle_order(&["K1", "K2", "K3"]));
    library.replace_store(
        Store::Kobo,
        vec![kobo("r1", "R1").recent(0).build().unwrap()],
    );
    library
        .replace_store(Store::Honto, vec![honto("1", "H1").build().unwrap()]);
    library
}

#[test]
fn a_book_opened_in_the_app_comes_first_whatever_its_store() {
    let mut library = shelf_of_three_stores();
    assert_eq!(titles(&library), ["K1", "R1", "K2", "K3", "H1"]);
    assert!(library.mark_opened(Store::Honto, &id("1")));
    assert_eq!(titles(&library), ["H1", "K1", "R1", "K2", "K3"]);
    assert!(library.mark_opened(Store::Kindle, &id("K3")));
    assert_eq!(titles(&library), ["K3", "H1", "K1", "R1", "K2"]);
}

#[test]
fn opening_a_book_that_is_not_on_the_shelf_changes_nothing() {
    let mut library = shelf_of_three_stores();
    let before = library.clone();
    assert!(!library.mark_opened(Store::Kobo, &id("K1")));
    assert_eq!(library, before);
}

#[test]
fn reading_a_store_again_in_the_same_order_keeps_the_book_just_opened_first() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Honto, &id("1"));
    library.replace_store(Store::Kindle, kindle_order(&["K1", "K2", "K3"]));
    library
        .replace_store(Store::Honto, vec![honto("1", "H1").build().unwrap()]);
    assert_eq!(titles(&library), ["H1", "K1", "R1", "K2", "K3"]);
}

#[test]
fn books_read_on_another_device_move_ahead_in_the_order_the_store_gives() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Honto, &id("1"));
    library.replace_store(Store::Kindle, kindle_order(&["K1", "K3", "K2"]));
    assert_eq!(titles(&library), ["K1", "K3", "H1", "R1", "K2"]);
}

#[test]
fn a_new_book_takes_the_place_the_store_gives_it() {
    let mut library = shelf_of_three_stores();
    library.replace_store(
        Store::Kindle,
        kindle_order(&["K1", "N1", "K2", "K3", "N2"]),
    );
    let kindle_only: Vec<String> = titles(&library)
        .into_iter()
        .filter(|title| title.starts_with(['K', 'N']))
        .collect();
    assert_eq!(kindle_only, ["K1", "N1", "K2", "K3", "N2"]);
}

#[test]
fn a_new_book_at_the_very_front_comes_first() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Honto, &id("1"));
    library
        .replace_store(Store::Kindle, kindle_order(&["N1", "K1", "K2", "K3"]));
    let place = |title: &str| titles(&library).iter().position(|t| t == title);
    assert!(place("N1") < place("K1"));
    assert_eq!(place("H1"), Some(0));
}

#[test]
fn a_list_read_before_the_book_was_opened_does_not_undo_the_opening() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Honto, &id("1"));
    library.mark_opened(Store::Kindle, &id("K3"));
    let opened = titles(&library);
    assert_eq!(opened, ["K3", "H1", "K1", "R1", "K2"]);
    library.refresh_known(Store::Kindle, &kindle_order(&["K1", "K2", "K3"]));
    assert_eq!(titles(&library), opened);
    library.replace_store(Store::Kindle, kindle_order(&["K1", "K2", "K3"]));
    assert_eq!(titles(&library), opened);
}

#[test]
fn a_store_catching_up_with_an_opening_does_not_move_the_book_again() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Kindle, &id("K3"));
    library.mark_opened(Store::Honto, &id("1"));
    library.refresh_known(Store::Kindle, &kindle_order(&["K3", "K1", "K2"]));
    assert_eq!(titles(&library), ["H1", "K3", "K1", "R1", "K2"]);
}

#[test]
fn after_the_store_caught_up_reading_elsewhere_counts_again() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Kindle, &id("K3"));
    library.refresh_known(Store::Kindle, &kindle_order(&["K3", "K1", "K2"]));
    library.refresh_known(Store::Kindle, &kindle_order(&["K1", "K3", "K2"]));
    library.mark_opened(Store::Honto, &id("1"));
    library.refresh_known(Store::Kindle, &kindle_order(&["K3", "K1", "K2"]));
    assert_eq!(titles(&library).first().map(String::as_str), Some("K3"));
}

#[test]
fn a_book_opened_here_stays_ahead_of_one_read_elsewhere_before_it() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Kindle, &id("K3"));
    library.refresh_known(Store::Kindle, &kindle_order(&["K3", "K2", "K1"]));
    assert_eq!(titles(&library), ["K3", "K2", "K1", "R1", "H1"]);
}

#[test]
fn accepting_new_books_does_not_undo_what_was_opened_while_asking() {
    let mut library = shelf_of_three_stores();
    let found = kindle_order(&["K1", "N1", "K2", "K3"]);
    library.refresh_known(Store::Kindle, &found);
    library.mark_opened(Store::Kindle, &id("K3"));
    library.replace_store(Store::Kindle, found);
    assert_eq!(titles(&library), ["K3", "K1", "R1", "N1", "K2", "H1"]);
}

#[test]
fn the_first_list_of_a_store_comes_behind_books_opened_here() {
    let mut library = Library::default();
    library.replace_store(Store::Honto, vec![honto("1", "Z").build().unwrap()]);
    library.mark_opened(Store::Honto, &id("1"));
    library.replace_store(Store::Kindle, kindle_order(&["A", "B"]));
    assert_eq!(titles(&library), ["Z", "A", "B"]);
}

#[test]
fn a_quiet_reading_updates_the_order_without_adding_or_removing_books() {
    let mut library = shelf_of_three_stores();
    library.refresh_known(Store::Kindle, &kindle_order(&["K2", "N1", "K1"]));
    assert_eq!(titles(&library), ["K2", "K1", "R1", "K3", "H1"]);
}

#[test]
fn a_quiet_reading_updates_the_progress_of_known_books() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![kindle("K1", "本").percent(3).build().unwrap()],
    );
    library.refresh_known(
        Store::Kindle,
        &[kindle("K1", "本").percent(40).build().unwrap()],
    );
    let percent = library
        .holdings(Store::Kindle)
        .first()
        .and_then(Holding::percent_read);
    assert_eq!(percent.map(hondana_domain::Percent::value), Some(40));
}

#[test]
fn a_store_without_any_reading_order_keeps_its_books_at_the_end() {
    let mut library = shelf_of_three_stores();
    library.refresh_known(Store::Honto, &[honto("1", "H1").build().unwrap()]);
    assert_eq!(titles(&library).last().map(String::as_str), Some("H1"));
}

#[test]
fn a_book_read_elsewhere_before_two_openings_stays_behind_both() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Kindle, &id("K3"));
    library.mark_opened(Store::Honto, &id("1"));
    library.refresh_known(Store::Kindle, &kindle_order(&["K3", "K2", "K1"]));
    assert_eq!(titles(&library), ["H1", "K3", "K2", "K1", "R1"]);
}

#[test]
fn an_opening_missing_from_one_list_is_put_right_by_the_next() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Kindle, &id("K3"));
    library.refresh_known(Store::Kindle, &kindle_order(&["K2", "K1", "K3"]));
    library.refresh_known(Store::Kindle, &kindle_order(&["K3", "K2", "K1"]));
    assert_eq!(titles(&library), ["K3", "K2", "K1", "R1", "H1"]);
}

#[test]
fn a_book_missing_from_one_list_does_not_look_just_read_when_it_returns() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Honto, &id("1"));
    let before = titles(&library);
    library.refresh_known(Store::Kindle, &kindle_order(&["K1", "K3"]));
    library.refresh_known(Store::Kindle, &kindle_order(&["K1", "K2", "K3"]));
    assert_eq!(titles(&library), before);
}

#[test]
fn an_old_opening_far_down_does_not_push_down_the_first_list_of_a_store() {
    let mut library = Library::default();
    library
        .replace_store(Store::Honto, vec![honto("1", "old").build().unwrap()]);
    library.mark_opened(Store::Honto, &id("1"));
    library.replace_store(Store::Kindle, kindle_order(&["A", "B"]));
    library.refresh_known(Store::Kindle, &kindle_order(&["B", "A"]));
    library.replace_store(
        Store::Kobo,
        vec![kobo("R", "R").recent(0).build().unwrap()],
    );
    let place = |title: &str| titles(&library).iter().position(|t| t == title);
    assert!(place("R") < place("old"));
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33).checked_rem(sides).unwrap()).unwrap()
    }
}

struct StoreSide {
    store: Store,
    books: [&'static str; 4],
    read: Vec<&'static str>,
    told: Vec<&'static str>,
}

impl StoreSide {
    fn new(store: Store, books: [&'static str; 4]) -> Self {
        Self {
            store,
            books,
            read: books.to_vec(),
            told: books.to_vec(),
        }
    }

    fn catch_up(&mut self) {
        self.told.clone_from(&self.read);
    }

    fn list(&self) -> Vec<Holding> {
        (0..)
            .zip(&self.told)
            .map(|(place, id)| {
                match self.store {
                    Store::Kindle => kindle(id, id).recent(place),
                    Store::Kobo => kobo(id, id).recent(place),
                    Store::Honto => honto(id, id),
                }
                .build()
                .unwrap()
            })
            .collect()
    }
}

fn move_to_front(order: &mut Vec<&'static str>, id: &'static str) {
    order.retain(|other| *other != id);
    order.insert(0, id);
}

struct Play {
    dice: Dice,
    library: Library,
    sides: [StoreSide; 3],
    recent: Vec<&'static str>,
    story: Vec<String>,
    in_time: bool,
}

impl Play {
    fn new(seed: u64, in_time: bool) -> Self {
        let sides = [
            StoreSide::new(Store::Kindle, ["K1", "K2", "K3", "K4"]),
            StoreSide::new(Store::Kobo, ["R1", "R2", "R3", "R4"]),
            StoreSide::new(Store::Honto, ["1", "2", "3", "4"]),
        ];
        let mut library = Library::default();
        for side in &sides {
            library.replace_store(side.store, side.list());
        }
        Self {
            dice: Dice(seed),
            library,
            sides,
            recent: Vec::new(),
            story: Vec::new(),
            in_time,
        }
    }

    fn side(&self, number: usize) -> &StoreSide {
        self.sides.get(number).unwrap()
    }

    fn read(&mut self, side: usize, book: &'static str) {
        move_to_front(&mut self.sides.get_mut(side).unwrap().read, book);
        move_to_front(&mut self.recent, book);
    }

    fn list(&mut self, side: usize, caught_up: bool) {
        let side = self.sides.get_mut(side).unwrap();
        if caught_up {
            side.catch_up();
        }
        self.library.refresh_known(side.store, &side.list());
        self.story.push(format!("list {:?}", side.told));
    }

    fn open_here(&mut self, side: usize, book: &'static str) {
        self.library.mark_opened(self.side(side).store, &id(book));
        self.read(side, book);
        self.story.push(format!("{book} here"));
        if self.in_time {
            self.list(side, true);
        }
    }

    fn can_be_read_elsewhere(&self, side: usize, book: &str) -> bool {
        let side = self.side(side);
        let already_first = side.read.first() == Some(&book);
        self.in_time && side.store != Store::Honto && !already_first
    }

    fn turn(&mut self) {
        let side = self.dice.roll(3);
        let number = self.dice.roll(4);
        let book = *self.side(side).books.get(number).unwrap();
        match self.dice.roll(3) {
            0 if self.can_be_read_elsewhere(side, book) => {
                self.read(side, book);
                self.story.push(format!("{book} elsewhere"));
                self.list(side, true);
            }
            1 => {
                let caught_up = self.in_time || self.dice.roll(2) == 0;
                self.list(side, caught_up);
            }
            _ => self.open_here(side, book),
        }
    }
}

fn play(seed: u64, stores_answer_in_time: bool) {
    let mut play = Play::new(seed, stores_answer_in_time);
    for _ in 0..12 {
        play.turn();
        let shown = titles(&play.library);
        let front: Vec<String> =
            shown.into_iter().take(play.recent.len()).collect();
        assert_eq!(front, play.recent, "seed {seed}: {:?}", play.story);
    }
}

#[test]
fn whatever_is_opened_here_stays_in_order_even_when_the_stores_lag_behind() {
    for seed in 0..3000 {
        play(seed, false);
    }
}

#[test]
fn when_the_stores_answer_in_time_the_shelf_is_exactly_the_order_of_reading() {
    for seed in 0..3000 {
        play(seed, true);
    }
}

#[test]
fn a_shelf_of_an_older_version_still_notices_books_read_elsewhere() {
    let mut library = Library::restore(kindle_order(&["K1", "K2", "K3"]));
    library.refresh_known(Store::Kindle, &kindle_order(&["K3", "K1", "K2"]));
    assert_eq!(titles(&library), ["K3", "K1", "K2"]);
}

#[test]
fn a_book_a_store_lists_twice_does_not_look_just_read() {
    let listed = ["K1", "K2", "K2", "K3"];
    let mut library = Library::default();
    library.replace_store(Store::Kindle, kindle_order(&listed));
    library.replace_store(
        Store::Honto,
        vec![honto("1", "H1").recent(0).build().unwrap()],
    );
    library.mark_opened(Store::Honto, &id("1"));
    let before = titles(&library);
    library.replace_store(Store::Kindle, kindle_order(&listed));
    assert_eq!(titles(&library), before);
}

#[test]
fn a_new_book_the_store_puts_first_stays_behind_books_opened_here() {
    let mut library = shelf_of_three_stores();
    library.mark_opened(Store::Kobo, &id("r1"));
    library.mark_opened(Store::Honto, &id("1"));
    library
        .replace_store(Store::Kindle, kindle_order(&["N1", "K1", "K2", "K3"]));
    assert_eq!(titles(&library), ["H1", "R1", "N1", "K1", "K2", "K3"]);
}

#[test]
fn a_shelf_saved_with_a_repeated_book_counts_it_once() {
    let book = kobo("a", "架空の本").build().unwrap();
    let library = Library::restore(vec![book.clone(), book]);
    assert_eq!(library.count(Store::Kobo), 1);
}

#[test]
fn a_repeated_book_is_kept_once_and_the_bought_copy_wins() {
    let sample = kobo("a", "架空の本").sample().build().unwrap();
    let bought = kobo("a", "架空の本").build().unwrap();
    let mut library = Library::default();
    library.replace_store(
        Store::Kobo,
        vec![sample, bought.clone(), bought.clone()],
    );
    assert_eq!(library.holdings(Store::Kobo), [bought]);
}
