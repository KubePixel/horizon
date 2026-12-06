//! The `jigsaw_pool_expanded` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A jigsaw structure's start of `structure` in `chunk` has laid out its pieces:
    /// `pieces` lists each pool element the pools expanded to, with its template id
    /// (`SinglePoolElement.template`), its `processors` as written, its projection, position,
    /// rotation and box. Fires once per start the generator builds (not for starts a chunk
    /// saved), after the start passed its biome check, so a mod learns which templates a
    /// village or bastion drew without reading the pool files; the game may build a start
    /// again after its cache dropped it, so keep the listener idempotent. Server-side, on the
    /// worldgen worker threads, with the server's worldgen `context`: no `Host`, no writes.
    #[notes = r#"## Reading the pool elements of a jigsaw start

- **`jigsaw_pool_expanded(context, event)`** stands in for Mixin accessors on `SinglePoolElement` (`template`, `processors`): the elements are engine data with no host read, and a start's layout is the moment their templates are known. `event.pieces[i].template` is the element's template id (empty for list, feature and empty elements), `processors` the `processors` field as written (a JSON string holding a list id, or an inline list), `kind` one of `single`, `list`, `feature`, `empty`.
- **Read-only.** A listener cannot change the layout; to rewrite what a template places, name a registered structure processor in its processor list, and to refuse a placement use `structure_template_placing`."#]
    #[hook(
        side = "server",
        contract = "listen",
        context = "worldgen",
        target = "mod_api::world::structure_rules::native_jigsaw_pool_expanded",
        neoforge = "none (a Mixin accessor in NeoForge: SinglePoolElement.template)"
    )]
    fn jigsaw_pool_expanded();
}
