//! A loot modifier handler's generated stacks, context and fields survive resource dispatch.
use super::*;
use mod_api::{LootModifierContext, LootModifierHandler};
struct Doubler;
impl LootModifierHandler for Doubler {
    fn apply(
        &self,
        generated: Vec<mod_api::ItemStack>,
        context: LootModifierContext,
        fields: &str,
    ) -> Result<Vec<mod_api::ItemStack>, String> {
        if fields != r#"{"type":"t:double"}"# || context.table != "minecraft:blocks/stone" {
            return Err("unexpected input".into());
        }
        let mut out = generated.clone();
        out.extend(generated);
        Ok(out)
    }
}
#[test]
fn wire_loopback_loot_modifier_handler_stacks_context_and_fields() {
    mod_api::__private::initialize().unwrap();
    let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
    install_counter();
    let mut out = Writer::new();
    {
        let _resources = guest::resource_scope();
        let handler: Arc<dyn LootModifierHandler> = Arc::new(Doubler);
        out.put(&handler);
    }
    assert_eq!(out.error(), None);
    let module = WasmMod {
        group: 0,
        subscribed: &[],
        listeners: &[],
        corrupt: false,
    };
    let mut cx = boundary::Cx::default();
    cx.module = &module;
    let _resources = unsafe { boundary::resource_scope(&mut cx, true) };
    let handler = Reader::decode::<Arc<dyn LootModifierHandler>>(out.bytes()).unwrap();
    let key = REGISTERED_ITEM.get().unwrap();
    let stack = mod_api::ItemStack::new(key, 2).unwrap();
    let drops = mod_api::LootDrops::from(mod_api::__private::built::LootDrops {
        weapon: None,
        damage_source: None,
        table: "minecraft:blocks/stone",
        dimension: "minecraft:overworld",
        origin: [0.0; 3],
        block: None,
        entity: None,
        player: None,
        tool: None,
        explosion: None,
        used: false,
    });
    let context = LootModifierContext::from_drops(&drops);
    let result = handler
        .apply(vec![stack.clone()], context.clone(), r#"{"type":"t:double"}"#)
        .unwrap();
    assert_eq!(result, vec![stack.clone(), stack]);
    assert_eq!(
        handler.apply(Vec::new(), context, "{}"),
        Err("unexpected input".into())
    );
}
