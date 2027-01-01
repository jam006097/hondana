#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Typing,
    Control,
    Free,
    Tile(usize),
}

impl Focus {
    #[must_use]
    pub fn of(tag: &str, tile: Option<usize>) -> Self {
        if let Some(index) = tile {
            return Self::Tile(index);
        }
        match tag.to_ascii_uppercase().as_str() {
            "INPUT" | "SELECT" | "TEXTAREA" => Self::Typing,
            "BODY" | "H3" => Self::Free,
            _ => Self::Control,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keys<'a> {
    pub key: &'a str,
    pub command: bool,
    pub held: bool,
    pub composing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Tile {
    fn middle(&self) -> f64 {
        self.left + self.width / 2.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    FindBooks,
    Choose(usize),
}

#[derive(Clone, Copy)]
enum Step {
    Before,
    After,
    Up,
    Down,
}

fn step_of(key: &str) -> Option<Step> {
    match key {
        "ArrowLeft" => Some(Step::Before),
        "ArrowRight" => Some(Step::After),
        "ArrowUp" => Some(Step::Up),
        "ArrowDown" => Some(Step::Down),
        _ => None,
    }
}

#[must_use]
pub fn may_act(keys: Keys<'_>) -> bool {
    !keys.composing
        && !keys.held
        && if keys.command {
            keys.key.eq_ignore_ascii_case("f")
        } else {
            step_of(keys.key).is_some()
        }
}

#[must_use]
pub fn key_action(
    keys: Keys<'_>,
    focus: Focus,
    tiles: &[Tile],
) -> Option<KeyAction> {
    if !may_act(keys) {
        return None;
    }
    if keys.command {
        return Some(KeyAction::FindBooks);
    }
    let step = step_of(keys.key)?;
    let chosen = match focus {
        Focus::Typing | Focus::Control => None,
        Focus::Free => first_on_screen(tiles),
        Focus::Tile(from) => next_tile(step, from, tiles),
    };
    chosen.map(KeyAction::Choose)
}

fn first_on_screen(tiles: &[Tile]) -> Option<usize> {
    tiles
        .iter()
        .position(|tile| tile.top + tile.height > 0.0)
        .or_else(|| tiles.len().checked_sub(1))
}

fn next_tile(step: Step, from: usize, tiles: &[Tile]) -> Option<usize> {
    let here = tiles.get(from)?;
    let slack = here.height / 2.0;
    match step {
        Step::Before => from.checked_sub(1),
        Step::After => from.checked_add(1).filter(|next| *next < tiles.len()),
        Step::Up => nearest_in_row(here, tiles, |rise| rise < -slack),
        Step::Down => nearest_in_row(here, tiles, |rise| rise > slack),
    }
}

fn nearest_in_row(
    here: &Tile,
    tiles: &[Tile],
    beyond: impl Fn(f64) -> bool,
) -> Option<usize> {
    let slack = here.height / 2.0;
    let distance = |top: f64| (top - here.top).abs();
    let others: Vec<(usize, &Tile)> = tiles
        .iter()
        .enumerate()
        .filter(|(_, tile)| beyond(tile.top - here.top))
        .collect();
    let row = others
        .iter()
        .map(|(_, tile)| tile.top)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))?;
    others
        .into_iter()
        .filter(|(_, tile)| (tile.top - row).abs() <= slack)
        .min_by(|(_, a), (_, b)| {
            let gap = |tile: &Tile| (tile.middle() - here.middle()).abs();
            gap(a).total_cmp(&gap(b))
        })
        .map(|(index, _)| index)
}
