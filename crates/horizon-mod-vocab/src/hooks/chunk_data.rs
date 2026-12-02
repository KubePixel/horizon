//! The `chunk_data_load` and `chunk_data_save` hooks: declarations the mod API generator reads
//! (see `hooks/mod.rs`).

pub trait Hooks {
    /// Chunk `chunk` (`[x, z]`, in chunks) of `dimension` was read from the save
    /// (`ChunkDataEvent.Load`), before `chunk_load` tells of it: `data` holds the keys mods saved
    /// in it with `chunk_data_save`, each a namespaced key (`mymod:pipes`) with its value. The
    /// chunk's own keys are not in it. Read your keys here; prefer an attachment type with a
    /// codec on `Holder::Chunk` for data the game should keep for you. Not told of a chunk that
    /// was just generated, nor on a client. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "ChunkDataEvent.Load",
        cancellable = false
    )]
    fn chunk_data_load();
    /// Chunk `chunk` of `dimension` is about to be written to the save (`ChunkDataEvent.Save`):
    /// `data` holds the keys mods saved in it as the chunk was loaded; add, change or remove your
    /// namespaced keys (`mymod:pipes`), and what `data` holds afterwards is what the chunk keeps.
    /// A key without a namespace is not kept (it could clash with the chunk's own), and the
    /// chunk's own keys are not in it. Asked for every chunk written while a mod listens; keep it
    /// short. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "ChunkDataEvent.Save",
        cancellable = false
    )]
    fn chunk_data_save();
}
