//! `adjust_bubble_column_direction`: what a block's parts answer in addition to the tags decides
//! whether, and which way, a column forms over it.
use super::*;
use crate::level::BubbleColumnDirection;

/// The state at `(0, 1, 0)` after water was placed over a floor of `floor`, left to tick.
fn over(floor: &str, answer: Option<BubbleColumnDirection>) -> (World<'static>, BlockStateId) {
    let mut w = World::new(fixture().expect("prepared resources"));
    let below = w.id(floor, &[]);
    if let Some(answer) = answer {
        w.level.bubble_directions.insert(below, answer);
    }
    w.floor(0, 3, floor);
    let water = w.id("water", &[]);
    w.set(BlockPos::new(0, 1, 0), water);
    for _ in 0..30 {
        w.tick();
    }
    let at = w.get(BlockPos::new(0, 1, 0));
    (w, at)
}

#[test]
fn a_part_decides_which_way_a_column_over_its_block_flows() {
    if fixture().is_none() {
        return;
    }
    use BubbleColumnDirection::{Down, None as Neither, Up};
    let column = |w: &World<'_>, drag| {
        let b = w.b();
        b.table
            .set_bool(b.default_of(b.named.bubble_column), b.props.drag, drag)
    };
    // The tags: soul sand pushes up, magma drags down, stone starts nothing.
    let (w, at) = over("soul_sand", None);
    assert_eq!(at, column(&w, false));
    let (w, at) = over("magma_block", None);
    assert_eq!(at, column(&w, true));
    let (w, at) = over("stone", None);
    assert_eq!(at, w.id("water", &[]));
    // A part answers for a block in neither tag, and overrules a tag.
    let (w, at) = over("stone", Some(Down));
    assert_eq!(at, column(&w, true));
    let (w, at) = over("stone", Some(Up));
    assert_eq!(at, column(&w, false));
    let (w, at) = over("soul_sand", Some(Down));
    assert_eq!(at, column(&w, true));
    let (w, at) = over("soul_sand", Some(Neither));
    assert_eq!(at, w.id("water", &[]));
}
