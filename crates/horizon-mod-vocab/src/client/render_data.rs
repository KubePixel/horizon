//! Typed per-mod data slots on a render state (NeoForge's `IRenderStateExtension`).

/// One value in a [`RenderData`] slot. Plain values, so one shape serves native and wasm mods.
#[derive(Clone, Debug, PartialEq, horizon_mod_api_macros::Wire)]
#[non_exhaustive]
pub enum RenderValue {
    /// A flag.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A fractional number.
    Float(f64),
    /// Text.
    Text(String),
}

/// A Rust type a render data slot holds (`ContextKey<T>`'s `T`).
pub trait RenderDataType: Sized {
    /// The slot's value for `self`.
    fn wrap(self) -> RenderValue;
    /// The value back as `Self`, none when the slot holds another type.
    fn unwrap(value: &RenderValue) -> Option<Self>;
}

macro_rules! render_data_type {
    ($ty:ty, $case:ident) => {
        impl RenderDataType for $ty {
            fn wrap(self) -> RenderValue {
                RenderValue::$case(self)
            }
            fn unwrap(value: &RenderValue) -> Option<Self> {
                match value {
                    RenderValue::$case(v) => Some(v.clone()),
                    _ => None,
                }
            }
        }
    };
}
render_data_type!(bool, Bool);
render_data_type!(i64, Int);
render_data_type!(f64, Float);
render_data_type!(String, Text);

macro_rules! render_data_number {
    ($ty:ty, $case:ident, $wide:ty) => {
        impl RenderDataType for $ty {
            fn wrap(self) -> RenderValue {
                RenderValue::$case(<$wide>::from(self))
            }
            fn unwrap(value: &RenderValue) -> Option<Self> {
                match value {
                    RenderValue::$case(v) => <$ty>::try_from(*v).ok(),
                    _ => None,
                }
            }
        }
    };
}
render_data_number!(i32, Int, i64);
render_data_number!(u32, Int, i64);

impl RenderDataType for f32 {
    fn wrap(self) -> RenderValue {
        RenderValue::Float(f64::from(self))
    }
    fn unwrap(value: &RenderValue) -> Option<Self> {
        match value {
            RenderValue::Float(v) => Some(*v as f32),
            _ => None,
        }
    }
}

/// A typed key for a [`RenderData`] slot (NeoForge's `ContextKey<T>`): the name carries the value
/// type, so a mod reads and writes `T` without repeating it at each call. Make it once as a
/// `const`: `const GLOW: RenderKey<f32> = RenderKey::new("mymod:glow");`.
pub struct RenderKey<T> {
    name: &'static str,
    value: std::marker::PhantomData<fn() -> T>,
}

impl<T> RenderKey<T> {
    /// The key for slot `name` (namespace it with your mod id, `mymod:glow`).
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            value: std::marker::PhantomData,
        }
    }
    /// The slot's name.
    pub fn name(&self) -> &'static str {
        self.name
    }
}
impl<T> Clone for RenderKey<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for RenderKey<T> {}
impl<T> std::fmt::Debug for RenderKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RenderKey({})", self.name)
    }
}

/// One named slot of a [`RenderData`].
#[derive(Clone, Debug, PartialEq, horizon_mod_api_macros::Wire)]
#[non_exhaustive]
pub struct RenderSlot {
    /// The slot's key.
    pub key: String,
    /// What it holds.
    pub value: RenderValue,
}

/// The data mods attached to one render state (the level's, an entity's), keyed by a string a mod
/// namespaces with its id (`mymod:glow`): `IRenderStateExtension`'s `getRenderData`,
/// `setRenderData`, `getRenderDataOrThrow` and `getRenderDataOrDefault`.
#[derive(Clone, Debug, Default, PartialEq, horizon_mod_api_macros::Wire)]
#[non_exhaustive]
pub struct RenderData {
    slots: Vec<RenderSlot>,
}

impl RenderData {
    /// `setRenderData`: stores `value` under `key`, replacing an earlier one.
    pub fn set<T: RenderDataType>(&mut self, key: &str, value: T) {
        let value = value.wrap();
        match self.slots.iter_mut().find(|s| s.key == key) {
            Some(slot) => slot.value = value,
            None => self.slots.push(RenderSlot {
                key: key.to_owned(),
                value,
            }),
        }
    }
    /// The raw value under `key`.
    pub fn raw(&self, key: &str) -> Option<&RenderValue> {
        self.slots.iter().find(|s| s.key == key).map(|s| &s.value)
    }
    /// `getRenderData`: the value under `key`, none when unset or of another type.
    pub fn get<T: RenderDataType>(&self, key: &str) -> Option<T> {
        self.raw(key).and_then(T::unwrap)
    }
    /// `getRenderDataOrThrow`: the value under `key`; panics when unset or of another type.
    pub fn get_or_throw<T: RenderDataType>(&self, key: &str) -> T {
        self.get(key)
            .unwrap_or_else(|| panic!("no render data `{key}` of this type"))
    }
    /// `getRenderDataOrDefault`.
    pub fn get_or<T: RenderDataType>(&self, key: &str, default: T) -> T {
        self.get(key).unwrap_or(default)
    }
    /// `setRenderData(ContextKey<T>, T)`.
    pub fn set_key<T: RenderDataType>(&mut self, key: RenderKey<T>, value: T) {
        self.set(key.name, value);
    }
    /// `getRenderData(ContextKey<T>)`.
    pub fn get_key<T: RenderDataType>(&self, key: RenderKey<T>) -> Option<T> {
        self.get(key.name)
    }
    /// `getRenderDataOrThrow(ContextKey<T>)`; panics when unset.
    pub fn get_key_or_throw<T: RenderDataType>(&self, key: RenderKey<T>) -> T {
        self.get_or_throw(key.name)
    }
    /// `getRenderDataOrDefault(ContextKey<T>, T)`.
    pub fn get_key_or<T: RenderDataType>(&self, key: RenderKey<T>, default: T) -> T {
        self.get_or(key.name, default)
    }
    /// Nothing is stored.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_slots() {
        let mut data = RenderData::default();
        data.set("m:a", 3_i64);
        data.set("m:a", 4_i64);
        data.set("m:b", "x".to_string());
        assert_eq!(data.get::<i64>("m:a"), Some(4));
        assert_eq!(data.get::<bool>("m:a"), None);
        assert_eq!(data.get_or("m:c", 1.5_f64), 1.5);
        assert_eq!(data.get_or_throw::<String>("m:b"), "x");
        const GLOW: RenderKey<f32> = RenderKey::new("m:glow");
        const COUNT: RenderKey<u32> = RenderKey::new("m:count");
        data.set_key(GLOW, 0.5);
        data.set_key(COUNT, 7);
        assert_eq!(data.get_key(GLOW), Some(0.5));
        assert_eq!(data.get_key_or_throw(COUNT), 7);
        assert_eq!(data.get_key(RenderKey::<bool>::new("m:glow")), None);
        assert_eq!(data.get_key_or(RenderKey::<i32>::new("m:none"), -1), -1);
    }
}
