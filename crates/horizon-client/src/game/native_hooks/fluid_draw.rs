use super::*;

impl Game<'_> {
    /// `stack`'s tooltip lines: the game's own, as `fluid_tooltip` listeners left them.
    pub(in crate::game) fn fluid_tooltip_lines(&self, stack: &FluidStack) -> Vec<(Text, u32)> {
        let mut lines =
            horizon_client::fluid_tooltip::lines(stack, self.options_advanced_tooltips());
        // `IFluidExtension.appendHoverText`: the fluid's parts add their lines after the game's.
        if mod_api::__private::has_scoped_hook(mod_api::HookId::FluidHoverText) {
            use crate::game::api_values::TryIntoEngine;
            let fluid = mod_api::__private::fluid_identity_name(stack.fluid);
            let mut own = Vec::new();
            self.native_fluid_hover_text(mod_api::__private::FluidHoverTextCall {
                fluid: &fluid,
                stack,
                lines: &mut own,
            });
            if let Ok(own) = own.try_into_engine(&()) {
                lines.extend(own);
            }
        }
        if mod_api::__private::listened(mod_api::HookId::FluidTooltip) {
            use crate::game::api_values::{TryIntoApi, TryIntoEngine};
            if let Ok(mut snapshot) = lines.try_into_api() {
                self.native_fluid_tooltip(mod_api::__private::FluidTooltipCall {
                    stack,
                    lines: &mut snapshot,
                });
                if let Ok(replacement) = snapshot.try_into_engine(&()) {
                    lines = replacement;
                }
            }
        }
        lines
    }
    /// `stack`'s tooltip at `x`, `y`, laid out and drawn as every tooltip is.
    pub(in crate::game) fn draw_fluid_tooltip(
        &self,
        batch: &mut HudBatch,
        stack: &FluidStack,
        x: f32,
        y: f32,
    ) {
        self.draw_tooltip_lines(batch, &self.fluid_tooltip_lines(stack), x, y);
    }
}

/// Helpers for native mods, kept as stable as the hook points.
// Native mods use these; nothing in Horizon does.
#[allow(dead_code)]
impl Game<'_> {
    /// Fluid `fluid` (`minecraft:water`, `mymod:oil`) drawn as a square with its top left at `at`, `size`
    /// GUI pixels wide (16 in a slot): the sprite its look names (`data/<mod>/horizon/fluid/<name>.json`)
    /// tinted with its colour, else a flat square of the colour, which vanilla water and lava have. What a
    /// recipe viewer draws for a fluid stack; the slot and the amount are the mod's.
    pub(in crate::game) fn native_fluid(
        &self,
        batch: &mut HudBatch,
        fluid: &str,
        at: [f32; 2],
        size: f32,
    ) {
        let look = horizon_client::mod_content::fluid_look(fluid);
        let tint = crate::game::native_panel_recipes::fluid_tint(
            fluid,
            look.as_ref().and_then(|l| l.tint),
        );
        let dst = [at[0], at[1], size, size];
        let sprite = look
            .and_then(|l| l.sprite)
            .and_then(|s| self.gui_sprite_pixels(&s).map(|size| (s, size)));
        if let Some((name, px)) = sprite {
            self.native_sprite(batch, &name, [0.0, 0.0, px[0], px[1]], dst, Some(tint));
        } else {
            let [a, r, g, b] = tint.to_be_bytes();
            batch.fill(
                &self.gui.atlas,
                dst[0],
                dst[1],
                dst[2],
                dst[3],
                rgba(r, g, b, a),
            );
        }
    }
    /// Fluid `fluid`'s name as the lang names it (`fluid_type.<mod>.<name>`, vanilla's by its block),
    /// else its path in words.
    pub(in crate::game) fn fluid_name(&self, fluid: &str) -> String {
        horizon_client::fluid_tooltip::fluid_name(fluid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{
        ClientHost, FluidHoverTextEvent, FluidPart, FluidTooltipEvent, Hooks, ModEntry, Mods,
    };

    struct Relabel;
    #[mod_api::__subscriptions]
    impl Hooks for Relabel {
        fn fluid_tooltip(&self, _: &dyn ClientHost, event: &mut FluidTooltipEvent<'_>) {
            event.lines.remove(0);
            event
                .lines
                .push((mod_api::Text::literal("Tank 3"), 0xff55ffff));
        }
    }

    struct Gloomy;
    #[mod_api::horizon_part]
    impl FluidPart for Gloomy {
        fn fluid_hover_text(&self, _: &dyn ClientHost, event: &mut FluidHoverTextEvent<'_>) {
            event.lines.push((
                mod_api::Text::literal(format!("{} is wet", event.fluid)),
                0xff55ffff,
            ));
        }
    }
    struct AttachGloomy;
    #[mod_api::__subscriptions]
    impl Hooks for AttachGloomy {
        fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
            r.fluid_part("minecraft:water", Gloomy);
        }
    }

    /// A fluid part adds its own lines after the game's, for its fluid only
    /// (`IFluidExtension.appendHoverText`).
    #[test]
    #[ignore = "daily"]
    fn a_fluid_part_appends_hover_text() {
        crate::game::in_own_process(
            "game::native_hooks::fluid_draw::tests::a_fluid_part_appends_hover_text",
            fluid_part_hover_text,
        );
    }
    fn fluid_part_hover_text() {
        let plain = |lines: Vec<(Text, u32)>| -> Vec<String> {
            lines.into_iter().map(|(t, _)| t.plain()).collect()
        };
        let mods: Mods = vec![ModEntry::new("gloomy", Box::new(AttachGloomy))].into();
        mod_platform::testing::with_mods(mods.clone(), || {
            crate::game::api_values::install_parts(&mods).unwrap();
            crate::game::native_entity_refs::tests::with_game(|game| {
                game.options.dedicated = Some(Vec::new());
                game.resolve_parts().unwrap();
                let stack =
                    |id: &str| FluidStack::new(mod_api::__private::fluid_key(id).unwrap(), 750);
                let water = plain(game.fluid_tooltip_lines(&stack("minecraft:water")));
                assert_eq!(water.len(), 3);
                assert_eq!(water[1..], ["750 mB", "minecraft:water is wet"]);
                // Lava has no part: the game's two lines only.
                assert_eq!(
                    plain(game.fluid_tooltip_lines(&stack("minecraft:lava"))).len(),
                    2
                );
            });
        });
    }

    /// A mod rewrites a fluid's tooltip, with no item and no item tooltip hook: the lines the
    /// game draws are its own, a mod's edit applied.
    #[test]
    #[ignore = "daily"]
    fn a_mod_edits_a_fluid_tooltip() {
        // Load the real registries on the client side before resolving the fluid.
        crate::game::native_entity_refs::tests::with_client_game(|game| {
            let water = mod_api::__private::fluid_key("minecraft:water").unwrap();
            let stack = FluidStack::new(water, 750);
            let plain = |lines: Vec<(Text, u32)>| -> Vec<(String, u32)> {
                lines.into_iter().map(|(t, c)| (t.plain(), c)).collect()
            };
            assert_eq!(
                plain(game.fluid_tooltip_lines(&stack)),
                [
                    ("Water".to_owned(), u32::MAX),
                    ("750 mB".to_owned(), rgba(170, 170, 170, 255))
                ]
            );
            let mods: Mods = vec![ModEntry::new("fluid-tips", Box::new(Relabel))].into();
            mod_platform::testing::with_mods(mods, || {
                assert_eq!(
                    plain(game.fluid_tooltip_lines(&stack)),
                    [
                        ("750 mB".to_owned(), rgba(170, 170, 170, 255)),
                        ("Tank 3".to_owned(), 0xff55ffff)
                    ]
                );
            });
        });
    }
}
