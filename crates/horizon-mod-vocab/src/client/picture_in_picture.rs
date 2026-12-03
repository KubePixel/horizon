//! GUI picture-in-picture elements: something three-dimensional a screen shows as a picture
//! (NeoForge 26.3's `RegisterPictureInPictureRenderersEvent`, vanilla's
//! `PictureInPictureRenderer`). A mod registers an element type
//! (`register_picture_in_picture_renderers`); a screen draws one at a rectangle with
//! [`DrawContext::picture_in_picture`](crate::DrawContext::picture_in_picture); the game asks
//! `render_picture_in_picture` for the geometry, draws it into a texture of its own and
//! shows that texture at the rectangle.
use crate::Compound;

/// One element of a registered type, with the state its renderer draws from.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct PictureInPictureElement {
    /// The element type's id, as registered (`mymod:gear_preview`).
    pub kind: String,
    /// What the renderer needs to draw this element (vanilla's `PictureInPictureRenderState`),
    /// as NBT of the mod's own shape.
    pub state: Compound,
}

impl PictureInPictureElement {
    /// An element of type `kind` with `state`.
    pub fn new(kind: impl Into<String>, state: Compound) -> Self {
        Self {
            kind: kind.into(),
            state,
        }
    }
}

/// The longest side of an element's texture, in pixels: a larger rectangle is refused.
pub const MAX_PICTURE_IN_PICTURE_SIDE: u32 = 2048;

/// Why [`DrawContext::picture_in_picture`](crate::DrawContext::picture_in_picture) drew nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum PictureInPictureError {
    /// No mod registered an element type by that id.
    UnknownElement,
    /// The rectangle is empty or not finite.
    BadRect,
    /// The rectangle is more than [`MAX_PICTURE_IN_PICTURE_SIDE`] pixels on a side, at the
    /// current GUI scale.
    TooLarge,
    /// The context has no screen to draw in (a drawing surface with no game).
    Unavailable,
}

impl std::fmt::Display for PictureInPictureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::UnknownElement => "no picture-in-picture element type by that id",
            Self::BadRect => "the rectangle is empty or not finite",
            Self::TooLarge => "the rectangle is too large to draw into a texture",
            Self::Unavailable => "no screen to draw the element in",
        })
    }
}

impl std::error::Error for PictureInPictureError {}
