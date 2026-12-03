use super::{FluidFile, FluidLook, WorldFluid};
use mod_vocab::wire::{Reader, Wire, WireError, Writer};

fn round<T: Wire + PartialEq + std::fmt::Debug>(value: T) {
    let mut out = Writer::new();
    out.put(&value);
    assert_eq!(out.error(), None);
    assert_eq!(Reader::decode::<T>(out.bytes()).unwrap(), value);
    for end in 0..out.bytes().len() {
        assert!(Reader::decode::<T>(&out.bytes()[..end]).is_err());
    }
}

#[test]
fn fluid_wire_round_trips_and_truncation() {
    round(WorldFluid {
        tick_delay: 12,
        drop_off: 2,
        slope_find_distance: 3,
        source_conversion: true,
        bucket: false,
        explosion_resistance: 2.5,
        bucket_fill_sound: Some("a:item.oil.fill".into()),
        bucket_empty_sound: None,
        light_level: 7,
        density: -5,
        motion_scale: 0.02,
        can_swim: true,
        supports_boating: true,
        swim_sound: Some("a:fluid.oil.swim".into()),
        splash_sound: Some("a:fluid.oil.splash".into()),
        path_type: Some("lava".into()),
        ..WorldFluid::default()
    });
    round(FluidLook {
        id: "a:oil".into(),
        sprite: Some("a:block/oil".into()),
        tint: Some(0x3F2A10),
        fog: Some(0x203050),
        screen_overlay: Some("a:gui/oil_overlay".into()),
        world: Some(WorldFluid {
            tick_delay: 9,
            drop_off: 3,
            slope_find_distance: 2,
            source_conversion: false,
            bucket: true,
            explosion_resistance: 100.0,
            bucket_fill_sound: None,
            bucket_empty_sound: Some("a:item.oil.empty".into()),
            ..WorldFluid::default()
        }),
    });
    round(FluidFile {
        sprite: Some("a:block/brine".into()),
        tint: Some(0x123456),
        fog: None,
        screen_overlay: None,
        world: None,
    });
}

#[test]
fn a_world_fluid_block_carries_its_explosion_resistance() {
    let world = WorldFluid {
        explosion_resistance: 4.0,
        ..WorldFluid::default()
    };
    let look = FluidLook {
        id: "a:oil".into(),
        sprite: None,
        tint: None,
        fog: None,
        screen_overlay: None,
        world: Some(world.clone()),
    };
    let block = look.world_block().unwrap();
    assert_eq!(block.properties.explosion_resistance, Some(4.0));
    assert_eq!(WorldFluid::default().explosion_resistance, 100.0);
    for bad in [-1.0, f32::NAN, f32::INFINITY] {
        assert!(
            WorldFluid {
                explosion_resistance: bad,
                ..world.clone()
            }
            .check()
            .is_err()
        );
    }
}

#[test]
fn a_world_fluids_bucket_sounds_must_be_namespaced_ids() {
    let sounds = |fill: Option<&str>, empty: Option<&str>| WorldFluid {
        bucket_fill_sound: fill.map(Into::into),
        bucket_empty_sound: empty.map(Into::into),
        ..WorldFluid::default()
    };
    assert!(
        sounds(Some("a:item.oil.fill"), Some("a:oil/empty"))
            .check()
            .is_ok()
    );
    assert!(sounds(None, None).check().is_ok());
    for bad in ["oil", "A:oil", "a:", ":oil", "a:oil fill"] {
        assert!(sounds(Some(bad), None).check().is_err(), "{bad}");
        assert!(sounds(None, Some(bad)).check().is_err(), "{bad}");
    }
}

#[test]
fn fluid_wire_invalid_option_tag() {
    assert_eq!(Reader::decode::<FluidFile>(&[2]), Err(WireError::Tag(2)));
    // Empty id followed by an invalid sprite Option tag.
    assert_eq!(
        Reader::decode::<FluidLook>(&[0, 0, 0, 0, 2]),
        Err(WireError::Tag(2))
    );
}

#[test]
fn a_world_fluids_type_properties_are_checked_and_default_neutral() {
    let base = WorldFluid::default();
    assert_eq!((base.light_level, base.density, base.motion_scale), (0, 1000, 0.014));
    assert_eq!(base.fall_distance_modifier, 1.0);
    assert!(!(base.can_swim || base.can_drown || base.can_extinguish || base.can_hydrate));
    assert!(!(base.can_push_entity || base.supports_boating));
    assert!(base.check().is_ok());
    for good in ["blocked", "open", "walkable", "water", "lava", "damaging", "fire", "damage_cautious"] {
        assert!(WorldFluid { path_type: Some(good.into()), ..base.clone() }.check().is_ok());
    }
    for bad in [
        WorldFluid { light_level: 16, ..base.clone() },
        WorldFluid { motion_scale: -0.1, ..base.clone() },
        WorldFluid { motion_scale: f64::NAN, ..base.clone() },
        WorldFluid { fall_distance_modifier: -1.0, ..base.clone() },
        WorldFluid { fall_distance_modifier: f32::INFINITY, ..base.clone() },
        WorldFluid { swim_sound: Some("no_namespace".into()), ..base.clone() },
        WorldFluid { splash_sound: Some("A:Bad".into()), ..base.clone() },
        WorldFluid { path_type: Some("quicksand".into()), ..base.clone() },
    ] {
        assert!(bad.check().is_err());
    }
    let look = FluidLook {
        id: "a:oil".into(),
        sprite: None,
        tint: None,
        fog: None,
        screen_overlay: None,
        world: Some(WorldFluid { light_level: 9, ..base }),
    };
    assert_eq!(look.world_block().unwrap().properties.light, Some(9));
}
