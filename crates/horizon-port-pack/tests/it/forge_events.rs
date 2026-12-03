//! Forge 1.20.1 names read from a jar's class files and answered as NeoForge 26.3's.
use horizon_port_pack::{
    classes,
    events::{self, Catalog, Status},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
};

/// A class of a Forge mod: `onTick` is `@SubscribeEvent` (Forge's annotation) and takes
/// `TickEvent$PlayerTickEvent`; it reads `ForgeCapabilities.ITEM_HANDLER` and names
/// `IForgeItem`, `LazyOptional`, `SimpleChannel`, `ForgeHooks` and the event class `LivingHurtEvent`.
fn forge_listener(name: &str) -> Vec<u8> {
    fn utf(pool: &mut Vec<Vec<u8>>, s: &str) -> u16 {
        let mut e = vec![1];
        e.extend((s.len() as u16).to_be_bytes());
        e.extend(s.as_bytes());
        pool.push(e);
        pool.len() as u16
    }
    fn entry(pool: &mut Vec<Vec<u8>>, tag: u8, refs: &[u16]) -> u16 {
        let mut e = vec![tag];
        for r in refs {
            e.extend(r.to_be_bytes());
        }
        pool.push(e);
        pool.len() as u16
    }
    fn class(pool: &mut Vec<Vec<u8>>, name: &str) -> u16 {
        let n = utf(pool, name);
        entry(pool, 7, &[n])
    }
    let mut pool = Vec::new();
    let this = class(&mut pool, name);
    let object = class(&mut pool, "java/lang/Object");
    let subscribe = utf(
        &mut pool,
        "Lnet/minecraftforge/eventbus/api/SubscribeEvent;",
    );
    let annotations = utf(&mut pool, "RuntimeVisibleAnnotations");
    let on_tick = utf(&mut pool, "onTick");
    let tick = utf(
        &mut pool,
        "(Lnet/minecraftforge/event/TickEvent$PlayerTickEvent;)V",
    );
    let hurt = utf(
        &mut pool,
        "(Lnet/minecraftforge/event/entity/living/LivingHurtEvent;)V",
    );
    entry(&mut pool, 16, &[hurt]);
    for named in [
        "net/minecraftforge/common/extensions/IForgeItem",
        "net/minecraftforge/common/util/LazyOptional",
        "net/minecraftforge/network/simple/SimpleChannel",
        "net/minecraftforge/common/ForgeHooks",
        "net/minecraftforge/registries/DeferredRegister",
        "net/minecraftforge/event/TickEvent",
    ] {
        class(&mut pool, named);
    }
    let caps = class(
        &mut pool,
        "net/minecraftforge/common/capabilities/ForgeCapabilities",
    );
    let field = utf(&mut pool, "ITEM_HANDLER");
    let field_type = utf(
        &mut pool,
        "Lnet/minecraftforge/common/capabilities/Capability;",
    );
    let nat = entry(&mut pool, 12, &[field, field_type]);
    entry(&mut pool, 9, &[caps, nat]);
    let mut out = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 61];
    out.extend(((pool.len() + 1) as u16).to_be_bytes());
    for e in &pool {
        out.extend(e);
    }
    out.extend([0, 0x21]);
    out.extend(this.to_be_bytes());
    out.extend(object.to_be_bytes());
    out.extend([0, 0, 0, 0]); // interfaces, fields
    out.extend([0, 1]); // methods
    let mut body = vec![0, 1];
    body.extend(subscribe.to_be_bytes());
    body.extend([0, 0]);
    out.extend([0, 1]);
    out.extend(on_tick.to_be_bytes());
    out.extend(tick.to_be_bytes());
    out.extend([0, 1]);
    out.extend(annotations.to_be_bytes());
    out.extend((body.len() as u32).to_be_bytes());
    out.extend(body);
    out.extend([0, 0]); // class attributes
    out
}

fn catalog() -> Catalog {
    Catalog::parse(events::CATALOG).unwrap()
}

#[test]
fn a_forge_class_names_its_events_capabilities_extensions_and_classes() {
    let class = classes::parse(&forge_listener("a/Listener")).unwrap();
    let listens: Vec<&str> = class.listens.iter().map(String::as_str).collect();
    assert_eq!(
        listens,
        [
            "net/minecraftforge/event/TickEvent$PlayerTickEvent",
            "net/minecraftforge/event/entity/living/LivingHurtEvent",
        ]
    );
    let capabilities: Vec<&str> = class.capabilities.iter().map(String::as_str).collect();
    assert_eq!(capabilities, ["Capabilities.ItemHandler.BLOCK"]);
    let extensions: Vec<&str> = class.extensions.iter().map(String::as_str).collect();
    assert_eq!(extensions, ["IItemExtension"]);
    // Events and extensions are not "classes"; the rest are.
    let forge: Vec<&str> = class.forge.iter().map(String::as_str).collect();
    assert_eq!(
        forge,
        [
            "net/minecraftforge/common/ForgeHooks",
            "net/minecraftforge/common/capabilities/ForgeCapabilities",
            "net/minecraftforge/common/util/LazyOptional",
            "net/minecraftforge/network/simple/SimpleChannel",
            "net/minecraftforge/registries/DeferredRegister",
        ]
    );
}

#[test]
fn the_neoforge_extension_names_are_found_whichever_loader_names_them() {
    for (class, name) in [
        (
            "net/minecraftforge/common/extensions/IForgeBlock",
            "IBlockExtension",
        ),
        (
            "net/minecraftforge/common/extensions/IForgeItemStack",
            "IItemStackExtension",
        ),
        (
            "net/minecraftforge/common/extensions/IForgeShearable",
            "IShearable",
        ),
        (
            "net/neoforged/neoforge/common/extensions/IBlockEntityExtension",
            "IBlockEntityExtension",
        ),
    ] {
        assert_eq!(
            classes::extension_name(class).as_deref(),
            Some(name),
            "{class}"
        );
    }
    assert_eq!(
        classes::extension_name("net/minecraftforge/common/ForgeHooks"),
        None
    );
    assert_eq!(
        classes::extension_name("net/minecraftforge/common/extensions/IForgeUnknown"),
        None
    );
}

#[test]
fn forge_event_names_resolve_to_neoforge_26_3_hooks() {
    let c = catalog();
    for (forge, neo) in [
        ("TickEvent.PlayerTickEvent", "PlayerTickEvent"),
        ("TickEvent.ServerTickEvent", "ServerTickEvent"),
        ("TickEvent.LevelTickEvent", "LevelTickEvent"),
        ("TickEvent.ClientTickEvent", "ClientTickEvent"),
        ("LivingEvent.LivingTickEvent", "EntityTickEvent"),
        ("LivingHurtEvent", "LivingIncomingDamageEvent"),
        ("LivingAttackEvent", "LivingIncomingDamageEvent"),
        ("LivingSetAttackTargetEvent", "LivingChangeTargetEvent"),
        ("RenderGuiOverlayEvent.Pre", "RenderGuiLayerEvent.Pre"),
        ("RegisterGuiOverlaysEvent", "RegisterGuiLayersEvent"),
        ("MobSpawnEvent.FinalizeSpawn", "FinalizeSpawnEvent"),
    ] {
        let (status, under) = c.status(forge);
        assert_eq!(under.as_deref(), Some(neo), "{forge}");
        assert!(
            matches!(
                status,
                Status::Hooked(_) | Status::Phase(_) | Status::Api(_)
            ),
            "{forge}: {status:?}"
        );
    }
    // A name NeoForge kept needs no mapping.
    let (status, under) = c.status("LivingDeathEvent");
    assert!(matches!(status, Status::Hooked(_)));
    assert_eq!(under, None);
    // The registration event Forge fired for a provider per object.
    assert!(matches!(
        c.status("AttachCapabilitiesEvent").0,
        Status::Api(_)
    ));
    assert!(matches!(
        c.status("SpawnPlacementRegisterEvent").0,
        Status::Api(_)
    ));
    assert!(matches!(c.status("IBlockExtension").0, Status::Api(_)));
    // Forge's capability field, through NeoForge 20.4's name to 26.3's.
    let (status, under) = c.status("Capabilities.ItemHandler.BLOCK");
    assert!(
        matches!(status, Status::Hooked(_) | Status::Api(_)),
        "{status:?}"
    );
    assert_eq!(under.as_deref(), Some("Capabilities.Item.BLOCK"));
    // An event with no known successor stays missing.
    assert_eq!(c.status("MadeUpForgeEvent"), (Status::Missing, None));
}

#[test]
fn the_report_of_a_forge_jar_lists_mapped_and_unmapped_references() {
    let dir = std::env::temp_dir().join(format!("horizon-forge-events-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("old.jar");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("a/Listener.class", options).unwrap();
    zip.write_all(&forge_listener("a/Listener")).unwrap();
    zip.start_file("META-INF/mods.toml", options).unwrap();
    zip.write_all(b"[[mods]]\nmodId=\"oldmod\"\nversion=\"1\"\n")
        .unwrap();
    zip.finish().unwrap();
    let report = events::report(&path, events::CATALOG).unwrap();
    assert!(report.contains("`TickEvent.PlayerTickEvent`"), "{report}");
    assert!(report.contains("(as `PlayerTickEvent`)"), "{report}");
    assert!(
        report.contains("(as `LivingIncomingDamageEvent`)"),
        "{report}"
    );
    assert!(report.contains("`IItemExtension`"), "{report}");
    assert!(report.contains("Forge classes (not events)"), "{report}");
    assert!(
        report.contains(
            "| `registries.DeferredRegister` | net.neoforged.neoforge.registries.DeferredRegister |"
        ),
        "{report}"
    );
    // ForgeHooks has no entry: said as unmapped, with an empty NeoForge cell.
    assert!(
        report.contains("| `common.ForgeHooks` | | 1 | oldmod |"),
        "{report}"
    );
    assert!(
        report.contains("4 mapped to a NeoForge 26.3 name, 1 unmapped"),
        "{report}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_forge_table_is_empty_without_forge_classes() {
    let mut mods: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    mods.insert("a".into(), BTreeSet::new());
    assert_eq!(events::forge_table(&mods), "");
}
