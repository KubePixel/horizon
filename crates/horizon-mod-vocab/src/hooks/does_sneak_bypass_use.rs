//! The `does_sneak_bypass_use` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.doesSneakBypassUse`: does `stack` let a sneaking player still use
    /// the block at `pos`? `bypass` arrives `false` (vanilla: sneaking with anything in either hand
    /// skips the block's own use and goes straight to the item). Set it `true` for a wrench or a
    /// configurator that should open or turn a machine while its holder sneaks. The block is used
    /// only when both hands bypass: an empty hand always does, as NeoForge's stack check says.
    /// Asked on both sides where a right click on a block passes the sneak gate
    /// (`ServerPlayerGameMode.useItemOn`), so the client's prediction agrees with the server.
    /// Only the `ItemPart`s attached to `stack`'s item are asked; answer from the stack and `pos`
    /// alone, and fast. An item with no such part costs one table lookup. The player is not passed
    /// yet: Horizon's reading of the method, not checked against NeoForge's.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.doesSneakBypassUse"
    )]
    fn does_sneak_bypass_use();
}
