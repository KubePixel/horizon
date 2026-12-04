#![cfg(test)]
//! `@e[type=#tag]` resolves the entity type tag as the game does: nested `#tag` entries
//! (`#minecraft:undead` holds `#minecraft:zombies` and `#minecraft:skeletons`), and the built-in
//! `c:` tags. A port saw `@e[type=#minecraft:undead]` match nothing with ten zombies present.
use crate::game::native_guest_turn_tests::with_guests as with_game;
use std::sync::Arc;

#[test]
#[ignore = "daily"]
fn entity_type_tags_in_selectors_follow_nested_and_convention_tags() {
    with_game(|game| {
        game.build_registries();
        game.set_allow_commands(true);
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.block_ticks
            .add_empty_chunk(horizon_core::position::ChunkPos::new(0, 0))
            .unwrap();
        assert!(game.run_command("difficulty normal"));
        let flags = "{NoAI:1b,NoGravity:1b,Silent:1b,PersistenceRequired:1b}";
        for (kind, x) in [
            ("zombie", 2.5),
            ("skeleton", 5.5),
            ("pig", 8.5),
            ("oak_boat", 11.5),
            ("minecart", 14.5),
        ] {
            let nbt = if kind.ends_with("boat") || kind == "minecart" {
                "{}"
            } else {
                flags
            };
            assert!(
                game.run_command(&format!("summon minecraft:{kind} {x} 200 2.5 {nbt}")),
                "summon {kind}"
            );
        }
        // Whether `selector` finds the entity standing at `x` (a box one block wide around it).
        let at = |game: &mut crate::game::Game<'_>, selector: &str, x: i32| {
            game.run_command(&format!(
                "execute if entity @e[{selector},x={x},y=199,z=2,dx=1,dy=3,dz=1]"
            ))
        };
        for (selector, expected) in [
            // `#minecraft:zombies` and `#minecraft:skeletons` are nested inside `undead`.
            ("type=#minecraft:undead", [true, true, false, false, false]),
            ("type=!#minecraft:undead", [false, false, true, true, true]),
            ("type=#minecraft:zombies", [true, false, false, false, false]),
            // The built-in `c:` tags, one of them nesting `#minecraft:boat`.
            ("type=#c:boats", [false, false, false, true, false]),
            ("type=#c:minecarts", [false, false, false, false, true]),
        ] {
            let found: Vec<bool> = [2, 5, 8, 11, 14]
                .into_iter()
                .map(|x| at(game, selector, x))
                .collect();
            assert_eq!(found, expected, "{selector}");
        }
    });
}
