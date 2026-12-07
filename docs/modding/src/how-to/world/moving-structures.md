# Moving structures

A moving structure is a group of blocks lifted out of the level that moves as one body, the way
Create's contraptions move. It is not an entity. Blocks and block entities (a chest's items, a
sign's text) leave their cells and belong to the structure until it lands again. The world saves
the structure, and a crash can't lose its blocks or duplicate them.

```rust,ignore
fn lift_and_drive(host: &mut dyn ServerHost, level: LevelRef) -> Result<(), StructureRefusal> {
    // Lift a 2x1x1 platform of blocks: each cell becomes air, without drops.
    let platform = level.assemble_structure(host, &[[10, 64, 10], [11, 64, 10]])?;
    // A step of at most one block per axis. It stops against the first block in its way and
    // answers how far it went (1.0 = the whole step).
    let moved = level.move_structure(host, platform, [0.5, 0.0, 0.0])?;
    // Turn it at most 5 degrees at a time, about an axis through its local origin.
    level.rotate_structure(host, platform, [0.0, 1.0, 0.0], 5.0)?;
    level.rotate_structure(host, platform, [0.0, 1.0, 0.0], -5.0)?;
    // Land it unrotated, its origin at a block position. Its own origin puts every block back
    // where it was lifted from.
    level.disassemble_structure(host, platform, [12, 64, 10])?;
    let _ = moved;
    Ok(())
}

// A bearing turns its contraption about the centre of the block in front of it: the pivot is a
// world point, and the structure may stop at any angle and land at the nearest quarter turn.
fn bearing(host: &mut dyn ServerHost, level: LevelRef) -> Result<(), StructureRefusal> {
    let wheel = level.assemble_structure_with_pivot(
        host,
        &[[10, 64, 10], [11, 64, 10]],
        [11.5, 64.5, 10.5],
    )?;
    level.rotate_structure(host, wheel, [0.0, 1.0, 0.0], 5.0)?;
    // Later, about another point and with no block moved: the hub of another bearing.
    level.set_structure_pivot(host, wheel, [10.5, 64.5, 10.5])?;
    // Round its turn to the nearest quarter turn and land it there, states turned with it.
    level.land_structure(host, wheel)?;
    Ok(())
}
```

All the calls run on the server, in the level in place. A call that is refused moves nothing,
and the `StructureRefusal` says why.

| Call | Meaning |
| --- | --- |
| `level.assemble_structure(host, cells) -> Result<StructureRef, _>` | Lifts the blocks at `cells` (sparse, any order) into a new structure. Its local origin is the cells' minimum corner. |
| `level.assemble_structure_with_pivot(host, cells, pivot) -> Result<StructureRef, _>` | As `assemble_structure`, with the pivot at the world point `pivot` (the centre of a bearing's block, say) instead of the minimum corner. Rotation steps, the collision sweep, clients' interpolation and the saved record all go about it. |
| `level.set_structure_pivot(host, structure, pivot) -> Result<(), _>` | Moves the pivot to the world point `pivot` of where the structure stands now. No block moves, whatever its turn. |
| `level.move_structure(host, structure, delta) -> Result<f64, _>` | Sweeps it by `delta` (at most a block on each axis) until the blocks' real collision shapes meet a world block. Answers the fraction moved. |
| `level.rotate_structure(host, structure, axis, degrees) -> Result<f64, _>` | Turns it by at most 5 degrees about `axis` through its pivot. A block in the way stops it partway. |
| `level.transfer_structure(host, structure, to, origin) -> Result<StructureRef, _>` | Moves it to another level, or to another spot, unrotated, without landing it. Every cell it would sit in must hold air or a replaceable block. |
| `level.disassemble_structure(host, structure, origin) -> Result<(), _>` | Lands its blocks with its origin at `origin`, unrotated, then runs the usual neighbour updates. The handle is spent. |
| `level.land_structure(host, structure) -> Result<(), _>` | Lands it where it stands: its turn rounded to the nearest of the cube's 24 quarter turns about its pivot, each block in the cell holding its turned centre. A turn about Y turns block states as vanilla's `BlockState.rotate` does (every rotatable property, and the `rotate` of the block's Parts); a turn about a horizontal axis, where vanilla has no rule, turns `facing`, `axis` and the connection properties (`north`, `up`...) and leaves other properties as they were. Refused as `disassemble_structure` is, `Occupied` naming the first blocked cell; the structure then keeps flying. |
| `level.structures(host) -> Option<Vec<StructureRef>>` | The structures living in this level, across saves. |
| `level.structure_resident(host, structure) -> Option<bool>` | Whether every chunk column it covers is loaded. |
| `level.clip_structures(host, from, to) -> Option<StructureHit>` | The nearest structure block a ray meets: the structure, the local cell, the face (in world space) and the point. World blocks are not looked at; compare with `level.clip`. |
| `level.structure_cell_data(host, structure, local)` | Reads the saved compound of the block entity in its local cell `local`. |
| `level.set_structure_cell_data(host, structure, local, data)` | Replaces that compound. The next level save writes it. |
| `level.remove_structure_cell(host, structure, local) -> Result<String, _>` | Takes the block in that cell out for good and answers its id; refused for the structure's last block (`Empty`). No drops of its own: read the cell's data first. |
| `level.add_structure_cell(host, structure, local, state, data) -> Result<(), _>` | Puts a block into the structure at a local cell with no world block behind it, as Create's piston puts its head into the cell of the base that stays in the world. `data` is the block entity compound (its `id` names the type). Refused whole: `Occupied` (the cell holds a block), `Unsupported` (air, a compound with no `id`, or a ticking block with no carried-tick Part), `TooLarge` (coordinates are `-128..=127`), `TooManyCells`, `NotLoaded`. |
| `level.structure_pose(host, structure) -> Option<StructurePose>` | Where it stands now: `translation`, `rotation` (a unit quaternion `[w, x, y, z]`) and the local `pivot`. A local point `p` is at `translation + pivot + R * (p - pivot)`. |
| `level.structure_cells(host, structure) -> Option<Vec<([i32; 3], BlockState)>>` | The blocks it carries, each at its local cell. |
| `level.structure_to_world(host, structure, local) -> Option<[f64; 3]>` | A local point (a cell's centre is its offset plus 0.5) in the world now. |
| `level.structure_direction_to_world(host, structure, local) -> Option<[f64; 3]>` | A local direction in the world: only the turn applies. |
| `level.move_structure_detailed(host, structure, delta) -> Result<StructureMove, _>` | `move_structure` that also says what held it: `StructureMove { fraction, blocker }`, where a fraction under 1.0 comes with `StructureBlocker::Block(pos)`, the world block of the first contact. |
| `level.rotate_structure_detailed(host, structure, axis, degrees) -> Result<StructureMove, _>` | The same for a turn. |
| `level.move_structure_oriented(host, structure, delta, yaw, pitch, roll) -> Result<StructureMove, _>` | Sets an absolute orientation (degrees: roll about +Z, then pitch about +X, then yaw about +Y, about the pivot; all zero is as assembled) and moves by `delta`. The turn is swept first and stops at a world block, naming it; the move follows only when the turn finished. A turn of more than 5 degrees from the current orientation is `TooLarge` and changes nothing: reach a far orientation in steps. A train car calls it each tick with the slope's pitch and the curve's yaw. |
| `level.mount_structure_seat(host, structure, player, local) -> Result<(), _>` | Seats `player` at the cell-local point `local` (their feet). They ride with every move and turn, on the server and on clients; no fall damage while seated; sneaking gets off. `Failed` for a player who cannot ride. |
| `level.dismount_structure_seat(host, player) -> Result<bool, _>` | Takes them off again; false when they had no seat. |

### Trains: seats, orientation, shapes, schedules

The Create port's trains need four things, and this page's calls are three of them.

- **Seats.** `mount_structure_seat` keeps an invisible marker armor stand at the seat's local
  point and seats the player on it, so the game's own seat rules do the rest: a seated player
  follows the structure through `move_structure*` and turns on the server and on clients, a
  fall ends, and sneaking (or the structure landing, or `dismount_structure_seat`) gets them
  off. `player_input(player, name, flags)` still reports a seated player's keys (`1` forward,
  `2` back, `4` left, `8` right, `16` jump, `32` sneak, `64` sprint), so the mod drives the
  structure from those flags, one `move_structure_oriented` a tick.
- **Orientation.** `move_structure_oriented` replaces a translation-only train: the structure
  is drawn, collides with the world and carries riders at the orientation. Pivot the structure
  (`assemble_structure_with_pivot`, `set_structure_pivot`) at the car's centre first. Players
  and mobs standing on a turned structure collide with each block's bounds, not its turned
  box (a shortcut: oriented entity collision is not built).
- **Block shapes.** A `BlockPart::block_shape(level, event)` computes a block's outline and
  collision from its state and neighbours: see
  [Block shapes from the neighbours](block-shapes.md).
- **Schedules.** A schedule is item data and a screen. The data is
  `ItemStack::custom_data` / `set_custom_data` (the `minecraft:custom_data` compound of any
  item, yours included) or your own component through `Component`; persist it on a held stack
  with `ItemPlace::edit`. The screen is opened from the item's `use_item` hook with
  `PlayerRef::open_mod_menu` (a registered mod menu type) and drawn by a client screen part:
  see [Mod GUIs](../mod-guis.md). Neither needed a new engine call.

`StructureBlocker::Entity` is reserved: a structure pushes the entities in its way along its
step (and carries what stands on it), so no step is stopped by one today. A mod that wants a
pushed entity to hold the actuator back has to look for entities itself.

A `StructureRef` is an id plus a generation: a handle from an earlier generation of the same
structure is refused as `UnknownStructure`. It carries two positions, and they differ once the
structure has moved:

- `lifted_origin` is where its local origin was when it was assembled. Moves and turns leave it
  alone, so `lifted_origin + shift` is a landing a shift away from where the blocks were
  lifted, whichever handle you hold. A handle the game rebuilds after the world was reopened
  takes where the structure stood at that open (the structure file keeps no assembly position),
  and `transfer_structure` sets it to the new origin.
- `origin` is where the structure's local origin is now, floored: the handle a move leaves
  current, and the one a `block_entity_carried_tick` gets. Before the first move it is the
  lifted position.

## Block entities that keep working

A block entity that only holds data (a chest, a sign, a barrel) may be carried as it is, and so
may a mod's block entity whose block declares no tick (`block_entity_ticks` stays false): it is
carried as data, with no Part. One whose block ticks is refused (`Unsupported`) unless its type
has a Part implementing `block_entity_carried_tick`. That Part runs once each game tick for each carried cell of its
type, while the structure is resident:

```rust,ignore
struct Counter;
#[mod_api::horizon_part]
impl BlockEntityPart for Counter {
    fn block_entity_carried_tick(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut BlockEntityCarriedTickEvent<'_>,
    ) {
        // `event.structure` and `event.local` say which cell this is. `event.nbt` is the saved
        // compound: the structure keeps what you write there and lands it with the block.
        let count = match event.nbt.get(&"count".into()) {
            Some(Tag::Int(v)) => *v,
            _ => 0,
        };
        event.nbt.insert("count".into(), Tag::Int(count + 1));
    }
}
```

The block entity is not in the world while it is carried, so a world read at `local` reads
whatever is there now.

## Blocks that stay in place

A block whose `BlockPart` sets `event.relocatable` to false in `block_relocatable` can't be
lifted: an assembly that includes it is refused as `Unsupported` at that cell, before any block
moves. Use it for a multiblock's parts, or a block whose data names its own position.

## What players see and feel

- **Entities.** Players and mobs collide with the structure's blocks. Whoever stands on it moves
  and turns with it, and whoever is in the way of a step is pushed along.
- **Chunks.** A structure keeps the chunk columns it covers loaded. A structure whose chunks are
  only partly loaded is dormant: its block entities don't tick.
- **Clients.** Horizon clients that were sent one of its chunks are sent the structure. They
  collide with it and draw it, gliding between server ticks, and outline the carried block under
  the crosshair. Vanilla clients see the lifted cells
  as air.

## Players using carried blocks

When a player right-clicks and their view, within their block reach, meets a carried block before
any world block, the server spends the click on the structure and every mod hears
`structure_block_use` with the player's UUID, the structure, the local cell, the face, the point and
the hand. No item is used and nothing is placed. A mod opens the carried block's menu or changes
its data with `level.set_structure_cell_data`. The server casts the ray itself, so vanilla clients
can use carried blocks too.

A left-click (a swing) that meets a carried block the same way is heard as
`structure_block_attack`, with the player's UUID, the structure, the local cell, the face and the
point. The game doesn't dig the carried block: the mod decides what a hit does, and breaks it
with `level.remove_structure_cell` (dropping what it should itself). While a carried
block is in front of a world block, the world block can't be dug through it.

## Limits

- A structure holds at most 4,096 cells, spans at most 256 blocks on each axis, and covers at
  most 64 chunk columns.
- A step moves at most one block on each axis, and a turn is at most 5 degrees.
- Landing and transfers are unrotated: turn the structure back to a whole quarter before landing
  it where its blocks should face the way they were lifted.
- A carried block entity's data (changed by its carried tick or a data write) reaches players
  within a tick, but nothing draws or uses it on their side yet: it is only the copy their game
  holds of the structure.

**Not yet.** These don't happen yet:

- Arrows and tridents glance off carried blocks instead of sticking in them, and thrown items
  (snowballs, eggs, potions) break on them.
- Explosions break carried blocks as they break world blocks (resistance, drops and decay), but
  a carried TNT doesn't chain, a carried block entity's contents aren't dropped, and a
  structure's last block survives.
- The game doesn't break or use carried blocks itself: a mod answers the click and the swing.
- A carried cell draws its block entity's renderer when it needs only the block state and saved
  data: a chest (closed), a sign with its text, a bed. Renderers that are animated (a lid
  opening, a bell swinging) or read the world (a banner's layers, a skull's profile, an end
  gateway) draw nothing on a carried cell.
- Riding and pushing are teleports, so a rider is taken off its vehicle. A seat from `mount_structure_seat` is the exception: the seated player stays on.
