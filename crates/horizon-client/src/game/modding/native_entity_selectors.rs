//! Mods' selector tokens (`@allies`, NeoForge's `EntitySelectorManager`): the base selections
//! the command registries parse them with, and their types' filter over the candidates.
use super::Game;
use super::commands::Target;
use horizon_client::command::args::Selector;
use horizon_client_core::registries::{SelectorOption, SelectorToken};
use mod_api::SelectorSort;

/// The frozen base selections validated when the installed mods registered their tokens.
pub(super) fn selector_tokens() -> Vec<SelectorToken> {
    mod_api::__private::entity_selector_types()
        .map(|(name, base)| SelectorToken {
            name: name.to_owned(),
            tooltip: base.tooltip.clone(),
            players_only: base.players_only,
            limit: base.limit.map_or(usize::MAX, |limit| limit as usize),
            sort: match base.sort {
                SelectorSort::Nearest => "nearest",
                SelectorSort::Furthest => "furthest",
                SelectorSort::Random => "random",
                _ => "arbitrary",
            },
        })
        .collect()
}

/// The `[name=value]` options the installed mods registered, each checking its value with the
/// mod's handler; a panicking handler refuses the value as an unanswered command.
pub(super) fn selector_options() -> Vec<SelectorOption> {
    mod_api::__private::entity_selector_options()
        .map(|(name, description, repeatable, option)| SelectorOption {
            name: name.to_owned(),
            description: description.to_owned(),
            repeatable,
            check: std::sync::Arc::new(move |value, negated| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    option.parse(value, negated)
                }))
                    .unwrap_or_else(|_| Err(horizon_client_core::lang::get("command.failed")))
            }),
        })
        .collect()
}

impl Game<'_> {
    /// `select_in_level`, then only the candidates a mod's token type and mods' options keep:
    /// after the base selection and vanilla's options, before sorting and the limit. A vanilla
    /// selector costs nothing more.
    pub(super) fn native_selector_kept(
        &mut self,
        s: &Selector,
        candidates: Vec<Target>,
        origin: [f64; 3],
    ) -> Vec<(Target, f64)> {
        let selected = self.select_in_level(candidates, s, origin);
        if s.token.is_none() && s.options.is_empty() {
            return selected;
        }
        let selector = match &s.token {
            Some(token) => match mod_api::__private::entity_selector_type(token) {
                Some(selector) => Some(selector),
                None => return Vec::new(),
            },
            None => None,
        };
        let Some(options) = s
            .options
            .iter()
            .map(|(name, value, negated)| {
                mod_api::__private::entity_selector_option(name).map(|o| (o, value, *negated))
            })
            .collect::<Option<Vec<_>>>()
        else {
            return Vec::new();
        };
        let Ok(source) = self.native_command_origin(self.ui.registries.permission) else {
            return Vec::new();
        };
        selected
            .into_iter()
            .filter(|(target, _)| {
                let Some(entity) = self.native_command_entity_target(*target) else {
                    return false;
                };
                let host: &mut dyn mod_api::ServerHost = self;
                // A panicking type or option keeps nothing, as an unanswered predicate.
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    selector.is_none_or(|selector| selector.matches(&mut *host, &source, entity))
                        && options.iter().all(|(option, value, negated)| {
                            option.matches(&mut *host, &source, value, *negated, entity)
                        })
                }))
                .unwrap_or(false)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_core::geometry::Vec3;
    use std::sync::{Arc, Mutex};

    struct Teammates(Arc<Mutex<Vec<(mod_api::CommandSource, u32)>>>);
    impl mod_api::EntitySelectorType for Teammates {
        fn base(&self) -> mod_api::SelectorBase {
            mod_api::SelectorBase::new(false, Some(1), SelectorSort::Nearest, "test.allies")
        }
        fn matches(
            &self,
            _: &mut dyn mod_api::ServerHost,
            source: &mod_api::CommandSource,
            entity: mod_api::EntityRef,
        ) -> bool {
            self.0.lock().unwrap().push((source.clone(), entity.id()));
            match entity.id() {
                112 | 115 => true, // This mod's allied roster, distinct from player ids.
                113 => panic!("fixture predicate failure"),
                _ => false,
            }
        }
    }
    struct TeamMod(Arc<Mutex<Vec<(mod_api::CommandSource, u32)>>>);
    #[mod_api::__subscriptions]
    impl mod_api::Hooks for TeamMod {
        fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
            r.register_entity_selector("allies", Teammates(self.0.clone()));
        }
    }

    /// `test:tall`: `true` keeps this mod's tall roster, `false` the rest; `!` flips it.
    struct Tall;
    impl mod_api::EntitySelectorOption for Tall {
        fn parse(&self, value: &str, _: bool) -> Result<(), String> {
            match value {
                "true" | "false" => Ok(()),
                _ => Err(format!("tall is true or false, not {value}")),
            }
        }
        fn matches(
            &self,
            _: &mut dyn mod_api::ServerHost,
            _: &mod_api::CommandSource,
            value: &str,
            negated: bool,
            entity: mod_api::EntityRef,
        ) -> bool {
            (matches!(entity.id(), 112 | 115) == (value == "true")) != negated
        }
    }
    struct TallMod;
    #[mod_api::__subscriptions]
    impl mod_api::Hooks for TallMod {
        fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
            r.register_entity_selector_option("test:tall", "test.option.tall", true, Tall);
        }
    }

    #[test]
    #[ignore = "daily"]
    fn a_mod_option_parsed_from_the_command_keeps_only_the_entities_its_predicate_matches() {
        let mods: mod_api::Mods =
            vec![mod_api::ModEntry::new("option_fixture", Box::new(TallMod))].into();
        crate::game::api_values::install_parts(&mods).unwrap();
        mod_platform::testing::with_mods(mods, || {
            crate::game::native_guest_turn_tests::with_guests(|game| {
                game.build_registries();
                game.as_guest(12, |game| {
                    let kind = game.res.mob_types().get("minecraft:pig").unwrap().clone();
                    for (id, x) in [(111, 1.0), (112, 2.0), (113, 1.5), (115, 3.0)] {
                        game.mobs.push(horizon_client::mobs::Mob::new(
                            id,
                            kind.clone(),
                            Vec3::new(x, 0.0, 0.0),
                            0.0,
                        ));
                    }
                    let mut select = |text: &str| {
                        let mut reader = horizon_client::command::Reader::new(text);
                        let selector = horizon_client::command::selector::parse(
                            &mut reader,
                            &game.ui.registries,
                            true,
                        )?;
                        Ok::<_, horizon_client::command::CommandError>(game.select(&selector))
                    };
                    let tall = select("@e[type=minecraft:pig,test_tall=true]").unwrap();
                    assert_eq!(tall.len(), 2);
                    assert!(tall.contains(&Target::Mob(112)) && tall.contains(&Target::Mob(115)));
                    let short = select("@e[type=minecraft:pig,test_tall=!true]").unwrap();
                    assert_eq!(short.len(), 2);
                    assert!(short.contains(&Target::Mob(111)) && short.contains(&Target::Mob(113)));
                    let error = select("@e[test_tall=very]").unwrap_err();
                    assert_eq!(error.message.plain(), "tall is true or false, not very");
                });
            });
        });
    }

    #[test]
    #[ignore = "daily"]
    fn synced_selector_tokens_survive_client_registry_refresh() {
        super::super::native_entity_refs::tests::with_game(|game| {
            game.options.execution_role = super::super::execution_role::ExecutionRole::Client;
            game.options.dedicated = None;
            let (client, _server) = horizon_protocol::connection::Pipe::pair();
            game.connect_local(client, "SelectorSyncTest").unwrap();
            let tokens = vec![SelectorToken {
                name: "remote_allies".into(),
                tooltip: "test.remote_allies".into(),
                players_only: true,
                limit: 1,
                sort: "nearest",
            }];
            game.apply_packet(horizon_protocol::packets::play::Clientbound::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: horizon_client::lan::commands::selector_sync::CHANNEL.into(),
                    data: horizon_client::lan::commands::selector_sync::encode(&tokens),
                },
            ))
            .unwrap();
            assert_eq!(game.ui.registries.selector_tokens, tokens);
            game.build_registries();
            assert_eq!(game.ui.registries.selector_tokens, tokens);
            for data in [
                vec![2],
                vec![9],
                horizon_client::lan::commands::selector_sync::encode(&tokens),
            ] {
                game.apply_packet(horizon_protocol::packets::play::Clientbound::CustomPayload(
                    horizon_protocol::packets::configuration::CustomPayload {
                        channel: horizon_client::lan::commands::selector_sync::CHANNEL.into(),
                        data,
                    },
                ))
                .unwrap();
                assert!(game.ui.registries.selector_tokens.is_empty());
            }
        });
    }

    #[test]
    #[ignore = "daily"]
    fn nearest_teammate_filters_before_limit_and_drops_false_and_panicking_candidates() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
            "selector_fixture",
            Box::new(TeamMod(calls.clone())),
        )]
        .into();
        crate::game::api_values::install_parts(&mods).unwrap();
        mod_platform::testing::with_mods(mods, || {
            crate::game::native_guest_turn_tests::with_guests(|game| {
                game.build_registries();
                // A body and level UUID alone do not identify a server command
                // source. Enter a real guest turn so its UUID/name/permission
                // and entity identity are installed by the production path.
                game.as_guest(12, |game| {
                    let kind = game.res.mob_types().get("minecraft:pig").unwrap().clone();
                    for (id, x) in [(111, 1.0), (112, 2.0), (113, 1.5), (114, 0.5), (115, 3.0)] {
                        game.mobs.push(horizon_client::mobs::Mob::new(
                            id,
                            kind.clone(),
                            Vec3::new(x, 0.0, 0.0),
                            0.0,
                        ));
                    }
                    let selector = Selector {
                        kind: 'e',
                        include_entities: true,
                        token: Some("allies".into()),
                        limit: 1,
                        sort: horizon_client::command::args::Sort::Nearest,
                        pos: [Some(0.0); 3],
                        ..Default::default()
                    };
                    assert_eq!(game.select(&selector), [Target::Mob(112)]);
                    let calls = calls.lock().unwrap();
                    for id in [111, 112, 113, 114, 115] {
                        let (source, _) = calls
                            .iter()
                            .find(|(_, candidate)| *candidate == id)
                            .expect("every mob must be filtered before limit");
                        let mod_api::CommandSource::Player { player, .. } = source else {
                            panic!("expected the acting player source");
                        };
                        assert_eq!(player.uuid(), 12);
                        assert_eq!(player.entity().id(), 12);
                    }
                });
            });
        });
    }
}
