//! A client mod's audio made or decoded as it plays (`ClientHost::play_local_stream`).
use crate::wire::{Reader, Wire, WireError, Writer};
#[allow(unused_imports)]
use crate::*;

crate::wire::wire_handlers::handler!(dyn PcmStream, "PcmStream");

/// Audio a client mod makes or decodes while it plays, chunk by chunk (Fabric's
/// `FabricSoundInstance.getAudioStream` handing the sound engine its own `AudioStream`): a
/// synthesiser, a decoder of the mod's own format, an endless drone. The game asks it for more
/// on the client thread at each audio update (once a client tick), keeping about half a second
/// ahead of what is heard, so `read` should answer quickly. A wasm mod's stream is held by id
/// and each call crosses to the mod.
pub trait PcmStream: Send + Sync + 'static {
    /// Up to `frames` more frames: signed 16-bit PCM, interleaved, the play's channels to a frame.
    /// Fewer is fine (one decoded packet); empty means the stream is over, and the sound ends
    /// once what was read has played. A stream that has nothing yet but goes on answers silence.
    /// Extra samples past `frames` frames, or a part frame, are dropped.
    fn read(&self, frames: u32) -> Vec<i16>;
}
