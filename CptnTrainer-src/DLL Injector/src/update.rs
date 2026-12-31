// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The Update button: asks GitHub for the latest release, downloads the
//! injector (and the loose DLL when one sits beside it), checks each
//! file's SHA-256 against the digest GitHub publishes, then swaps itself.
//!
//! A release must carry `CptnTrainer-Injector.exe` as an asset and a tag
//! holding the version (`v3.5.0`, `Release-v3.5.0`). Without the asset or
//! its digest nothing is installed: the releases page is offered instead.

use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALG_HANDLE, BCryptCreateHash, BCryptDestroyHash,
    BCryptFinishHash, BCryptHash, BCryptHashData,
};

const API: &str = "https://api.github.com/repos/CptnMathh/CptnTrainer/releases/latest";
pub const PAGE: &str = "https://github.com/CptnMathh/CptnTrainer/releases/latest";
const INJECTOR: &str = "CptnTrainer-Injector.exe";
const DLL: &str = "CptnTrainer.dll";
/// No release file comes near this; a longer answer is refused.
const SIZE_MAX: usize = 300 * 1024 * 1024;

#[derive(Clone)]
pub struct Asset {
    url: String,
    /// Lower-case hex SHA-256.
    digest: String,
}

pub struct Release {
    pub tag: String,
    injector: Option<Asset>,
    dll: Option<Asset>,
}

pub enum Found {
    UpToDate,
    /// Newer, and installable from here.
    Ready(Release),
    /// Newer, but without a verifiable injector: the page only.
    Manual(String),
}

/// The numbers of a tag or version, `Release-v3.4.3` -> [3, 4, 3].
fn version(text: &str) -> [u32; 3] {
    let start = text.find(|c: char| c.is_ascii_digit()).unwrap_or(text.len());
    let mut out = [0; 3];
    for (slot, part) in out.iter_mut().zip(text[start..].split('.')) {
        let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
        *slot = digits.parse().unwrap_or(0);
    }
    out
}

fn parse(json: &[u8]) -> Result<Release, String> {
    let v: serde_json::Value = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().ok_or("no release found")?.to_owned();
    let asset = |name: &str| {
        let a = v["assets"].as_array()?.iter().find(|a| a["name"].as_str() == Some(name))?;
        let url = a["browser_download_url"].as_str()?;
        let digest = a["digest"].as_str()?.strip_prefix("sha256:")?;
        (url.starts_with("https://github.com/") && digest.len() == 64).then(|| Asset {
            url: url.to_owned(),
            digest: digest.to_ascii_lowercase(),
        })
    };
    Ok(Release { injector: asset(INJECTOR), dll: asset(DLL), tag })
}

/// Days since `repo` (`owner/name`) published its latest GitHub release.
/// `None` when the repo has no release or GitHub cannot be reached, so the
/// favorites page hides the line rather than showing a guess.
pub fn release_age_days(repo: &str) -> Option<i64> {
    let json = get(&format!("https://api.github.com/repos/{repo}/releases/latest")).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&json).ok()?;
    let then = epoch(v["published_at"].as_str()?)?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    Some(((now - then).max(0)) / 86_400)
}

/// Seconds since the epoch of an ISO-8601 UTC time (`2026-12-20T12:00:00Z`).
fn epoch(iso: &str) -> Option<i64> {
    let n = |a: usize, z: usize| iso.get(a..z)?.parse::<i64>().ok();
    let (y, mo, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (h, mi, sec) = (n(11, 13)?, n(14, 16)?, n(17, 19)?);
    // Days since 1970, Howard Hinnant's days_from_civil.
    let y = if mo <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if mo > 2 { mo - 3 } else { mo + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3_600 + mi * 60 + sec)
}

pub fn check() -> Result<Found, String> {
    let release = parse(&get(API)?)?;
    Ok(if version(&release.tag) <= version(env!("CARGO_PKG_VERSION")) {
        Found::UpToDate
    } else if release.injector.is_some() {
        Found::Ready(release)
    } else {
        Found::Manual(release.tag)
    })
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

struct Handle(*mut core::ffi::c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: a WinHTTP handle of ours, closed once.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn handle(raw: *mut core::ffi::c_void, what: &str) -> Result<Handle, String> {
    if raw.is_null() {
        Err(format!("{what}: {}", std::io::Error::last_os_error()))
    } else {
        Ok(Handle(raw))
    }
}

/// An HTTPS GET kept in memory, for the small answers and the release files.
fn get(url: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    stream(url, |_, chunk| {
        out.extend_from_slice(chunk);
        if out.len() > SIZE_MAX { Err("the file is too large".into()) } else { Ok(()) }
    })
    .map_err(|e| match e {
        Failed::Status(code) => format!("GitHub answered {code}"),
        Failed::Other(e) => e,
    })?;
    Ok(out)
}

/// Why a request gave no file.
pub enum Failed {
    /// The server's answer, when it is not 200.
    Status(u32),
    Other(String),
}

impl From<String> for Failed {
    fn from(e: String) -> Self {
        Failed::Other(e)
    }
}

/// An HTTPS GET handed over piece by piece, with the size the server
/// announced (0 when it does not say); `each` stops it by failing.
/// Redirects are followed by WinHTTP, certificates checked. Gives back when
/// the file was put online, as the server says it (empty when it does not).
pub fn stream(url: &str, each: impl FnMut(u64, &[u8]) -> Result<(), String>) -> Result<String, Failed> {
    request(url, "GET", each).map(|(_, date)| date)
}

/// The size of the file at `url` and when it was put online, without the
/// file itself; 0 and empty for what the server does not say.
pub fn head(url: &str) -> Result<(u64, String), Failed> {
    request(url, "HEAD", |_, _| Ok(()))
}

fn request(
    url: &str,
    verb: &str,
    mut each: impl FnMut(u64, &[u8]) -> Result<(), String>,
) -> Result<(u64, String), Failed> {
    let rest = url.strip_prefix("https://").ok_or_else(|| "only https is accepted".to_owned())?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let fail = |what: &str| Failed::Other(format!("{what}: {}", std::io::Error::last_os_error()));
    // SAFETY: every string is NUL-ended and outlives its call; every
    // buffer is passed with its true length.
    unsafe {
        let session = handle(
            WinHttpOpen(
                wide("CptnTrainer-Injector").as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                null(),
                null(),
                0,
            ),
            "open",
        )?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 30_000, 30_000);
        let connection = handle(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0), "connect")?;
        let request = handle(
            WinHttpOpenRequest(
                connection.0,
                wide(verb).as_ptr(),
                wide(&format!("/{path}")).as_ptr(),
                null(),
                null(),
                null(),
                WINHTTP_FLAG_SECURE,
            ),
            "request",
        )?;
        if WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0 {
            return Err(fail("send"));
        }
        if WinHttpReceiveResponse(request.0, null_mut()) == 0 {
            return Err(fail("receive"));
        }
        let mut status = 0u32;
        let mut size = 4u32;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut size,
            null_mut(),
        ) == 0
        {
            return Err(fail("status"));
        }
        if status != 200 {
            return Err(Failed::Status(status));
        }
        // Read as text: the numeric form stops at 32 bits.
        let mut text = [0u16; 32];
        let mut size = size_of_val(&text) as u32;
        let announced = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_CONTENT_LENGTH,
            null(),
            text.as_mut_ptr().cast(),
            &mut size,
            null_mut(),
        ) != 0;
        let total = if announced {
            String::from_utf16_lossy(&text[..size as usize / 2]).trim().parse().unwrap_or(0)
        } else {
            0
        };
        let mut text = [0u16; 64];
        let mut size = size_of_val(&text) as u32;
        let dated = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_LAST_MODIFIED,
            null(),
            text.as_mut_ptr().cast(),
            &mut size,
            null_mut(),
        ) != 0;
        let date = if dated {
            String::from_utf16_lossy(&text[..size as usize / 2]).trim().to_owned()
        } else {
            String::new()
        };
        if verb == "HEAD" {
            return Ok((total, date));
        }
        let mut chunk = vec![0u8; 64 * 1024];
        let mut received = 0u64;
        loop {
            let mut got = 0u32;
            if WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), chunk.len() as u32, &mut got) == 0
            {
                return Err(fail("read"));
            }
            if got == 0 {
                // A connection cut early also reads as the end.
                return if total != 0 && received != total {
                    Err("the connection was cut".to_owned().into())
                } else {
                    Ok((total, date))
                };
            }
            received += u64::from(got);
            each(total, &chunk[..got as usize])?;
        }
    }
}

/// The SHA-256 GitHub publishes for the file at `url`, a release download
/// (`.../releases/download/<tag>/<name>`), when it can be asked.
pub fn published_digest(url: &str) -> Option<String> {
    let (repo, file) = url.strip_prefix("https://github.com/")?.split_once("/releases/download/")?;
    let (tag, name) = file.split_once('/')?;
    let json = get(&format!("https://api.github.com/repos/{repo}/releases/tags/{tag}")).ok()?;
    digest_of(&json, name)
}

fn digest_of(release: &[u8], name: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(release).ok()?;
    let asset = v["assets"].as_array()?.iter().find(|a| a["name"].as_str() == Some(name))?;
    let digest = asset["digest"].as_str()?.strip_prefix("sha256:")?;
    (digest.len() == 64).then(|| digest.to_ascii_lowercase())
}

/// A SHA-256 fed piece by piece, for a file too large to hold.
pub struct Sha256(BCRYPT_HASH_HANDLE);

impl Sha256 {
    pub fn new() -> Option<Self> {
        let mut hash: BCRYPT_HASH_HANDLE = null_mut();
        // SAFETY: the library allocates the object, destroyed in `drop`.
        let status = unsafe {
            BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut hash, null_mut(), 0, null(), 0, 0)
        };
        (status == 0).then_some(Self(hash))
    }

    pub fn update(&mut self, bytes: &[u8]) -> bool {
        // SAFETY: the length is the slice's own.
        unsafe { BCryptHashData(self.0, bytes.as_ptr(), bytes.len() as u32, 0) == 0 }
    }

    pub fn finish(self) -> Option<String> {
        let mut out = [0u8; 32];
        // SAFETY: `out` is the SHA-256 size.
        let status = unsafe { BCryptFinishHash(self.0, out.as_mut_ptr(), 32, 0) };
        (status == 0).then(|| out.iter().map(|b| format!("{b:02x}")).collect())
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        // SAFETY: a hash object of ours, destroyed once.
        unsafe { BCryptDestroyHash(self.0) };
    }
}

fn sha256(bytes: &[u8]) -> Option<String> {
    let mut out = [0u8; 32];
    // SAFETY: the input and output lengths are the buffers' own.
    let status = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            bytes.as_ptr(),
            u32::try_from(bytes.len()).ok()?,
            out.as_mut_ptr(),
            32,
        )
    };
    (status == 0).then(|| out.iter().map(|b| format!("{b:02x}")).collect())
}

/// Downloads an asset and keeps it only when it is the published file.
fn fetch(asset: &Asset) -> Result<Vec<u8>, String> {
    let bytes = get(&asset.url)?;
    if !bytes.starts_with(b"MZ") || sha256(&bytes).as_deref() != Some(&asset.digest) {
        return Err("the download does not match the published SHA-256".into());
    }
    Ok(bytes)
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Puts `bytes` at `path`; what was there stays as `path.old`.
fn swap(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let new = beside(path, ".new");
    let old = beside(path, ".old");
    std::fs::write(&new, bytes)?;
    let _ = std::fs::remove_file(&old);
    // A running exe cannot be overwritten, but it can be renamed.
    std::fs::rename(path, &old)?;
    if let Err(e) = std::fs::rename(&new, path) {
        let _ = std::fs::rename(&old, path);
        return Err(e);
    }
    Ok(())
}

/// Installs the release over this exe and returns its path to start.
/// Everything is downloaded and verified before the first file changes.
pub fn install(release: &Release) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let injector = fetch(release.injector.as_ref().ok_or("no injector in the release")?)?;
    // A DLL beside the exe wins over the embedded one: left stale, the
    // update would change nothing.
    let loose = exe.with_file_name(DLL);
    let dll = match &release.dll {
        Some(asset) if loose.is_file() => Some(fetch(asset)?),
        _ => None,
    };
    if loose.is_file() {
        match dll {
            Some(bytes) => swap(&loose, &bytes),
            None => {
                let old = beside(&loose, ".old");
                let _ = std::fs::remove_file(&old);
                std::fs::rename(&loose, old)
            }
        }
        .map_err(|e| format!("{DLL}: {e}"))?;
    }
    swap(&exe, &injector).map_err(|e| format!("{INJECTOR}: {e}"))?;
    Ok(exe)
}

/// Removes the previous version's files, at startup.
pub fn cleanup() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(beside(&exe, ".old"));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn epoch_matches_known_times() {
        assert_eq!(super::epoch("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(super::epoch("2000-01-01T00:00:00Z"), Some(946_684_800));
        assert_eq!(super::epoch("2026-12-20T12:00:00Z"), Some(1_797_768_000));
        assert!(super::epoch("nonsense").is_none());
    }

    use super::*;

    #[test]
    fn tags_compare_as_numbers() {
        assert_eq!(version("Release-v3.4.3"), [3, 4, 3]);
        assert!(version("v3.10.0") > version("3.9.9"));
    }

    #[test]
    fn a_digest_is_found_by_the_files_name() {
        let hex = "AB".repeat(32);
        let json = format!(r#"{{"assets":[{{"name":"a.zip","digest":"sha256:{hex}"}},{{"name":"b.zip"}}]}}"#);
        assert_eq!(digest_of(json.as_bytes(), "a.zip"), Some(hex.to_lowercase()));
        assert_eq!(digest_of(json.as_bytes(), "b.zip"), None);
    }

    #[test]
    fn a_hash_fed_by_pieces_is_the_whole_files() {
        let mut h = Sha256::new().unwrap();
        assert!(h.update(b"a") && h.update(b"bc"));
        assert_eq!(h.finish(), sha256(b"abc"));
    }

    #[test]
    fn an_asset_without_a_digest_is_not_installable() {
        let r = parse(br#"{"tag_name":"v9.0.0","assets":[{"name":"CptnTrainer-Injector.exe",
            "browser_download_url":"https://github.com/x/y.exe"}]}"#)
        .unwrap();
        assert!(r.injector.is_none());
    }
}
