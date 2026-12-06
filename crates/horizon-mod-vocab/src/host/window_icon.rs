//! Host method declarations; access defaults and game forwarders are generated.
#![allow(unused_variables)]
use crate::*;

/// The client host's methods of the `window_icon` area, implemented by the game and reached through [`crate::ClientHost`].
#[horizon_mod_api_macros::host_area]
pub trait WindowIconClientHost {
    /// Side: client.
    /// Puts `png` (an RGBA or palette PNG, read from the mod's own resources with `resource`) on the
    /// game window's title bar and, on Windows, the taskbar, as `Window.setIcon` does for a modpack's
    /// brand. False, with the icon unchanged, when there is no window or the PNG doesn't decode. macOS
    /// takes the icon from the app bundle and Wayland from the `.desktop` entry: there the call answers
    /// true and nothing shows, as vanilla's.
    #[access(ClientSetup)]
    fn set_window_icon(&mut self, png: &[u8]) -> bool;
    /// Side: client.
    /// Sets the window mode, as `Window.setMode` leaves it: `Windowed`, `Borderless` (a borderless
    /// window over the monitor, Horizon's default fullscreen) or `Exclusive` (the Exclusive
    /// Fullscreen option). Goes through the Fullscreen option and the engine's own window path
    /// (`FullscreenState`), so the Video Settings screen, F11 and `fullscreen_mode` agree. The
    /// window changes on the next settings apply; with no window yet the choice waits for it.
    /// False, with nothing changed, for a splitscreen guest, whose option never changes the shared
    /// window.
    #[access(ClientSetup)]
    fn set_fullscreen(&mut self, mode: FullscreenMode) -> bool;
    /// Side: client.
    /// The window mode now (`Window.isFullscreen` and `isExclusiveFullscreen`): the window's own
    /// state when there is one, the Fullscreen options' when there is not.
    #[access(ClientSetup)]
    fn fullscreen_mode(&self) -> FullscreenMode;
}
