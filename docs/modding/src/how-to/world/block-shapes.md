# Block shapes from the neighbours

A block declares its outline and collision as boxes per state (`outline_shapes`,
`collision_shapes` in its content declaration). When the shape has to depend on what stands
around it (a track that bends to the track beside it, a pipe that reaches its neighbours) and
the neighbours do not fit in the block's properties, the block's Part answers it.

```rust
#[horizon_part]
impl BlockPart for Track {
    fn block_shape(&self, level: LevelSide<'_>, event: &mut BlockShapeEvent) -> Option<BlockShape> {
        let (LevelSide::Server(level) | LevelSide::Client(level)) = level; // asked on both sides
        let above = [event.pos.x, event.pos.y + 1, event.pos.z];
        let ramp = level.block_state(above).is_some_and(|s| s.block() == event.state.block());
        let top = if ramp { 1.0 } else { 0.5 };
        let mut shape = BlockShape::default();
        shape.outline = vec![[0.0, 0.0, 0.0, 1.0, top, 1.0]]; // min xyz, max xyz in the cell
        Some(shape) // collision: None collides as the outline; Some(boxes) differs
    }
}
```

- **Asked and kept per cell.** The game asks once, at the end of a tick, for each position
  that was written, whose neighbour (any of the six) was written, or that came with a loaded
  chunk, and keeps the answer for that cell. A tick can pass between a write and the new shape.
  The answer is a function of the blocks around `event.pos`; nothing else you read invalidates
  it. On a client the same Part is asked on its own copy of the level.
- **`None` keeps the declared shape.** Declare a non-empty collision shape for the block (a
  full block is fine): a state declared with none is skipped by every collision scan, so no
  answer reaches it.
- **Boxes stay inside the unit cube**, finite and not inverted. Anything else refuses the
  answer with a warning and the declared shape stays.
- **Where it applies.** Entity movement (players, mobs, items) through the level's collision
  scan, the selection outline and crosshair ray, and `level.block_shape(pos, kind)` for a
  block in the world. `host.level_block_shape(level, state, pos, kind)` answers on a client too,
  for the level it shows, from the states the server sent. It does not reach what asks the shape table directly: boats' placement,
  falling-block landing and mob pathing see the declared shape.
- **Cost.** A block with no `block_shape` Part costs nothing per write beyond one table lookup;
  with one, each write asks the Part for the block and its six neighbours that have it.
