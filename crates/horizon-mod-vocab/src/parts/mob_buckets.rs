use super::*;

/// One `MobBucketItem` a mod registered: the bucket item, the mob it holds and its sounds.
#[derive(Clone, Debug, PartialEq, Eq)]
// hidden: engine registry installation; mods declare buckets through Registrar.
#[doc(hidden)]
pub struct MobBucketDeclaration {
    /// The bucket item, `<namespace>:<path>`.
    pub item: String,
    /// The entity type it holds and releases.
    pub entity: String,
    /// The sound event played as a mob is scooped up.
    pub fill_sound: String,
    /// The sound event played as the bucket is emptied.
    pub empty_sound: String,
}

/// Registrar operations for mob buckets.
pub trait MobBucketsRegistrar {
    /// Register `bucket_item` as the bucket of entity type `entity`: NeoForge's
    /// `MobBucketItem` of a mod's mob. Called from `Hooks::register`; see
    /// `register_mob_bucket` on `dyn Registrar`.
    fn add_mob_bucket(&mut self, bucket_item: &str, entity: &str, fill_sound: &str, empty_sound: &str);
}

/// The mob buckets registered at startup, for the executable to hand to the engine.
// hidden: engine registry installation; mods declare buckets through Registrar.
#[doc(hidden)]
pub fn mob_bucket_declarations() -> &'static [MobBucketDeclaration] {
    installed().map_or(&[], |installed| installed.mob_buckets.as_slice())
}

impl dyn Registrar + '_ {
    /// Register item `bucket_item` (`mymod:ghoul_bucket`, a bare path is the mod's) as the bucket
    /// of entity type `entity` (`mymod:ghoul`), as a `MobBucketItem` is made for a mod's mob. A
    /// water bucket used on a living `entity` of that type picks it up: the mob is removed and
    /// the player gets the bucket, holding the mob's health, flags and name as the vanilla fish
    /// buckets do (`player_bucket_entity` is heard). Used on a block, the bucket places water
    /// and releases a mob of that type with that saved data; a dispenser does the same.
    /// `fill_sound` and `empty_sound` are sound event ids (`minecraft:item.bucket.fill_fish`,
    /// `minecraft:item.bucket.empty_fish`). The item's own definition (a template over a vanilla
    /// bucket, its model) is declared as any item is. The item id must be in a namespace the
    /// calling mod owns; an id registered twice, or a malformed id, entity or sound, refuses the
    /// mod at startup, naming it.
    pub fn register_mob_bucket(
        &mut self,
        bucket_item: &str,
        entity: &str,
        fill_sound: &str,
        empty_sound: &str,
    ) {
        self.add_mob_bucket(bucket_item, entity, fill_sound, empty_sound);
    }
}
