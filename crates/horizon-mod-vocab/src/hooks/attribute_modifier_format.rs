//! The `attribute_modifier_format` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `IAttributeExtension.toValueComponent`, `toComponent`, `toBaseComponent`, `getDebugInfo`
    /// and `getMergedStyle`, asked of the attribute a modifier line of a stack's tooltip is
    /// about (`ItemStack.addAttributeTooltips`), in place of the declared `display` kind and
    /// sentiment. `attribute` is its id (`minecraft:attack_damage`, `<mod>:<path>`), `modifier`
    /// the modifier's id, `amount` what the line shows (the modifier's amount, plus the
    /// player's base for a base modifier), `operation` `add_value`, `add_multiplied_base` or
    /// `add_multiplied_total`, and `advanced` is F3+H. Set `line` to replace the whole
    /// ordinary line (the value, as `toValueComponent` and `toComponent` build it), `base_line`
    /// to replace a base modifier's total line (`toBaseComponent`; the engine indents it and
    /// colours it green as vanilla does), `debug` to replace the extra line an advanced tooltip
    /// shows under a mod attribute's line (`getDebugInfo`), and `color` to replace the line's
    /// colour as `rgba` packs it (`getMergedStyle`). Anything left `None` keeps vanilla's.
    /// Asked for every modifier line, so a mod answers only attributes it owns; each frame the
    /// tooltip shows, and only while a mod listens. Client-side. A component deeper than 512
    /// nodes refuses the whole writeback.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "IAttributeExtension.toValueComponent, IAttributeExtension.toComponent, IAttributeExtension.toBaseComponent, IAttributeExtension.getDebugInfo, IAttributeExtension.getMergedStyle",
        cancellable = false
    )]
    fn attribute_modifier_format(
        attribute: &str,
        modifier: &str,
        amount: f64,
        operation: &str,
        advanced: bool,
        line: &mut Option<Text>,
        base_line: &mut Option<Text>,
        debug: &mut Option<Text>,
        color: &mut Option<u32>,
    );
}
