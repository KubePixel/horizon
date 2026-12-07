//! Seats on moving structures (`Game::level_mount_structure_seat`): an invisible armor stand the
//! engine keeps at a cell-local point of the structure and the rider sits on, so the game's own
//! seat rules carry the rest: the rider's position follows the stand on the server and on
//! clients, falls end, and sneaking gets off.
use crate::game::{Game, commands::Target};
use horizon_core::geometry::Vec3;
use horizon_world::carrier::contact::RigidTransform;

/// How far an invisible marker stand sits above the player's feet: `Avatar`'s vehicle attachment.
const SEAT_RISE: f64 = 0.6;

/// One seat: whose it is, where on the structure, and the stand holding the rider.
pub(in crate::game) struct StructureSeat {
    pub structure: u128,
    pub rider: mod_api::EntityRef,
    pub stand: mod_api::EntityRef,
    pub local: [f64; 3],
}

impl Game<'_> {
    /// Seats `player` on `structure` at the cell-local point `local` (the feet of the seated
    /// player: a cell's centre is its offset plus 0.5). Server-side. The player then rides with
    /// the structure through every move, turn included, takes no fall damage, and gets off by
    /// sneaking (or by `level_dismount_structure_seat`, or when the structure lands or goes).
    /// A player already seated on a structure moves to the new seat. Refusals are whole: those
    /// of a structure step, `Failed` for a non-finite `local` or a player who cannot ride.
    pub(crate) fn level_mount_structure_seat(
        &mut self,
        level: mod_api::LevelRef,
        structure: mod_api::StructureRef,
        player: mod_api::PlayerRef,
        local: [f64; 3],
    ) -> Result<(), mod_api::StructureRefusal> {
        use mod_api::StructureRefusal as R;
        let index = self.movable_structure(level, structure)?;
        if !local.iter().all(|v| v.is_finite()) {
            return Err(R::Failed);
        }
        let placement = self.live_structures[index].carrier.transform();
        let feet = placement.to_world(Vec3::new(local[0], local[1], local[2]));
        let at = [feet.x, feet.y + SEAT_RISE, feet.z];
        self.release_seat_of(player.entity());
        // Resolved before the summon, and the acting player by its id: the residency record of a
        // body not yet ticked in reads as missing.
        let rider = if player.entity().id() == self.native_acting_entity() {
            Target::Player
        } else {
            self.native_entity_target(player.entity())
                .ok_or(R::Failed)?
        };
        let target = self
            .summon_with_nbt(
                "minecraft:armor_stand",
                at,
                "{Invisible:1b,NoGravity:1b,Marker:1b,Silent:1b}",
            )
            .ok()
            .flatten()
            .ok_or(R::Failed)?;
        let Target::Stand(id) = target else {
            return Err(R::Failed);
        };
        let Some(stand) = self.entity(id) else {
            return Err(R::Failed);
        };
        if !self.start_riding_target(rider, target, true) {
            self.entity_discard(stand);
            return Err(R::Failed);
        }
        self.structure_seats.push(StructureSeat {
            structure: structure.uuid,
            rider: player.entity(),
            stand,
            local,
        });
        Ok(())
    }

    /// Takes `player` off the seat `level_mount_structure_seat` gave them; the player stays
    /// where the seat was, as `Entity.stopRiding` leaves a rider. False for a player with no
    /// such seat. Refusals are a structure step's `Client`, `Stale` and `NotInPlace`.
    pub(crate) fn level_dismount_structure_seat(
        &mut self,
        level: mod_api::LevelRef,
        player: mod_api::PlayerRef,
    ) -> Result<bool, mod_api::StructureRefusal> {
        self.structure_level_in_place(level)?;
        Ok(self.release_seat_of(player.entity()))
    }

    /// Frees the seat `rider` holds: the rider gets off and the stand goes.
    fn release_seat_of(&mut self, rider: mod_api::EntityRef) -> bool {
        match self.structure_seats.iter().position(|s| s.rider == rider) {
            Some(i) => {
                self.release_seat(i);
                true
            }
            None => false,
        }
    }

    fn release_seat(&mut self, i: usize) {
        let seat = self.structure_seats.remove(i);
        // The acting player's record can read as missing mid-tick; the id still names the body.
        if seat.rider.id() == self.native_acting_entity() {
            self.stop_riding();
        } else {
            self.entity_stop_riding(seat.rider);
        }
        if !self.entity_discard(seat.stand) {
            self.remove_target_now(seat.stand, Target::Stand(seat.stand.id()));
        }
    }

    /// Whether `entity` sits on a structure seat.
    pub(in crate::game) fn is_structure_rider(&self, entity: mod_api::EntityRef) -> bool {
        self.structure_seats.iter().any(|s| s.rider == entity)
    }

    /// The seats of structure `uuid` follow its new placement: each stand goes to where its
    /// cell-local point now is, and the game carries the rider.
    pub(in crate::game) fn move_structure_seats(&mut self, uuid: u128, placement: RigidTransform) {
        let seats: Vec<_> = self
            .structure_seats
            .iter()
            .filter(|s| s.structure == uuid)
            .map(|s| (s.stand, s.local))
            .collect();
        for (stand, local) in seats {
            let feet = placement.to_world(Vec3::new(local[0], local[1], local[2]));
            self.entity_teleport_to(stand, [feet.x, feet.y + SEAT_RISE, feet.z], None);
        }
    }

    /// Each tick: a seat whose rider got off (sneaking, a mod, death), whose stand is gone or
    /// whose structure is no longer live is freed.
    pub(in crate::game) fn sweep_structure_seats(&mut self) {
        let mut i = 0;
        while i < self.structure_seats.len() {
            let seat = &self.structure_seats[i];
            let live = self
                .live_structures
                .iter()
                .any(|l| l.handle.uuid == seat.structure);
            let seated = self
                .entity_passengers(seat.stand)
                .is_some_and(|riders| riders.contains(&seat.rider));
            if live && seated {
                i += 1;
            } else {
                self.release_seat(i);
            }
        }
    }
}
