//! Exported selector options keep the raw value, negation, source, candidate and both answers.
use super::*;
use mod_api::{CommandSource, EntityRef, EntitySelectorOption};
struct Tall;
impl EntitySelectorOption for Tall {
    fn parse(&self, value: &str, negated: bool) -> Result<(), String> {
        match (value, negated) {
            ("true", false) => Ok(()),
            _ => Err(format!("refused {value} {negated}")),
        }
    }
    fn matches(
        &self,
        _: &mut dyn mod_api::ServerHost,
        source: &CommandSource,
        value: &str,
        negated: bool,
        entity: EntityRef,
    ) -> bool {
        matches!(source, CommandSource::Console { .. })
            && value == "true"
            && !negated
            && entity.id() == 12
    }
}
#[test]
fn wire_loopback_entity_selector_option_preserves_value_negation_and_candidate() {
    mod_api::__private::initialize().unwrap();
    let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
    struct World;
    impl mod_api::Host for World {}
    mod_api::impl_host_areas!(World);
    impl mod_api::ServerHost for World {}
    mod_api::impl_server_host_areas!(World);
    let mut out = Writer::new();
    {
        let _resources = guest::resource_scope();
        let handler: Arc<dyn EntitySelectorOption> = Arc::new(Tall);
        out.put(&handler);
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
    let handler = Reader::decode::<Arc<dyn EntitySelectorOption>>(out.bytes()).unwrap();
    assert_eq!(handler.parse("true", false), Ok(()));
    assert_eq!(
        handler.parse("maybe", true),
        Err("refused maybe true".to_owned())
    );
    let source = CommandSource::Console {
        permission: mod_api::PermissionLevel::from_level(2),
    };
    let epoch = mod_api::WorldEpoch::new(1);
    assert!(handler.matches(&mut World, &source, "true", false, EntityRef::new(epoch, 12)));
    assert!(!handler.matches(&mut World, &source, "true", true, EntityRef::new(epoch, 12)));
    assert!(!handler.matches(&mut World, &source, "true", false, EntityRef::new(epoch, 11)));
}
