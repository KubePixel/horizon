//! A guest's sound stream crosses as a resource the game holds and reads chunk by chunk.
use super::*;
use std::sync::atomic::{AtomicU32, Ordering};
/// Three chunks of a ramp, then the end.
struct Ramp(AtomicU32);
impl mod_api::PcmStream for Ramp {
    fn read(&self, frames: u32) -> Vec<i16> {
        let chunk = self.0.fetch_add(1, Ordering::Relaxed);
        if chunk >= 3 {
            return Vec::new();
        }
        (0..frames.min(4)).map(|i| (chunk * 4 + i) as i16).collect()
    }
}
#[test]
fn wire_loopback_a_guest_pcm_stream_is_read_through_its_proxy_until_it_ends() {
    mod_api::__private::initialize().unwrap();
    let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
    let mut out = Writer::new();
    {
        let _resources = guest::resource_scope();
        let stream: Arc<dyn mod_api::PcmStream> = Arc::new(Ramp(AtomicU32::new(0)));
        out.put(&stream);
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
    let stream = Reader::decode::<Arc<dyn mod_api::PcmStream>>(out.bytes()).unwrap();
    assert_eq!(stream.read(4), vec![0, 1, 2, 3]);
    assert_eq!(stream.read(2), vec![4, 5]);
    assert_eq!(stream.read(4), vec![8, 9, 10, 11]);
    assert_eq!(stream.read(4), Vec::<i16>::new(), "over");
}
