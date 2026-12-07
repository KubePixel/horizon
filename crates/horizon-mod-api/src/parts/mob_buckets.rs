use super::*;

impl MobBucketsRegistrar for PartRegistrar {
    fn add_mob_bucket(
        &mut self,
        bucket_item: &str,
        entity: &str,
        fill_sound: &str,
        empty_sound: &str,
    ) {
        let item = if bucket_item.contains(':') {
            bucket_item.to_owned()
        } else {
            format!("{}:{bucket_item}", self.mod_id)
        };
        let owned = crate::Identifier::parse_namespaced(&item)
            .is_some_and(|id| id.namespace() != "minecraft" && owns_namespace(self.mod_id, id.namespace()));
        let valid = |id: &str| namespaced(id) && crate::Identifier::parse(id).is_ok();
        if !owned || !valid(entity) || !valid(fill_sound) || !valid(empty_sound) {
            self.refused.push(format!(
                "mod {} registered an invalid mob bucket {bucket_item:?} for {entity:?}",
                self.mod_id
            ));
        } else if self.mob_buckets.iter().any(|bucket| bucket.item == item) {
            self.refused.push(format!(
                "mod {} registered mob bucket {item} twice",
                self.mod_id
            ));
        } else {
            self.mob_buckets.push(MobBucketDeclaration {
                item,
                entity: entity.to_owned(),
                fill_sound: fill_sound.to_owned(),
                empty_sound: empty_sound.to_owned(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mob_buckets_register_and_refuse_foreign_duplicate_and_malformed_ones() {
        let mut registrar = PartRegistrar::new("demo");
        let fish = "minecraft:item.bucket.fill_fish";
        let empty = "minecraft:item.bucket.empty_fish";
        registrar.add_mob_bucket("ghoul_bucket", "demo:ghoul", fish, empty);
        registrar.add_mob_bucket("demo:imp_bucket", "minecraft:axolotl", fish, empty);
        assert_eq!(registrar.mob_buckets.len(), 2);
        assert_eq!(registrar.mob_buckets[0].item, "demo:ghoul_bucket");
        for (item, entity, sound) in [
            ("demo:ghoul_bucket", "demo:ghoul", fish),
            ("other:ghoul_bucket", "demo:ghoul", fish),
            ("minecraft:bucket", "demo:ghoul", fish),
            ("demo:b", "ghoul", fish),
            ("demo:b", "demo:ghoul", "Not A Sound"),
        ] {
            registrar.add_mob_bucket(item, entity, sound, empty);
        }
        assert_eq!(registrar.mob_buckets.len(), 2);
        assert_eq!(registrar.refused.len(), 5);
    }
}
