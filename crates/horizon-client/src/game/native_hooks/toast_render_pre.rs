use super::*;

impl Game<'_> {
    /// `toast_render_pre`: whether a mod hides the toasts of `kind` this frame.
    pub(in crate::game) fn native_toast_render_pre(
        &self,
        kind: mod_api::ToastKind,
        cancel: &mut bool,
    ) {
        self.fire_toast_render_pre(kind, cancel);
    }
    /// Whether a mod hides the `kind` toasts this frame.
    pub(in crate::game) fn toast_render_canceled(&self, kind: mod_api::ToastKind) -> bool {
        let mut cancel = false;
        self.native_toast_render_pre(kind, &mut cancel);
        cancel
    }
}
