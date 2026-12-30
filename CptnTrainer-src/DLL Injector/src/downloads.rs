// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The two packs the launcher downloads: the Editor's previews and the
//! emotes. Each has its own worker, so both can run at once; the window
//! only reads [`view`].
//!
//! A pack is a ZIP of a GitHub release. It is written aside, checked
//! against the SHA-256 GitHub publishes, then unpacked where the trainer
//! looks for it. Windows deletes the ZIP as soon as it is closed, even when
//! the launcher ends in the middle.

use std::collections::{BTreeMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::update::{self, Failed};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pack {
    Previews = 0,
    Emotes = 1,
}

pub const PACKS: [Pack; 2] = [Pack::Previews, Pack::Emotes];

/// The file whose presence tells the trainer the emotes are all there.
const EMOTES_MARK: &str = "emote_icons_fn.bin";
/// A preview's file is never larger.
const PREVIEW_MAX: u64 = 512 * 1024;
/// No pack comes near these: a longer ZIP, or one that unpacks to more, is
/// refused before it fills the disk.
const ZIP_MAX: u64 = 4 << 30;
const UNPACKED_MAX: u64 = 8 << 30;
/// `FILE_FLAG_DELETE_ON_CLOSE`.
const DELETE_ON_CLOSE: u32 = 0x0400_0000;
/// The previews' other shape: one file the Editor itself imports.
const CTPACK: &str = "CptnTrainer-Thumbnails.ctpack";
/// Which previews' archive was unpacked last, and the pictures it brought:
/// the Editor reads it to offer an update, so both keep the same format.
const RECORD: &str = "CptnTrainer-ThumbnailPack.txt";
/// How far back the speed looks.
const SPEED_WINDOW: Duration = Duration::from_secs(2);

impl Pack {
    fn url(self) -> &'static str {
        match self {
            Pack::Previews => {
                "https://github.com/CptnMathh/CptnTrainer/releases/download/Release-v3.5.0/PreviewEditorMode.zip"
            }
            Pack::Emotes => {
                "https://github.com/CptnMathh/CptnTrainer/releases/download/Release-v3.5.0/EmotePack.zip"
            }
        }
    }

    fn part(self) -> PathBuf {
        folder().join(match self {
            Pack::Previews => "previews.zip.download",
            Pack::Emotes => "emotes.zip.download",
        })
    }
}

/// The trainer's folder, `%LOCALAPPDATA%\victory\CptnTrainer`.
pub fn folder() -> PathBuf {
    crate::log_path().parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Where the trainer reads its emotes first: its override, else its folder.
fn emotes_dir() -> PathBuf {
    std::env::var_os("CPTNTRAINER_EMOTES_DIR")
        .map(PathBuf::from)
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| folder().join("emotes"))
}

#[derive(Clone, PartialEq, Debug)]
pub enum Phase {
    /// Nothing asked yet in this window.
    Idle,
    Connecting,
    Downloading,
    Extracting,
    Done,
    /// Unpacked as one file, which the Editor's Import reads.
    DoneToImport,
    /// The release has no such file.
    NotOnline,
    Cancelled,
    Failed(String),
}

/// What the window draws of a pack.
#[derive(Clone, Debug)]
pub struct View {
    pub phase: Phase,
    /// Bytes: downloaded, or unpacked while extracting.
    pub done: u64,
    /// 0 when the server does not say.
    pub total: u64,
    /// Bytes per second.
    pub speed: f64,
}

impl View {
    pub fn running(&self) -> bool {
        matches!(self.phase, Phase::Connecting | Phase::Downloading | Phase::Extracting)
    }

    /// The share done, 0 to 1; `None` when the size is unknown.
    pub fn share(&self) -> Option<f32> {
        (self.total > 0).then(|| (self.done as f64 / self.total as f64).min(1.0) as f32)
    }
}

struct Slot {
    phase: Phase,
    done: u64,
    total: u64,
    meter: Meter,
}

static SLOTS: [Mutex<Slot>; 2] = [const {
    Mutex::new(Slot { phase: Phase::Idle, done: 0, total: 0, meter: Meter(VecDeque::new()) })
}; 2];
static CANCEL: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];

fn with<T>(pack: Pack, f: impl FnOnce(&mut Slot) -> T) -> T {
    f(&mut SLOTS[pack as usize].lock().unwrap_or_else(|e| e.into_inner()))
}

pub fn view(pack: Pack) -> View {
    with(pack, |s| View {
        phase: s.phase.clone(),
        done: s.done,
        total: s.total,
        speed: s.meter.speed(Instant::now()),
    })
}

pub fn any_running() -> bool {
    PACKS.iter().any(|&p| view(p).running())
}

pub fn cancel(pack: Pack) {
    CANCEL[pack as usize].store(true, Ordering::Relaxed);
}

fn cancelled(pack: Pack) -> bool {
    CANCEL[pack as usize].load(Ordering::Relaxed)
}

/// Stops both and gives the workers a moment to remove their files.
pub fn stop_all() {
    PACKS.iter().for_each(|&p| cancel(p));
    let until = Instant::now() + Duration::from_millis(1500);
    while any_running() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Removes what a killed launcher left; a file still being written by
/// another launcher is held by it and stays.
pub fn cleanup() {
    for pack in PACKS {
        let _ = std::fs::remove_file(pack.part());
    }
}

/// What this PC already has: the emotes whole (1) or not (0), or how many
/// previews.
pub fn installed(pack: Pack) -> usize {
    match pack {
        Pack::Emotes => usize::from(emotes_dir().join(EMOTES_MARK).is_file()),
        Pack::Previews => std::fs::read_dir(folder().join("thumbnails")).map_or(0, |dir| {
            dir.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".thumb")).count()
        }),
    }
}

/// Starts a pack's download; nothing when it already runs.
pub fn start(pack: Pack) {
    let free = with(pack, |s| {
        if matches!(s.phase, Phase::Connecting | Phase::Downloading | Phase::Extracting) {
            return false;
        }
        *s = Slot { phase: Phase::Connecting, done: 0, total: 0, meter: Meter(VecDeque::new()) };
        true
    });
    if !free {
        return;
    }
    CANCEL[pack as usize].store(false, Ordering::Relaxed);
    std::thread::spawn(move || {
        let end = run(pack);
        let end = if cancelled(pack) && !matches!(end, Phase::Done | Phase::DoneToImport) {
            Phase::Cancelled
        } else {
            end
        };
        crate::log_line(&format!("injector: {pack:?} pack: {end:?}"));
        with(pack, |s| s.phase = end);
    });
}

/// Another previews' pack than the one unpacked here is online.
static NEWER: AtomicBool = AtomicBool::new(false);

pub fn newer(pack: Pack) -> bool {
    pack == Pack::Previews && NEWER.load(Ordering::Relaxed)
}

/// Looks whether the previews' pack online changed, on its own thread and
/// once in a while: the window calls it again and again.
pub fn look() {
    const EVERY: Duration = Duration::from_secs(600);
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if view(Pack::Previews).running() {
        return;
    }
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < EVERY) {
            return;
        }
        *last = Some(Instant::now());
    }
    std::thread::spawn(|| {
        let had = stamp(&folder());
        // Never downloaded here: there is nothing to compare.
        if had == (0, String::new()) {
            return;
        }
        if let Ok(online) = update::head(Pack::Previews.url())
            // A download made meanwhile has the last word.
            && !view(Pack::Previews).running()
            && stamp(&folder()) == had
        {
            NEWER.store(differs(&had, &online), Ordering::Relaxed);
        }
    });
}

/// Whether these are two archives, by their sizes and dates. What one of the
/// two does not say tells nothing.
fn differs(had: &(u64, String), online: &(u64, String)) -> bool {
    (had.0 != 0 && online.0 != 0 && had.0 != online.0)
        || (!had.1.is_empty() && !online.1.is_empty() && had.1 != online.1)
}

/// The size and the date of the pack unpacked last; 0 and empty for none.
fn stamp(at: &Path) -> (u64, String) {
    let text = std::fs::read_to_string(at.join(RECORD)).unwrap_or_default();
    let of = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=')).unwrap_or_default();
    (of("size").parse().unwrap_or(0), of("date").to_owned())
}

fn run(pack: Pack) -> Phase {
    let part = pack.part();
    let out = fetch(pack, &part).and_then(|(zip, date)| {
        with(pack, |s| {
            s.phase = Phase::Extracting;
            s.done = 0;
            s.total = 0;
        });
        let mut progress = |done, total| {
            with(pack, |s| (s.done, s.total) = (done, total));
            !cancelled(pack)
        };
        match pack {
            Pack::Previews => unpack_previews(zip, &folder(), &date, &mut progress),
            Pack::Emotes => unpack_emotes(zip, &emotes_dir(), &mut progress),
        }
        .map_err(Failed::Other)
    });
    match out {
        Ok(phase) => phase,
        Err(Failed::Status(404)) => Phase::NotOnline,
        Err(Failed::Status(code)) => Phase::Failed(format!("HTTP {code}")),
        Err(Failed::Other(e)) => Phase::Failed(e),
    }
}

/// The file a download goes to: gone once closed, however that happens, and
/// not shared, so a second launcher cannot write the same one.
fn passing_file(part: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .share_mode(0)
        .custom_flags(DELETE_ON_CLOSE)
        .open(part)
}

/// The archive, and when it was put online.
fn fetch(pack: Pack, part: &Path) -> Result<(File, String), Failed> {
    std::fs::create_dir_all(folder()).map_err(text)?;
    let mut file = passing_file(part).map_err(text)?;
    let mut received = 0u64;
    let mut hash = update::Sha256::new();
    let date = update::stream(pack.url(), |total, chunk| {
        if cancelled(pack) {
            return Err("cancelled".into());
        }
        received += chunk.len() as u64;
        if total.max(received) > ZIP_MAX {
            return Err("the file is too large".into());
        }
        file.write_all(chunk).map_err(text)?;
        if hash.as_mut().is_some_and(|h| !h.update(chunk)) {
            hash = None;
        }
        with(pack, |s| {
            s.phase = Phase::Downloading;
            s.total = total;
            s.done += chunk.len() as u64;
            s.meter.add(Instant::now(), s.done);
        });
        Ok(())
    })?;
    file.flush().map_err(text)?;
    // GitHub unreachable for the digest: HTTPS and the ZIP's own sums stay.
    if let (Some(ours), Some(theirs)) = (hash.and_then(update::Sha256::finish), update::published_digest(pack.url()))
        && ours != theirs
    {
        return Err("the download does not match the published SHA-256".to_owned().into());
    }
    Ok((file, date))
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Reports `(done, total)` bytes; `false` asks to stop.
type Progress<'a> = &'a mut dyn FnMut(u64, u64) -> bool;

/// FNV-1a, as the Editor sums its pictures.
fn sum(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// The pictures a pack brought before, with the sum of each.
fn recorded(to: &Path) -> BTreeMap<String, u64> {
    std::fs::read_to_string(to.join(RECORD))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(name, _)| !matches!(*name, "size" | "date"))
        .filter_map(|(name, v)| Some((name.to_owned(), u64::from_str_radix(v, 16).ok()?)))
        .collect()
}

/// The previews: every `.thumb` of the archive, whatever folder it is in.
/// A picture already there stays, it may be the player's own, unless it is
/// as a pack brought it.
fn unpack_previews(from: File, to: &Path, date: &str, progress: Progress) -> Result<Phase, String> {
    let bytes = from.metadata().map_err(text)?.len();
    let mut zip = zip::ZipArchive::new(from).map_err(text)?;
    unpacked_size(&mut zip)?;
    let dir = to.join("thumbnails");
    std::fs::create_dir_all(&dir).map_err(text)?;
    let count = zip.len();
    let (mut pictures, mut packs) = (0, 0);
    let mut known = recorded(to);
    for i in 0..count {
        if !progress(i as u64, count as u64) {
            return Err("cancelled".into());
        }
        let mut entry = zip.by_index(i).map_err(text)?;
        let name = entry.name().rsplit(['/', '\\']).next().unwrap_or_default().to_owned();
        if name.ends_with(".ctpack") {
            let size = entry.size();
            write_aside(&mut entry, size, &to.join(CTPACK))?;
            packs += 1;
        } else if name.strip_suffix(".thumb").is_some_and(preview_name) && entry.size() <= PREVIEW_MAX {
            pictures += 1;
            let file = dir.join(&name);
            let size = entry.size();
            let mut data = Vec::new();
            (&mut entry).take(PREVIEW_MAX + 1).read_to_end(&mut data).map_err(text)?;
            let name = name.trim_end_matches(".thumb");
            let new = sum(&data);
            let there = std::fs::read(&file).ok().map(|b| sum(&b));
            if there != Some(new) {
                if file.exists() && (there.is_none() || there != known.get(name).copied()) {
                    continue;
                }
                write_aside(&mut data.as_slice(), size, &file)?;
            }
            known.insert(name.to_owned(), new);
        }
    }
    if pictures + packs > 0 {
        let mut record = format!("size={bytes}\ndate={date}\n");
        for (name, sum) in &known {
            record.push_str(&format!("{name}={sum:016x}\n"));
        }
        write_aside(&mut record.as_bytes(), record.len() as u64, &to.join(RECORD))?;
        NEWER.store(false, Ordering::Relaxed);
    }
    match (pictures, packs) {
        (0, 0) => Err("no Editor preview in the archive".into()),
        (_, 0) => Ok(Phase::Done),
        _ => Ok(Phase::DoneToImport),
    }
}

/// The bytes the whole archive says it unpacks to, refused when too many.
fn unpacked_size(zip: &mut zip::ZipArchive<File>) -> Result<u64, String> {
    let mut total = 0u64;
    for i in 0..zip.len() {
        total = total.saturating_add(zip.by_index_raw(i).map_err(text)?.size());
    }
    if total > UNPACKED_MAX { Err("the archive is too large".into()) } else { Ok(total) }
}

/// Only the characters the trainer puts in a picture's name.
fn preview_name(name: &str) -> bool {
    (1..=96).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The emotes: the archive as it is, less the folder it may be wrapped in.
/// The mark goes away first and comes back last: a stopped unpacking never
/// passes for a whole pack.
fn unpack_emotes(from: File, to: &Path, progress: Progress) -> Result<Phase, String> {
    let mut zip = zip::ZipArchive::new(from).map_err(text)?;
    let total = unpacked_size(&mut zip)?;
    let mut mark = None;
    for i in 0..zip.len() {
        let entry = zip.by_index_raw(i).map_err(text)?;
        if let Some(path) = entry.enclosed_name()
            && path.file_name().is_some_and(|n| n == EMOTES_MARK)
        {
            mark = Some((i, path.parent().map(Path::to_path_buf).unwrap_or_default()));
        }
    }
    let Some((mark, root)) = mark else {
        return Err(format!("{EMOTES_MARK} is not in the archive"));
    };
    std::fs::create_dir_all(to).map_err(text)?;
    match std::fs::remove_file(to.join(EMOTES_MARK)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(text(e)),
        _ => {}
    }
    let mut done = 0;
    for i in (0..zip.len()).filter(|&i| i != mark).chain([mark]) {
        if !progress(done, total) {
            return Err("cancelled".into());
        }
        let mut entry = zip.by_index(i).map_err(text)?;
        let size = entry.size();
        done += size;
        // `enclosed_name` refuses a path that would leave the folder.
        let Some(path) = entry.enclosed_name() else { continue };
        let Ok(inner) = path.strip_prefix(&root) else { continue };
        let file = to.join(inner);
        if entry.is_dir() {
            std::fs::create_dir_all(&file).map_err(text)?;
            continue;
        }
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(text)?;
        }
        write_aside(&mut entry, size, &file)?;
    }
    Ok(Phase::Done)
}

/// Written aside and renamed: a stop never leaves half a file. The ZIP's
/// own checksum is verified by the read reaching its end. More bytes than
/// the `size` the archive announced are refused.
fn write_aside(from: &mut impl Read, size: u64, to: &Path) -> Result<(), String> {
    let mut aside = to.as_os_str().to_owned();
    aside.push(".part");
    let aside = PathBuf::from(aside);
    let named = |e: io::Error| format!("{}: {e}", to.file_name().unwrap_or_default().to_string_lossy());
    File::create(&aside)
        .and_then(|mut out| {
            if io::copy(&mut from.take(size.saturating_add(1)), &mut out)? > size {
                return Err(io::Error::other("longer than announced"));
            }
            Ok(())
        })
        .and_then(|()| std::fs::rename(&aside, to))
        .map_err(|e| {
            let _ = std::fs::remove_file(&aside);
            named(e)
        })
}

/// The bytes received at a few recent moments, for the current speed.
struct Meter(VecDeque<(Instant, u64)>);

impl Meter {
    fn add(&mut self, now: Instant, bytes: u64) {
        // Ten points a second are enough; the chunks come far faster.
        if self.0.back().is_some_and(|(t, _)| now - *t < Duration::from_millis(100)) {
            return;
        }
        self.0.push_back((now, bytes));
        while self.0.len() > 2 && now - self.0[0].0 > SPEED_WINDOW {
            self.0.pop_front();
        }
    }

    /// Bytes per second up to `now`: falls when nothing comes any more.
    fn speed(&self, now: Instant) -> f64 {
        let (Some(first), Some(last)) = (self.0.front(), self.0.back()) else { return 0.0 };
        let stalled = now.saturating_duration_since(last.0) > SPEED_WINDOW;
        let span = (last.0 - first.0).as_secs_f64();
        if stalled || span <= 0.0 { 0.0 } else { (last.1 - first.1) as f64 / span }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cptn-packs-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn archive(at: &Path, files: &[(&str, &[u8])]) -> PathBuf {
        let path = at.join("pack.zip");
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        for (name, data) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    fn open(zip: &Path) -> File {
        File::open(zip).unwrap()
    }

    #[test]
    fn the_downloads_file_goes_away_with_its_handle() {
        use std::io::{Seek, SeekFrom};
        let dir = scratch("passing");
        let part = dir.join("x.zip.download");
        // What a launcher killed before this version left behind.
        std::fs::write(&part, b"old").unwrap();
        let mut file = passing_file(&part).unwrap();
        file.write_all(b"new").unwrap();
        file.seek(SeekFrom::Start(0)).unwrap();
        let mut back = String::new();
        file.read_to_string(&mut back).unwrap();
        assert_eq!(back, "new");
        assert!(passing_file(&part).is_err(), "a second launcher must not share it");
        drop(file);
        assert!(!part.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_entry_longer_than_announced_is_refused() {
        let dir = scratch("long");
        let to = dir.join("a.bin");
        assert!(write_aside(&mut &b"12345"[..], 4, &to).is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        assert!(write_aside(&mut &b"1234"[..], 4, &to).is_ok() && to.is_file());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn previews_come_out_flat_and_never_replace_ones_own() {
        let dir = scratch("previews");
        let zip = archive(
            &dir,
            &[
                ("Previews/thumbnails/o00000000000000aa.thumb", b"new"),
                ("m-spawn.thumb", b"kept?"),
                ("..\\evil.exe", b"no"),
                ("bad name!.thumb", b"no"),
            ],
        );
        std::fs::create_dir_all(dir.join("thumbnails")).unwrap();
        std::fs::write(dir.join("thumbnails/m-spawn.thumb"), b"mine").unwrap();
        assert_eq!(unpack_previews(open(&zip), &dir, "today", &mut |_, _| true), Ok(Phase::Done));
        assert_eq!(std::fs::read(dir.join("thumbnails/o00000000000000aa.thumb")).unwrap(), b"new");
        assert_eq!(std::fs::read(dir.join("thumbnails/m-spawn.thumb")).unwrap(), b"mine");
        assert_eq!(std::fs::read_dir(dir.join("thumbnails")).unwrap().count(), 2);
        // What the Editor compares with the archive online.
        let size = std::fs::metadata(&zip).unwrap().len();
        let record = std::fs::read_to_string(dir.join(RECORD)).unwrap();
        assert!(record.starts_with(&format!("size={size}\ndate=today\no00000000000000aa=")), "{record}");
        assert!(!record.contains("m-spawn"), "the player's is not the pack's");
        assert_eq!(stamp(&dir), (size, "today".to_owned()));
        // The next pack replaces its own picture, not the player's.
        let zip = archive(&dir, &[("o00000000000000aa.thumb", b"newer"), ("m-spawn.thumb", b"kept?")]);
        assert_eq!(unpack_previews(open(&zip), &dir, "later", &mut |_, _| true), Ok(Phase::Done));
        assert_eq!(std::fs::read(dir.join("thumbnails/o00000000000000aa.thumb")).unwrap(), b"newer");
        assert_eq!(std::fs::read(dir.join("thumbnails/m-spawn.thumb")).unwrap(), b"mine");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn another_archive_is_told_by_its_size_or_its_date() {
        let of = |size, date: &str| (size, date.to_owned());
        let had = of(10, "Mon");
        assert!(!differs(&had, &of(10, "Mon")));
        assert!(differs(&had, &of(11, "Mon")));
        assert!(differs(&had, &of(10, "Tue")));
        // A server that says nothing announces no update.
        assert!(!differs(&had, &of(0, "")));
        assert!(!differs(&of(10, ""), &of(10, "Tue")));
        assert_eq!(stamp(Path::new("no such folder")), of(0, ""));
    }

    #[test]
    #[ignore = "asks GitHub"]
    fn github_says_the_size_and_the_date() {
        let (size, date) = update::head(Pack::Emotes.url()).ok().unwrap();
        assert!(size > 1 << 20 && date.ends_with("GMT"), "{size} {date}");
    }

    #[test]
    fn an_archive_without_the_expected_files_is_refused() {
        let dir = scratch("wrong");
        let zip = archive(&dir, &[("readme.txt", b"hello")]);
        assert!(unpack_previews(open(&zip), &dir, "", &mut |_, _| true).is_err());
        assert!(unpack_emotes(open(&zip), &dir.join("emotes"), &mut |_, _| true).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn emotes_lose_their_wrapping_folder_and_a_stop_leaves_no_mark() {
        let dir = scratch("emotes");
        let to = dir.join("emotes");
        let zip = archive(
            &dir,
            &[("EmotePack/emote_icons_fn.bin", b"mark"), ("EmotePack/poses/a.vian", b"pose"), ("../out.txt", b"no")],
        );
        assert_eq!(unpack_emotes(open(&zip), &to, &mut |_, _| true), Ok(Phase::Done));
        assert_eq!(std::fs::read(to.join("poses/a.vian")).unwrap(), b"pose");
        assert!(to.join(EMOTES_MARK).is_file() && !dir.join("out.txt").exists());
        // Stopped before the last file, the mark: not a whole pack any more.
        let mut calls = 0;
        let stopped = unpack_emotes(open(&zip), &to, &mut |_, _| {
            calls += 1;
            calls < 3
        });
        assert!(stopped.is_err() && !to.join(EMOTES_MARK).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_speed_is_the_recent_one_and_falls_when_stalled() {
        let t0 = Instant::now();
        let mut m = Meter(VecDeque::new());
        for i in 0..100u64 {
            // 1 MB/s for 5 s, then 4 MB/s for 5 s.
            let bytes = if i < 50 { i * 100_000 } else { 5_000_000 + (i - 50) * 400_000 };
            m.add(t0 + Duration::from_millis(i * 100), bytes);
        }
        let end = t0 + Duration::from_millis(9_900);
        assert!((m.speed(end) - 4_000_000.0).abs() < 100_000.0, "{}", m.speed(end));
        assert_eq!(m.speed(end + Duration::from_secs(5)), 0.0);
    }
}
