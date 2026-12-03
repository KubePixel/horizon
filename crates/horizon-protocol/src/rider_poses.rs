//! Which riders a mod's vehicle part stands up (`IEntityExtension.shouldRiderSit`).
//!
//! A vanilla client draws every passenger sitting. A Horizon server tells its Horizon clients the
//! passengers whose vehicle's part says they stand, in this payload; a client that never gets it
//! (a vanilla one) keeps drawing them sitting. Clientbound only; each message is the whole set.
use crate::{
    Error, Result,
    buf::{Reader, Writer},
};

/// The custom payload channel.
pub const CHANNEL: &str = "horizon:rider_poses";

/// The most ids one message may name, so a bad length cannot make a client allocate.
const MAX: usize = 4096;

/// A message's payload: the entity ids drawn standing on their vehicles.
pub fn encode(standing: &[i32]) -> Vec<u8> {
    let mut w = Writer::new();
    w.varint(standing.len().min(MAX) as i32);
    for &id in standing.iter().take(MAX) {
        w.varint(id);
    }
    w.data
}

/// A payload's ids; an error for one that is cut, too long or has trailing bytes.
pub fn decode(data: &[u8]) -> Result<Vec<i32>> {
    let mut r = Reader::new(data);
    let len = usize::try_from(r.varint()?).map_err(|_| Error::new("rider poses: bad length"))?;
    if len > MAX {
        return Err(Error::new("rider poses: too many ids"));
    }
    let ids = (0..len).map(|_| r.varint()).collect::<Result<Vec<_>>>()?;
    if r.remaining() > 0 {
        return Err(Error::new("rider poses: trailing bytes"));
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standing_set_round_trips_and_bad_payloads_are_refused() {
        assert_eq!(decode(&encode(&[3, 70000, 5])).unwrap(), [3, 70000, 5]);
        assert_eq!(decode(&encode(&[])).unwrap(), Vec::<i32>::new());
        let mut cut = encode(&[1, 2]);
        cut.pop();
        assert!(decode(&cut).is_err());
        let mut long = encode(&[1]);
        long.push(0);
        assert!(decode(&long).is_err());
        assert!(decode(&[0xff, 0xff, 0xff, 0xff, 0x0f]).is_err());
    }
}
