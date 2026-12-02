//! `IBlockExtension.isScaffolding`'s default: a scaffolding block by class (`ScaffoldingBlock`),
//! which is what the climbing rule reads, so a mod block built on the template counts too.
use crate::game::native_entity_refs::tests::with_game;

#[test]
#[ignore = "daily"]
fn scaffolding_is_found_by_class() {
    with_game(|game| {
        let scaffolding = &game.res.motion().scaffolding;
        assert!(scaffolding.contains("minecraft:scaffolding"));
        assert!(
            !scaffolding.contains("minecraft:ladder"),
            "climbable, not scaffolding"
        );
        assert_eq!(scaffolding.len(), 1, "vanilla has one: {scaffolding:?}");
    });
}
