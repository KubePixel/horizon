use super::*;

/// The client extensions a mod registers in one call: NeoForge's `RegisterClientExtensionsEvent`
/// (`registerItem`, `registerBlock`, `registerFluidType`, `registerMobEffect`). Each entry is a
/// part attached to its item, block, fluid or mob effect, whose client methods are asked only
/// for that one: `IClientItemExtensions` is [`ItemPart`]'s client methods (`item_font`,
/// `apply_hand_transform`, `get_arm_pose`, `armor_layer_tint`, ...), `IClientBlockExtensions`
/// [`BlockPart`]'s (`play_hit_sound`, `add_destroy_effects`, `block_fog_color`, ...),
/// `IClientFluidTypeExtensions` [`FluidPart`]'s (`fluid_fog_color`, `fluid_render_fog`; the
/// sprites, tint and overlay are the fluid file and `register_fluid_models`) and
/// `IClientMobEffectExtensions` [`MobEffectPart`]'s (`mob_effect_hud_icon`,
/// `mob_effect_inventory_icon`, `mob_effect_inventory_text`).
///
/// ```ignore
/// fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
///     let wand = r.item_key("mymod:wand");
///     r.register_client_extensions(
///         ClientExtensions::new()
///             .item(wand, WandClient)
///             .fluid("mymod:brine", BrineClient)
///             .mob_effect("mymod:glow", GlowClient),
///     );
/// }
/// ```
#[derive(Default)]
pub struct ClientExtensions {
    items: Vec<(crate::ItemKey, &'static str, Arc<dyn ItemPart>)>,
    blocks: Vec<(crate::BlockKey, &'static str, Arc<dyn BlockPart>)>,
    fluids: Vec<(String, &'static str, Arc<dyn FluidPart>)>,
    mob_effects: Vec<(String, &'static str, Arc<dyn MobEffectPart>)>,
}

impl ClientExtensions {
    /// No extensions yet.
    pub fn new() -> Self {
        Self::default()
    }
    /// `registerItem`: the client extensions of `item`.
    pub fn item<P: ItemPart>(mut self, item: crate::ItemKey, part: P) -> Self {
        self.items.push((item, type_name::<P>(), Arc::new(part)));
        self
    }
    /// `registerBlock`: the client extensions of `block`.
    pub fn block<P: BlockPart>(mut self, block: crate::BlockKey, part: P) -> Self {
        self.blocks.push((block, type_name::<P>(), Arc::new(part)));
        self
    }
    /// `registerFluidType`: the client extensions of the world fluid `fluid` (its id).
    pub fn fluid<P: FluidPart>(mut self, fluid: &str, part: P) -> Self {
        self.fluids
            .push((fluid.to_owned(), type_name::<P>(), Arc::new(part)));
        self
    }
    /// `registerMobEffect`: the client extensions of the mob effect `effect` (its id).
    pub fn mob_effect<P: MobEffectPart>(mut self, effect: &str, part: P) -> Self {
        self.mob_effects
            .push((effect.to_owned(), type_name::<P>(), Arc::new(part)));
        self
    }
}

impl dyn Registrar + '_ {
    /// Register `extensions` (`RegisterClientExtensionsEvent`): attaches each part to what it
    /// was registered for, as [`item_part`](Self::item_part), `block_part`, `fluid_part` and
    /// `mob_effect_part` do one by one.
    pub fn register_client_extensions(&mut self, extensions: ClientExtensions) {
        for (item, kind, part) in extensions.items {
            self.attach_item_part(item, kind, part);
        }
        for (block, kind, part) in extensions.blocks {
            self.attach_block_part(block, kind, part);
        }
        for (fluid, kind, part) in extensions.fluids {
            self.attach_fluid_part(&fluid, kind, part);
        }
        for (effect, kind, part) in extensions.mob_effects {
            self.attach_mob_effect_part(&effect, kind, part);
        }
    }
}
