//! `neoforge:fluid_container` (`DynamicFluidContainerModel`): a container drawn
//! from one sprite per layer, its fluid layer the still sprite of the fluid the
//! stack holds through the `fluid` mask, and the fluid's tint on that layer.
use super::{Result, boolean, get, ident, object, required};
use crate::json::error as err;
use serde_json::{Map, Value};

/// What a `neoforge:fluid_container`'s fluid layer draws with: the still sprite
/// the fluid's state model uses (the block atlas's `block/water_still`) and the
/// colour `FluidContentsTint` gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidAppearance {
    pub still: String,
    pub tint: i32,
}

/// `DynamicFluidContainerModel.Textures`: every layer's sprite, each optional.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FluidContainerTextures {
    /// The container itself, drawn first.
    pub base: Option<String>,
    /// The mask the held fluid's still sprite is drawn through.
    pub fluid: Option<String>,
    /// The cover, always drawn as a mask: through it, `base` is drawn again over the
    /// fluid (`cover_is_mask`), or else the cover itself.
    pub cover: Option<String>,
}
impl FluidContainerTextures {
    /// The codec takes each sprite optionally and requires at least one texture.
    /// `particle` is checked for that count and for its shape but is not kept: an
    /// item's break particles come from each layer's own sprite.
    fn decode(m: &Map<String, Value>) -> Result<Self> {
        let textures = object(required(m, "textures")?)?;
        let sprite = |key: &str| get(textures, key).map(ident).transpose();
        let (base, fluid, cover) = (sprite("base")?, sprite("fluid")?, sprite("cover")?);
        let particle = sprite("particle")?;
        if particle.is_none() && base.is_none() && fluid.is_none() && cover.is_none() {
            return Err(err(
                "fluid container needs a particle, base, fluid or cover texture",
            ));
        }
        Ok(Self { base, fluid, cover })
    }
}

/// `DynamicFluidContainerModel.Unbaked`.
#[derive(Clone, Debug, PartialEq)]
pub struct FluidContainer {
    pub textures: FluidContainerTextures,
    /// The fluid an empty container draws; `minecraft:empty` draws no fluid layer.
    pub fluid: String,
    /// The cover masks `base` rather than drawing itself (`cover_is_mask`).
    pub cover_is_mask: bool,
    /// Turn the model upside down for a fluid lighter than air (`flip_gas`, which NeoForge
    /// checks with `FluidType.isLighterThanAir`). Unsupported: nothing reads it, because no
    /// fluid's appearance carries density yet, so a gas would be drawn the right way up.
    /// A known gap until fluids have density metadata.
    pub flip_gas: bool,
    /// Draw a light-emitting fluid's front and back at full brightness, unshaded
    /// (`apply_fluid_luminosity`). Not drawn yet: an item layer carries no light, so lava
    /// is lit like the rest of the item. A known gap, on by default.
    pub apply_fluid_luminosity: bool,
    /// Draw the fluid in the cutout sheet even when its sprite has translucent pixels
    /// (`force_opaque_fluid`). Not drawn yet: an item layer's translucency comes from its
    /// sprite, so water stays translucent. A known gap, on by default.
    pub force_opaque_fluid: bool,
}
impl FluidContainer {
    /// `DynamicFluidContainerModel.Unbaked.CODEC`: `textures` and `fluid` required, and four
    /// optional booleans with their defaults (`flip_gas` false, `cover_is_mask`,
    /// `apply_fluid_luminosity` and `force_opaque_fluid` true).
    pub fn decode(m: &Map<String, Value>) -> Result<Self> {
        let flag = |key: &str, default: bool| get(m, key).map_or(Ok(default), boolean);
        Ok(Self {
            textures: FluidContainerTextures::decode(m)?,
            fluid: ident(required(m, "fluid")?)?,
            cover_is_mask: flag("cover_is_mask", true)?,
            flip_gas: flag("flip_gas", false)?,
            apply_fluid_luminosity: flag("apply_fluid_luminosity", true)?,
            force_opaque_fluid: flag("force_opaque_fluid", true)?,
        })
    }
}

/// NeoForge's own `neoforge:item/bucket` (and Forge's `forge:item/bucket`), which a bucket model
/// names as its parent: the loader with the vanilla bucket under the fluid mask. Horizon ships no
/// `neoforge` assets, so a pack that does not carry the file gets this.
const BUCKET_PARENT: &str = r#"{"loader":"neoforge:fluid_container","fluid":"minecraft:empty",
    "textures":{"base":"minecraft:item/bucket","fluid":"neoforge:item/mask/bucket_fluid"}}"#;

/// The `neoforge:fluid_container` loader of a model file (the form before item definitions had
/// the node type) for `model`, its parents' `loader`, `fluid`, flags and `textures` under its own;
/// `None` when no model of the chain names the loader. `read` answers a model id's file text.
/// A `fluid` mask that `has_texture` denies is dropped, so the container draws without the
/// fluid layer rather than with the missing sprite.
pub fn from_model_chain(
    model: &str,
    read: &dyn Fn(&str) -> Option<String>,
    has_texture: &dyn Fn(&str) -> bool,
) -> Option<FluidContainer> {
    let mut merged = Map::new();
    let mut textures = Map::new();
    let mut next = Some(model.to_owned());
    for _ in 0..8 {
        let Some(id) = next.take() else { break };
        let text = read(&id).or_else(|| {
            matches!(id.as_str(), "neoforge:item/bucket" | "forge:item/bucket")
                .then(|| BUCKET_PARENT.to_owned())
        });
        let Value::Object(m) = serde_json::from_str::<Value>(&text?).ok()? else {
            return None;
        };
        // Nearer models win: only keys the chain below hasn't set.
        for (key, value) in &m {
            match (key.as_str(), value) {
                ("parent", Value::String(parent)) => {
                    next = ident(&Value::String(parent.clone())).ok();
                }
                ("textures", Value::Object(t)) => {
                    for (k, v) in t {
                        textures.entry(k.clone()).or_insert(v.clone());
                    }
                }
                _ => {
                    merged.entry(key.clone()).or_insert(value.clone());
                }
            }
        }
    }
    if merged.get("loader")?.as_str()? != "neoforge:fluid_container" {
        return None;
    }
    if let Some(mask) = textures.get("fluid").and_then(Value::as_str)
        && !ident(&Value::String(mask.to_owned())).is_ok_and(|id| has_texture(&id))
    {
        textures.remove("fluid");
    }
    merged.insert("textures".into(), Value::Object(textures));
    FluidContainer::decode(&merged).ok()
}
