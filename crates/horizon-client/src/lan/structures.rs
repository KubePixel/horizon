//! The moving structures' tracking messages (`horizon:structures`, design slice 7): a server
//! tells a client which structures it can see as a manifest, then the structure's record in
//! bounded parts with a checksum, then placement changes and removals in revision order. A client
//! shows nothing of a structure until its whole snapshot arrived and validated
//! ([`Assembler`]); an older revision or generation never overwrites a newer one.
//!
//! The record is the carrier codec's own encoding (`horizon_world::carrier::codec`), the one
//! the server saves, so the client decodes it with the same bounds.

use horizon_world::carrier::codec;
use horizon_world::carrier::contact::RigidTransform;
use horizon_world::carrier::model::{Carrier, Cell, MAX_CELL_DATA_BYTES, MAX_CELLS};

/// The custom payload channel the messages travel on.
pub const CHANNEL: &str = "horizon:structures";
/// The most record bytes one part carries.
pub const PART_BYTES: usize = 32 * 1024;
/// The most parts one snapshot has: the carrier codec's input bound in parts.
pub const MAX_PARTS: usize = codec::MAX_INPUT_BYTES.div_ceil(PART_BYTES);
/// The most snapshots a client assembles at once.
pub const MAX_PENDING: usize = 64;
/// The most cell data bytes one message carries: a message is filled to [`PART_BYTES`] and may
/// end on one cell past it.
const CELL_DATA_MESSAGE_BYTES: usize = PART_BYTES + MAX_CELL_DATA_BYTES;
/// A dimension id is at most this long.
const MAX_DIMENSION: usize = 256;

/// One message.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A snapshot of a structure begins: its identity, revision, dimension, the record's
    /// length, its CRC-32 and how many parts follow.
    Manifest {
        uuid: u128,
        generation: u32,
        revision: u64,
        dimension: String,
        length: u32,
        crc: u32,
        parts: u32,
    },
    /// Part `index` of a snapshot's record.
    Part {
        uuid: u128,
        generation: u32,
        index: u32,
        bytes: Vec<u8>,
    },
    /// The structure's placement at `revision`: translation, pivot and rotation quaternion
    /// (w, x, y, z).
    Placement {
        uuid: u128,
        generation: u32,
        revision: u64,
        translation: [f64; 3],
        pivot: [f64; 3],
        rotation: [f64; 4],
    },
    /// New block-entity data for some of a structure's carried cells at `revision`: each cell's
    /// index (in the record's cell order) and its saved compound. The cells' blocks are
    /// unchanged; a change of blocks is a new snapshot.
    CellData {
        uuid: u128,
        generation: u32,
        revision: u64,
        cells: Vec<(u32, Vec<u8>)>,
    },
    /// The structure is gone (landed, or out of sight): forget it.
    Removed { uuid: u128, generation: u32 },
}

impl Message {
    /// The message's bytes on the channel.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::Manifest {
                uuid,
                generation,
                revision,
                dimension,
                length,
                crc,
                parts,
            } => {
                out.push(0);
                out.extend(uuid.to_le_bytes());
                out.extend(generation.to_le_bytes());
                out.extend(revision.to_le_bytes());
                out.extend((dimension.len() as u16).to_le_bytes());
                out.extend(dimension.as_bytes());
                out.extend(length.to_le_bytes());
                out.extend(crc.to_le_bytes());
                out.extend(parts.to_le_bytes());
            }
            Self::Part {
                uuid,
                generation,
                index,
                bytes,
            } => {
                out.push(1);
                out.extend(uuid.to_le_bytes());
                out.extend(generation.to_le_bytes());
                out.extend(index.to_le_bytes());
                out.extend((bytes.len() as u32).to_le_bytes());
                out.extend(bytes);
            }
            Self::Placement {
                uuid,
                generation,
                revision,
                translation,
                pivot,
                rotation,
            } => {
                out.push(2);
                out.extend(uuid.to_le_bytes());
                out.extend(generation.to_le_bytes());
                out.extend(revision.to_le_bytes());
                for v in translation.iter().chain(pivot).chain(rotation) {
                    out.extend(v.to_le_bytes());
                }
            }
            Self::CellData {
                uuid,
                generation,
                revision,
                cells,
            } => {
                out.push(4);
                out.extend(uuid.to_le_bytes());
                out.extend(generation.to_le_bytes());
                out.extend(revision.to_le_bytes());
                out.extend((cells.len() as u32).to_le_bytes());
                for (index, bytes) in cells {
                    out.extend(index.to_le_bytes());
                    out.extend((bytes.len() as u32).to_le_bytes());
                    out.extend(bytes);
                }
            }
            Self::Removed { uuid, generation } => {
                out.push(3);
                out.extend(uuid.to_le_bytes());
                out.extend(generation.to_le_bytes());
            }
        }
        out
    }

    /// Reads a message, refusing whatever is truncated, oversized, trailing or not finite.
    pub fn decode(data: &[u8]) -> Result<Self, String> {
        let mut r = Reader(data);
        let kind = r.u8()?;
        let message = match kind {
            0 => {
                let (uuid, generation, revision) = (r.u128()?, r.u32()?, r.u64()?);
                let len = r.u16()? as usize;
                if len > MAX_DIMENSION {
                    return Err("dimension id too long".into());
                }
                let dimension = String::from_utf8(r.take(len)?.to_vec())
                    .map_err(|_| "dimension id is not UTF-8")?;
                let (length, crc, parts) = (r.u32()?, r.u32()?, r.u32()?);
                if length as usize > codec::MAX_INPUT_BYTES
                    || parts as usize > MAX_PARTS
                    || parts as usize != (length as usize).div_ceil(PART_BYTES)
                {
                    return Err("snapshot size out of bounds".into());
                }
                Self::Manifest {
                    uuid,
                    generation,
                    revision,
                    dimension,
                    length,
                    crc,
                    parts,
                }
            }
            1 => {
                let (uuid, generation, index) = (r.u128()?, r.u32()?, r.u32()?);
                let len = r.u32()? as usize;
                if len > PART_BYTES || index as usize >= MAX_PARTS {
                    return Err("part out of bounds".into());
                }
                Self::Part {
                    uuid,
                    generation,
                    index,
                    bytes: r.take(len)?.to_vec(),
                }
            }
            2 => {
                let (uuid, generation, revision) = (r.u128()?, r.u32()?, r.u64()?);
                let mut v = [0.0; 10];
                for slot in &mut v {
                    *slot = r.f64()?;
                }
                if v.iter().any(|x| !x.is_finite()) {
                    return Err("placement is not finite".into());
                }
                Self::Placement {
                    uuid,
                    generation,
                    revision,
                    translation: [v[0], v[1], v[2]],
                    pivot: [v[3], v[4], v[5]],
                    rotation: [v[6], v[7], v[8], v[9]],
                }
            }
            3 => Self::Removed {
                uuid: r.u128()?,
                generation: r.u32()?,
            },
            4 => {
                let (uuid, generation, revision) = (r.u128()?, r.u32()?, r.u64()?);
                let count = r.u32()? as usize;
                if count > MAX_CELLS {
                    return Err("cell data count out of bounds".into());
                }
                let (mut cells, mut total) = (Vec::new(), 0);
                for _ in 0..count {
                    let (index, len) = (r.u32()?, r.u32()? as usize);
                    total += len;
                    if len > MAX_CELL_DATA_BYTES || total > CELL_DATA_MESSAGE_BYTES {
                        return Err("cell data out of bounds".into());
                    }
                    cells.push((index, r.take(len)?.to_vec()));
                }
                Self::CellData {
                    uuid,
                    generation,
                    revision,
                    cells,
                }
            }
            other => return Err(format!("unknown structure message {other}")),
        };
        if !r.0.is_empty() {
            return Err("trailing bytes".into());
        }
        Ok(message)
    }
}

/// The messages that send `carrier` whole: its manifest and its record in parts.
pub fn snapshot(carrier: &Carrier) -> Result<Vec<Message>, String> {
    let record = codec::encode(carrier).map_err(|e| e.to_string())?;
    if record.len() > codec::MAX_INPUT_BYTES {
        return Err("structure record too large to send".into());
    }
    let mut messages = vec![Message::Manifest {
        uuid: carrier.uuid(),
        generation: carrier.generation(),
        revision: carrier.revision(),
        dimension: carrier.dimension().into(),
        length: record.len() as u32,
        crc: crc32fast::hash(&record),
        parts: record.len().div_ceil(PART_BYTES) as u32,
    }];
    messages.extend(
        record
            .chunks(PART_BYTES)
            .enumerate()
            .map(|(i, bytes)| Message::Part {
                uuid: carrier.uuid(),
                generation: carrier.generation(),
                index: i as u32,
                bytes: bytes.to_vec(),
            }),
    );
    Ok(messages)
}

/// The structure's placement as a message, at its revision.
pub fn placement(carrier: &Carrier) -> Message {
    let placed = carrier.transform();
    let (t, c) = (placed.translation(), placed.pivot());
    Message::Placement {
        uuid: carrier.uuid(),
        generation: carrier.generation(),
        revision: carrier.revision(),
        translation: [t.x, t.y, t.z],
        pivot: [c.x, c.y, c.z],
        rotation: placed.rotation().components(),
    }
}

/// One cell's checksums: its block (position, name, properties, whether it has data) and its
/// data. A cell whose block checksum is unchanged and data checksum differs sends its data only.
fn fingerprint(cell: &Cell) -> (u32, u32) {
    let mut block = crc32fast::Hasher::new();
    let p = cell.pos();
    block.update(&[
        p.x() as u8,
        p.y() as u8,
        p.z() as u8,
        cell.data().is_some() as u8,
    ]);
    block.update(cell.name().as_bytes());
    for (key, value) in cell.properties() {
        block.update(key.as_bytes());
        block.update(&[0]);
        block.update(value.as_bytes());
        block.update(&[0]);
    }
    (
        block.finalize(),
        crc32fast::hash(cell.data().unwrap_or_default()),
    )
}

/// The messages that bring a client's copy of `carrier` to its cells' current data: the cells
/// whose data checksum differs from `seen`, in messages of about [`PART_BYTES`].
fn cell_data(carrier: &Carrier, seen: &[(u32, u32)], now: &[(u32, u32)]) -> Vec<Message> {
    let mut batches = Vec::new();
    let (mut cells, mut bytes) = (Vec::new(), 0);
    let changed = carrier
        .cells()
        .iter()
        .enumerate()
        .filter(|(i, _)| seen[*i].1 != now[*i].1);
    for (i, cell) in changed {
        let data = cell.data().unwrap_or_default();
        bytes += data.len();
        cells.push((i as u32, data.to_vec()));
        if bytes >= PART_BYTES {
            batches.push(std::mem::take(&mut cells));
            bytes = 0;
        }
    }
    batches.extend((!cells.is_empty()).then_some(cells));
    batches
        .into_iter()
        .map(|cells| Message::CellData {
            uuid: carrier.uuid(),
            generation: carrier.generation(),
            revision: carrier.revision(),
            cells,
        })
        .collect()
}

/// `carrier` as `revision` with the data of some cells replaced (`cells`: index and bytes), as
/// a client applies a [`Message::CellData`]. Refused when an index is out of range or a payload
/// or the total is over the carrier's bounds.
pub fn with_cell_data(
    carrier: &Carrier,
    revision: u64,
    cells: &[(u32, Vec<u8>)],
) -> Result<Carrier, String> {
    let mut all = carrier.cells().to_vec();
    for (index, bytes) in cells {
        let cell = all
            .get_mut(*index as usize)
            .ok_or("cell data index out of range")?;
        let properties = cell
            .properties()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()));
        *cell = Cell::new(cell.pos(), cell.name(), properties, Some(bytes.clone()))
            .map_err(|e| e.to_string())?;
    }
    Carrier::new(
        carrier.dimension(),
        carrier.uuid(),
        carrier.generation(),
        revision,
        carrier.transform(),
        all,
    )
    .map_err(|e| e.to_string())
}

/// What one connection was sent: each structure it holds, by identity, with the placement and
/// the number of blocks it last saw. It goes with the connection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sent(Vec<(u128, u32, RigidTransform, usize, Vec<(u32, u32)>)>);

/// What brings a connection holding `sent` up to date with the structures it can see,
/// `visible`: a removal for each it can no longer see (an older generation included), a
/// snapshot for each it lacks or whose blocks were added, taken away or changed, a placement
/// for each that moved, the data of the carried cells whose block-entity data changed; and what it then holds. None
/// when it is up to date. A structure whose snapshot cannot be made is left out, and tried
/// again next time.
pub fn sync(sent: &Sent, visible: &[&Carrier]) -> Option<(Vec<Message>, Sent)> {
    let same =
        |c: &Carrier, uuid: u128, generation: u32| c.uuid() == uuid && c.generation() == generation;
    let mut messages: Vec<Message> = sent
        .0
        .iter()
        .filter(|(uuid, generation, ..)| !visible.iter().any(|c| same(c, *uuid, *generation)))
        .map(|&(uuid, generation, ..)| Message::Removed { uuid, generation })
        .collect();
    let mut held = Vec::with_capacity(visible.len());
    for carrier in visible {
        let (uuid, generation, placed) =
            (carrier.uuid(), carrier.generation(), carrier.transform());
        let blocks = carrier.cells().len();
        let prints: Vec<_> = carrier.cells().iter().map(fingerprint).collect();
        let seen = sent
            .0
            .iter()
            .find(|(u, g, ..)| *u == uuid && *g == generation)
            .filter(|(.., count, old)| {
                *count == blocks && old.iter().zip(&prints).all(|(a, b)| a.0 == b.0)
            });
        match seen {
            Some((_, _, seen, _, old)) => {
                if *seen != placed {
                    messages.push(placement(carrier));
                }
                messages.extend(cell_data(carrier, old, &prints));
            }
            None => match snapshot(carrier) {
                Ok(snapshot) => messages.extend(snapshot),
                Err(error) => {
                    log::warn!("Horizon: moving structure {uuid:032x} not sent: {error}");
                    continue;
                }
            },
        }
        held.push((uuid, generation, placed, blocks, prints));
    }
    (!messages.is_empty()).then_some((messages, Sent(held)))
}

struct Pending {
    uuid: u128,
    generation: u32,
    length: u32,
    crc: u32,
    parts: Vec<Option<Vec<u8>>>,
}

/// A client's half: collects snapshots part by part and hands out a structure only once its
/// whole record arrived, matched its length and checksum and decoded.
#[derive(Default)]
pub struct Assembler {
    pending: Vec<Pending>,
}

impl Assembler {
    /// Takes one message; answers the structure a snapshot completed, if this one did.
    /// Placements and removals pass through untouched (the caller applies them in revision
    /// order to what it holds). A part with no manifest, or of the wrong size, is refused.
    pub fn take(&mut self, message: &Message) -> Result<Option<Carrier>, String> {
        match message {
            Message::Manifest {
                uuid,
                generation,
                length,
                crc,
                parts,
                ..
            } => {
                self.pending
                    .retain(|p| !(p.uuid == *uuid && p.generation == *generation));
                if self.pending.len() >= MAX_PENDING {
                    return Err("too many structure snapshots at once".into());
                }
                self.pending.push(Pending {
                    uuid: *uuid,
                    generation: *generation,
                    length: *length,
                    crc: *crc,
                    parts: vec![None; *parts as usize],
                });
                if *parts == 0 {
                    return self.finish(*uuid, *generation);
                }
                Ok(None)
            }
            Message::Part {
                uuid,
                generation,
                index,
                bytes,
            } => {
                let pending = self
                    .pending
                    .iter_mut()
                    .find(|p| p.uuid == *uuid && p.generation == *generation)
                    .ok_or("a structure part without its manifest")?;
                let count = pending.parts.len();
                let i = *index as usize;
                let expected = if i + 1 == count {
                    pending.length as usize - (count - 1) * PART_BYTES
                } else {
                    PART_BYTES
                };
                let slot = pending
                    .parts
                    .get_mut(i)
                    .ok_or("structure part index out of range")?;
                if bytes.len() != expected {
                    return Err("structure part of the wrong size".into());
                }
                *slot = Some(bytes.clone());
                if pending.parts.iter().all(Option::is_some) {
                    return self.finish(*uuid, *generation);
                }
                Ok(None)
            }
            Message::Placement { .. } | Message::CellData { .. } => Ok(None),
            Message::Removed { uuid, generation } => {
                self.pending
                    .retain(|p| !(p.uuid == *uuid && p.generation == *generation));
                Ok(None)
            }
        }
    }

    fn finish(&mut self, uuid: u128, generation: u32) -> Result<Option<Carrier>, String> {
        let index = self
            .pending
            .iter()
            .position(|p| p.uuid == uuid && p.generation == generation)
            .ok_or("no such snapshot")?;
        let pending = self.pending.swap_remove(index);
        let record: Vec<u8> = pending.parts.into_iter().flatten().flatten().collect();
        if record.len() != pending.length as usize || crc32fast::hash(&record) != pending.crc {
            return Err("structure snapshot failed its checksum".into());
        }
        let carrier = codec::decode(&record).map_err(|e| e.to_string())?;
        if carrier.uuid() != uuid || carrier.generation() != generation {
            return Err("structure snapshot names another structure".into());
        }
        Ok(Some(carrier))
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.0.len() < n {
            return Err("truncated structure message".into());
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn u128(&mut self) -> Result<u128, String> {
        Ok(u128::from_le_bytes(self.take(16)?.try_into().unwrap()))
    }
    fn f64(&mut self) -> Result<f64, String> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_core::geometry::Vec3;
    use horizon_world::carrier::model::{Cell, LocalPos};

    /// A structure whose record takes several parts: cells with big block-entity payloads.
    fn big() -> Carrier {
        let cells = (0..4)
            .map(|i| {
                Cell::new(
                    LocalPos::new(i, 0, 0),
                    "minecraft:stone",
                    Vec::new(),
                    Some(vec![i as u8; 20_000]),
                )
                .unwrap()
            })
            .collect();
        let placement = RigidTransform::identity_at(Vec3::new(10.0, 64.0, 10.0)).unwrap();
        Carrier::new("minecraft:overworld", 7, 2, 5, placement, cells).unwrap()
    }

    #[test]
    fn a_connection_gets_what_it_lacks_then_only_changes() {
        let here = big();
        let (messages, sent) = sync(&Sent::default(), &[&here]).unwrap();
        assert!(matches!(messages[0], Message::Manifest { uuid: 7, .. }));
        assert_eq!(messages.len(), 1 + 3, "manifest and record");
        assert_eq!(sync(&sent, &[&here]), None, "up to date");

        let moved = Carrier::new(
            "minecraft:overworld",
            7,
            2,
            6,
            RigidTransform::identity_at(Vec3::new(11.0, 64.0, 10.0)).unwrap(),
            here.cells().to_vec(),
        )
        .unwrap();
        let (messages, sent) = sync(&sent, &[&moved]).unwrap();
        assert_eq!(
            messages,
            vec![Message::Placement {
                uuid: 7,
                generation: 2,
                revision: 6,
                translation: [11.0, 64.0, 10.0],
                pivot: [0.0; 3],
                rotation: [1.0, 0.0, 0.0, 0.0],
            }]
        );
        let smaller = Carrier::new(
            "minecraft:overworld",
            7,
            2,
            7,
            moved.transform(),
            moved.cells()[1..].to_vec(),
        )
        .unwrap();
        let (messages, sent) = sync(&sent, &[&smaller]).unwrap();
        assert!(
            matches!(messages[0], Message::Manifest { revision: 7, .. }),
            "a block taken away resends it whole"
        );
        let (messages, sent) = sync(&sent, &[]).unwrap();
        assert_eq!(
            messages,
            vec![Message::Removed {
                uuid: 7,
                generation: 2
            }]
        );
        assert_eq!(sent, Sent::default());
    }

    #[test]
    fn every_message_round_trips() {
        let messages = [
            Message::Manifest {
                uuid: 7,
                generation: 2,
                revision: 5,
                dimension: "minecraft:overworld".into(),
                length: 70_000,
                crc: 9,
                parts: 3,
            },
            Message::Part {
                uuid: 7,
                generation: 2,
                index: 1,
                bytes: vec![1, 2, 3],
            },
            Message::Placement {
                uuid: 7,
                generation: 2,
                revision: 6,
                translation: [1.5, 64.0, -3.25],
                pivot: [0.0; 3],
                rotation: [1.0, 0.0, 0.0, 0.0],
            },
            Message::CellData {
                uuid: 7,
                generation: 2,
                revision: 8,
                cells: vec![(0, vec![1, 2]), (3, Vec::new())],
            },
            Message::Removed {
                uuid: 7,
                generation: 2,
            },
        ];
        for m in messages {
            assert_eq!(Message::decode(&m.encode()), Ok(m));
        }
    }

    #[test]
    fn malformed_messages_are_refused() {
        assert!(Message::decode(&[]).is_err());
        assert!(Message::decode(&[9]).is_err());
        let mut placement = Message::Placement {
            uuid: 1,
            generation: 1,
            revision: 1,
            translation: [0.0; 3],
            pivot: [0.0; 3],
            rotation: [1.0, 0.0, 0.0, 0.0],
        }
        .encode();
        // A NaN coordinate.
        placement[29..37].copy_from_slice(&f64::NAN.to_le_bytes());
        assert!(Message::decode(&placement).is_err());
        let mut removed = Message::Removed {
            uuid: 1,
            generation: 1,
        }
        .encode();
        removed.push(0);
        assert!(Message::decode(&removed).is_err(), "trailing bytes");
        // A manifest whose part count disagrees with its length.
        let lying = Message::Manifest {
            uuid: 1,
            generation: 1,
            revision: 1,
            dimension: "minecraft:overworld".into(),
            length: 70_000,
            crc: 0,
            parts: 1,
        }
        .encode();
        assert!(Message::decode(&lying).is_err());
        // Cell data: every truncation is refused, and so are trailing bytes and a payload or
        // count over the bounds.
        let data = Message::CellData {
            uuid: 1,
            generation: 1,
            revision: 1,
            cells: vec![(0, vec![1, 2, 3]), (1, vec![4])],
        }
        .encode();
        for cut in 1..data.len() {
            assert!(Message::decode(&data[..cut]).is_err(), "cut at {cut}");
        }
        let mut longer = data.clone();
        longer.push(0);
        assert!(Message::decode(&longer).is_err(), "trailing bytes");
        let mut many = data.clone();
        many[29..33].copy_from_slice(&(MAX_CELLS as u32 + 1).to_le_bytes());
        assert!(Message::decode(&many).is_err(), "too many cells");
        let mut huge = data;
        huge[37..41].copy_from_slice(&(MAX_CELL_DATA_BYTES as u32 + 1).to_le_bytes());
        assert!(Message::decode(&huge).is_err(), "payload too big");
    }

    #[test]
    fn a_changed_cell_data_is_sent_alone() {
        let here = big();
        let (_, sent) = sync(&Sent::default(), &[&here]).unwrap();
        let mut cells = here.cells().to_vec();
        let c = &cells[2];
        cells[2] = Cell::new(c.pos(), c.name(), Vec::new(), Some(vec![9; 3])).unwrap();
        let changed =
            Carrier::new("minecraft:overworld", 7, 2, 6, here.transform(), cells).unwrap();
        let (messages, sent) = sync(&sent, &[&changed]).unwrap();
        let expected = Message::CellData {
            uuid: 7,
            generation: 2,
            revision: 6,
            cells: vec![(2, vec![9; 3])],
        };
        assert_eq!(messages, vec![expected]);
        assert_eq!(sync(&sent, &[&changed]), None, "told once");
        // A client's copy takes it and is refused a bad index.
        let Message::CellData { cells, .. } = &messages[0] else {
            unreachable!()
        };
        assert_eq!(with_cell_data(&here, 6, cells).unwrap(), changed);
        assert!(with_cell_data(&here, 6, &[(9, Vec::new())]).is_err());
    }

    #[test]
    fn a_snapshot_arrives_whole_or_not_at_all() {
        let carrier = big();
        let messages = snapshot(&carrier).unwrap();
        assert!(messages.len() > 2, "several parts");
        // In order, through the wire: the structure comes out after the last part only.
        let mut client = Assembler::default();
        let mut got = None;
        for (i, m) in messages.iter().enumerate() {
            let wire = Message::decode(&m.encode()).unwrap();
            let out = client.take(&wire).unwrap();
            assert_eq!(out.is_some(), i + 1 == messages.len());
            got = got.or(out);
        }
        assert_eq!(got.unwrap(), carrier);
        // A corrupted part fails the checksum; nothing comes out.
        let mut client = Assembler::default();
        let mut corrupt = messages.clone();
        if let Message::Part { bytes, .. } = &mut corrupt[1] {
            bytes[0] ^= 0xff;
        }
        let results: Vec<_> = corrupt.iter().map(|m| client.take(m)).collect();
        assert!(results.last().unwrap().is_err());
        assert!(results.iter().all(|r| !matches!(r, Ok(Some(_)))));
        // A part with no manifest is refused.
        assert!(Assembler::default().take(&messages[1]).is_err());
    }
}
