use hondana_adapters::presenter::{
    Focus, KeyAction, Keys, Tile, key_action, may_act,
};

fn tile(left: f64, top: f64, height: f64) -> Tile {
    Tile {
        left,
        top,
        width: 140.0,
        height,
    }
}

fn grid(count: usize) -> Vec<Tile> {
    let mut tiles = Vec::new();
    let mut top = 0.0;
    while tiles.len() < count {
        for left in [0.0, 150.0, 300.0] {
            tiles.push(tile(left, top, 280.0));
        }
        top += 300.0;
    }
    tiles.truncate(count);
    tiles
}

fn pressed(key: &str) -> Keys<'_> {
    Keys {
        key,
        command: false,
        held: false,
        composing: false,
    }
}

fn moved(key: &str, from: usize, tiles: &[Tile]) -> Option<KeyAction> {
    key_action(pressed(key), Focus::Tile(from), tiles)
}

#[test]
fn command_f_finds_books_from_anywhere() {
    let keys = Keys {
        key: "f",
        command: true,
        held: false,
        composing: false,
    };
    for focus in [Focus::Typing, Focus::Control, Focus::Free, Focus::Tile(2)] {
        assert_eq!(
            key_action(keys, focus, &grid(6)),
            Some(KeyAction::FindBooks)
        );
    }
    let upper = Keys { key: "F", ..keys };
    assert_eq!(
        key_action(upper, Focus::Free, &[]),
        Some(KeyAction::FindBooks)
    );
}

#[test]
fn other_command_keys_are_left_alone() {
    let keys = Keys {
        key: "ArrowDown",
        command: true,
        held: false,
        composing: false,
    };
    assert_eq!(key_action(keys, Focus::Tile(0), &grid(6)), None);
    let letter = Keys {
        key: "g",
        command: true,
        held: false,
        composing: false,
    };
    assert_eq!(key_action(letter, Focus::Free, &grid(6)), None);
}

#[test]
fn nothing_is_taken_while_japanese_is_converted() {
    let keys = Keys {
        key: "f",
        command: true,
        held: false,
        composing: true,
    };
    assert_eq!(key_action(keys, Focus::Typing, &grid(6)), None);
    let arrow = Keys {
        key: "ArrowDown",
        command: false,
        held: false,
        composing: true,
    };
    assert_eq!(key_action(arrow, Focus::Free, &grid(6)), None);
}

#[test]
fn arrows_while_typing_or_on_a_control_are_left_alone() {
    for focus in [Focus::Typing, Focus::Control] {
        assert_eq!(key_action(pressed("ArrowDown"), focus, &grid(6)), None);
    }
}

#[test]
fn an_arrow_with_nothing_chosen_chooses_the_first_tile() {
    let action = key_action(pressed("ArrowLeft"), Focus::Free, &grid(6));
    assert_eq!(action, Some(KeyAction::Choose(0)));
    assert_eq!(key_action(pressed("ArrowLeft"), Focus::Free, &[]), None);
}

#[test]
fn other_keys_are_left_alone() {
    for key in ["Enter", "a", "Tab", " "] {
        assert_eq!(key_action(pressed(key), Focus::Tile(1), &grid(6)), None);
        assert_eq!(key_action(pressed(key), Focus::Free, &grid(6)), None);
    }
}

#[test]
fn left_and_right_go_to_the_tile_before_and_after() {
    let tiles = grid(6);
    assert_eq!(moved("ArrowRight", 2, &tiles), Some(KeyAction::Choose(3)));
    assert_eq!(moved("ArrowLeft", 3, &tiles), Some(KeyAction::Choose(2)));
    assert_eq!(moved("ArrowLeft", 0, &tiles), None);
    assert_eq!(moved("ArrowRight", 5, &tiles), None);
}

#[test]
fn up_and_down_go_to_the_nearest_tile_in_the_next_row() {
    let tiles = grid(7);
    assert_eq!(moved("ArrowDown", 1, &tiles), Some(KeyAction::Choose(4)));
    assert_eq!(moved("ArrowUp", 4, &tiles), Some(KeyAction::Choose(1)));
    assert_eq!(moved("ArrowDown", 5, &tiles), Some(KeyAction::Choose(6)));
    assert_eq!(moved("ArrowDown", 6, &tiles), None);
    assert_eq!(moved("ArrowUp", 2, &tiles), None);
}

#[test]
fn up_and_down_skip_to_the_closest_row_only() {
    let mut tiles = grid(9);
    tiles.push(Tile {
        left: 300.0,
        top: 1200.0,
        width: 140.0,
        height: 280.0,
    });
    assert_eq!(moved("ArrowDown", 0, &tiles), Some(KeyAction::Choose(3)));
    assert_eq!(moved("ArrowDown", 8, &tiles), Some(KeyAction::Choose(9)));
}

#[test]
fn a_row_of_uneven_tiles_still_counts_as_one_row() {
    let tiles = vec![
        tile(0.0, 0.0, 280.0),
        tile(150.0, 10.0, 260.0),
        tile(0.0, 320.0, 280.0),
        tile(160.0, 310.0, 280.0),
    ];
    assert_eq!(moved("ArrowDown", 1, &tiles), Some(KeyAction::Choose(3)));
    assert_eq!(moved("ArrowUp", 2, &tiles), Some(KeyAction::Choose(0)));
}

#[test]
fn an_unknown_tile_moves_nowhere() {
    assert_eq!(moved("ArrowDown", 9, &grid(3)), None);
    assert_eq!(moved("ArrowRight", 9, &grid(3)), None);
}

#[test]
fn the_focused_element_tells_where_the_keys_go() {
    assert_eq!(Focus::of("INPUT", None), Focus::Typing);
    assert_eq!(Focus::of("select", None), Focus::Typing);
    assert_eq!(Focus::of("TEXTAREA", None), Focus::Typing);
    assert_eq!(Focus::of("BODY", None), Focus::Free);
    assert_eq!(Focus::of("H3", None), Focus::Free);
    assert_eq!(Focus::of("BUTTON", None), Focus::Control);
    assert_eq!(Focus::of("A", None), Focus::Control);
    assert_eq!(Focus::of("A", Some(4)), Focus::Tile(4));
}

#[test]
fn only_arrows_and_command_f_may_act() {
    let key = |key, command, composing| Keys {
        key,
        command,
        held: false,
        composing,
    };
    assert!(may_act(key("ArrowUp", false, false)));
    assert!(may_act(key("f", true, false)));
    assert!(!may_act(key("f", false, false)));
    assert!(!may_act(key("ArrowUp", true, false)));
    assert!(!may_act(key("ArrowUp", false, true)));
    assert!(!may_act(key("Enter", false, false)));
}

#[test]
fn up_goes_to_the_row_just_above_not_the_top_row() {
    let tiles = grid(9);
    assert_eq!(moved("ArrowUp", 7, &tiles), Some(KeyAction::Choose(4)));
    assert_eq!(moved("ArrowDown", 1, &tiles), Some(KeyAction::Choose(4)));
}

#[test]
fn up_and_down_pick_by_the_middle_of_each_tile() {
    let wide = Tile {
        left: 0.0,
        top: 0.0,
        width: 300.0,
        height: 280.0,
    };
    let tiles = vec![
        wide,
        Tile {
            left: 0.0,
            top: 300.0,
            width: 250.0,
            height: 280.0,
        },
        Tile {
            left: 145.0,
            top: 300.0,
            width: 10.0,
            height: 280.0,
        },
    ];
    assert_eq!(moved("ArrowDown", 0, &tiles), Some(KeyAction::Choose(2)));
}

#[test]
fn a_tile_half_a_tile_lower_is_still_in_the_same_row() {
    let tiles = vec![tile(0.0, 300.0, 280.0), tile(150.0, 440.0, 280.0)];
    assert_eq!(moved("ArrowDown", 0, &tiles), None);
    assert_eq!(moved("ArrowUp", 1, &tiles), None);
}

#[test]
fn keys_held_with_control_option_or_shift_are_left_alone() {
    let held = |key, command| Keys {
        key,
        command,
        held: true,
        composing: false,
    };
    assert!(!may_act(held("f", true)));
    assert!(!may_act(held("f", false)));
    assert!(!may_act(held("ArrowDown", false)));
    assert_eq!(
        key_action(held("ArrowDown", false), Focus::Tile(0), &grid(6)),
        None
    );
}

#[test]
fn an_arrow_with_nothing_chosen_chooses_the_first_tile_on_screen() {
    let mut tiles = grid(9);
    for tile in &mut tiles {
        tile.top -= 450.0;
    }
    let action = key_action(pressed("ArrowDown"), Focus::Free, &tiles);
    assert_eq!(action, Some(KeyAction::Choose(3)));
}

#[test]
fn an_arrow_below_the_last_tile_chooses_the_last_tile() {
    let mut tiles = grid(4);
    for tile in &mut tiles {
        tile.top -= 2000.0;
    }
    let action = key_action(pressed("ArrowDown"), Focus::Free, &tiles);
    assert_eq!(action, Some(KeyAction::Choose(3)));
}

#[test]
fn a_tile_ending_at_the_top_edge_is_off_screen() {
    let mut tiles = grid(6);
    for tile in &mut tiles {
        tile.top -= 280.0;
    }
    let action = key_action(pressed("ArrowDown"), Focus::Free, &tiles);
    assert_eq!(action, Some(KeyAction::Choose(3)));
}
