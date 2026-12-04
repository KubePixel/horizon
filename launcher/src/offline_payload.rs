//! The offline setup's payload (docs/fork-installer.md): `horizon-kubepixel-setup.exe` is the launcher with a
//! ZIP appended, then the ZIP's length (u64, little endian) and [`MAGIC`]. The ZIP holds one signed game release:
//! `release.json` (`{"tag": ..., "asset": ...}`), the archive `asset`, `SHA256SUMS` and `SHA256SUMS.sig`
//! (made by tools/package_fork_release.py). Setup checks the signature with the keys built into this
//! launcher, exactly as a download is, then installs the archive without any network access.
//!
//! An executable's trailing bytes are not read by Windows, so the launcher runs as before; the installed
//! copy is made without the payload ([`launcher_len`]).
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

pub const MAGIC: &[u8; 8] = b"HZNOFFL1";
const TRAILER: u64 = 16;

/// A window onto the payload's bytes inside the setup exe.
pub struct Section {
    file: File,
    start: u64,
    len: u64,
    pos: u64,
}

impl Read for Section {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.len.saturating_sub(self.pos);
        let want = buf.len().min(left as usize);
        if want == 0 {
            return Ok(0);
        }
        self.file.seek(SeekFrom::Start(self.start + self.pos))?;
        let n = self.file.read(&mut buf[..want])?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for Section {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let target = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(d) => self.len.checked_add_signed(d),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
        };
        self.pos = target
            .filter(|&n| n <= self.len)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek outside the payload"))?;
        Ok(self.pos)
    }
}

/// Where the payload is in `exe`: `(start, length)`, or None for a plain launcher.
fn locate(file: &mut File) -> Option<(u64, u64)> {
    let size = file.metadata().ok()?.len();
    if size < TRAILER {
        return None;
    }
    file.seek(SeekFrom::Start(size - TRAILER)).ok()?;
    let mut trailer = [0u8; TRAILER as usize];
    file.read_exact(&mut trailer).ok()?;
    if &trailer[8..] != MAGIC {
        return None;
    }
    let len = u64::from_le_bytes(trailer[..8].try_into().ok()?);
    let start = size.checked_sub(TRAILER)?.checked_sub(len)?;
    Some((start, len))
}

/// The payload of the executable at `exe`, if it has one.
pub fn open(exe: &Path) -> Option<Section> {
    let mut file = File::open(exe).ok()?;
    let (start, len) = locate(&mut file)?;
    Some(Section {
        file,
        start,
        len,
        pos: 0,
    })
}

/// How many bytes of `exe` are the launcher itself: all of them without a payload.
pub fn launcher_len(exe: &Path) -> u64 {
    let Ok(mut file) = File::open(exe) else {
        return 0;
    };
    let size = file.metadata().map_or(0, |m| m.len());
    locate(&mut file).map_or(size, |(start, _)| start)
}

/// Copies the first `len` bytes of `from` to `to`: the launcher without its payload.
pub fn copy_launcher(from: &Path, to: &Path) -> io::Result<()> {
    let len = launcher_len(from);
    let mut out = File::create(to)?;
    io::copy(&mut File::open(from)?.take(len), &mut out)?;
    Ok(())
}

/// Installs the bundled release into the launcher's versions, from the executable at `exe`.
/// `Ok(None)`: no payload (an ordinary launcher or setup). Otherwise the tag installed.
pub fn install_bundled(exe: &Path, progress: impl Fn(f32)) -> Result<Option<String>, String> {
    let Some(section) = open(exe) else {
        return Ok(None);
    };
    let mut zip = zip::ZipArchive::new(section).map_err(|e| format!("The setup's payload: {e}"))?;
    let mut text = |name: &str| -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        zip.by_name(name)
            .map_err(|e| format!("The setup's payload has no {name}: {e}"))?
            .take(1 << 20)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("{name}: {e}"))?;
        Ok(bytes)
    };
    let release: serde_json::Value =
        serde_json::from_slice(&text("release.json")?).map_err(|e| format!("release.json: {e}"))?;
    let (tag, asset) = (
        release["tag"].as_str().unwrap_or_default().to_owned(),
        release["asset"].as_str().unwrap_or_default().to_owned(),
    );
    let plain = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+'))
    };
    if !plain(&tag) || !plain(&asset) || !crate::backend::is_game_tag(&tag) {
        return Err(format!("The setup's payload names {tag:?} / {asset:?}: not a game release."));
    }
    let sums = text(horizon_release_sign::SUMS)?;
    let signature = String::from_utf8_lossy(&text(horizon_release_sign::SIGNATURE)?).into_owned();
    // The same check a download gets: SHA256SUMS signed for this tag by a key built into this launcher.
    let sha256 = horizon_release_sign::signed_digest(
        &tag,
        &asset,
        Some(sums.as_slice()),
        Some(signature.as_str()),
        &horizon_release_sign::trusted_keys_for(crate::backend::REPO),
    )?;
    let entry = zip
        .by_name(&asset)
        .map_err(|e| format!("The setup's payload has no {asset}: {e}"))?;
    let size = entry.size();
    crate::backend::install_bundled(&tag, &asset, &sha256, entry, size, progress)?;
    Ok(Some(tag))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    #[test]
    fn a_setup_exe_finds_its_payload_and_copies_only_the_launcher() {
        let dir = std::env::temp_dir().join(format!("horizon-payload-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (plain, setup, copy) = (dir.join("a.exe"), dir.join("setup.exe"), dir.join("b.exe"));
        fs::write(&plain, b"launcher").unwrap();
        let mut zip = Vec::new();
        {
            let mut w = zip::ZipWriter::new(io::Cursor::new(&mut zip));
            w.start_file("release.json", zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(b"{}").unwrap();
            w.finish().unwrap();
        }
        let mut bytes = b"launcher".to_vec();
        bytes.extend(&zip);
        bytes.extend((zip.len() as u64).to_le_bytes());
        bytes.extend(MAGIC);
        fs::write(&setup, bytes).unwrap();

        assert!(open(&plain).is_none());
        assert_eq!(launcher_len(&plain), 8);
        assert_eq!(launcher_len(&setup), 8);
        let mut archive = zip::ZipArchive::new(open(&setup).unwrap()).unwrap();
        assert_eq!(archive.by_name("release.json").unwrap().size(), 2);
        copy_launcher(&setup, &copy).unwrap();
        assert_eq!(fs::read(&copy).unwrap(), b"launcher");
        assert_eq!(install_bundled(&plain, |_| {}), Ok(None));
        let _ = fs::remove_dir_all(&dir);
    }
}
