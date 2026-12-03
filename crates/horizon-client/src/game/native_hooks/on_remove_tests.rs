#![cfg(test)]
//! `BlockPart::on_remove` (`Block.onRemove`): a block that is replaced tells its part, which may
//! write the level; a property change and a write without the neighbour flag are not removals.
use crate::game::native_entity_refs::tests::with_game;
use horizon_core::position::BlockPos;
use mod_api::{
    BlockPart, BlockUpdateFlags, Hooks, LevelWriteHost, ModEntry, OnRemoveEvent, Registrar,
};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<([i32; 3], bool)>>>;
struct Stone(Heard);
#[mod_api::horizon_part]
impl BlockPart for Stone {
    fn on_remove(&self, level: &mut dyn LevelWriteHost, event: &mut OnRemoveEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        self.0.lock().unwrap().push((pos, event.moved));
        let gold = level.block_state_id("minecraft:gold_block").unwrap();
        assert!(level.set_block([pos[0], pos[1] + 1, pos[2]], gold, BlockUpdateFlags::CLIENTS));
    }
}
struct Register(Heard);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let block = r.block_key("minecraft:stone");
        r.block_part(block, Stone(self.0.clone()));
    }
}

#[test]
#[ignore = "daily"]
fn a_block_part_hears_its_block_replaced_and_may_write_the_level() {
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("rm", Box::new(Register(heard.clone())))].into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            game.world
                .chunks
                .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            let registry = game.pack.assets.registry;
            let [stone, dirt, gold] = ["minecraft:stone", "minecraft:dirt", "minecraft:gold_block"]
                .map(|name| registry.default_state(name).unwrap());
            game.world.set(2, 64, 0, stone).unwrap();
            // Without the neighbour flag nothing is heard.
            game.with_level(|b, level, ticks| {
                b.set_block(level, ticks, BlockPos::new(2, 64, 0), dirt, 2);
            });
            assert!(heard.lock().unwrap().is_empty());
            game.world.set(2, 64, 0, stone).unwrap();
            game.with_level(|b, level, ticks| {
                b.set_block(level, ticks, BlockPos::new(2, 64, 0), dirt, 3);
            });
            assert_eq!(*heard.lock().unwrap(), [([2, 64, 0], false)]);
            assert_eq!(game.world.block(2, 65, 0), gold);
        })
    });
}
