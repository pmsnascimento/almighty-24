//! Update check: ask the public repository for its latest release, download the new program,
//! check its SHA-256 and swap it in. Only links inside the repository are used.
use serde_json::Value;

pub const REPO: &str = "pmsnascimento/almighty-24";
pub const API_HOST: &str = "api.github.com";
pub const API_PATH: &str = "/repos/pmsnascimento/almighty-24/releases/latest";
pub const PAGE: &str = "https://github.com/pmsnascimento/almighty-24/releases/latest";
pub const SOURCE: &str = "https://github.com/pmsnascimento/almighty-24";
const DOWNLOAD: &str = "https://github.com/pmsnascimento/almighty-24/releases/download/";
pub const EVERY_SECONDS: u64 = 24 * 3600;
const MAX_JSON: usize = 256 * 1024;
const MAX_EXE: usize = 8 * 1024 * 1024;

/// A release found online: its version, the download links and the notes.
#[derive(Clone, Debug, PartialEq)]
pub struct Info { pub version: String, pub exe_url: Option<String>, pub sums_url: Option<String>, pub notes: String }

/// "v0.9.5" or "0.9.5" as numbers, or None when it is not a version.
pub fn parts(s: &str) -> Option<Vec<u32>> {
    let p: Vec<&str> = s.trim().trim_start_matches('v').split('.').collect();
    if !(2..=4).contains(&p.len()) { return None; }
    p.iter().map(|x| x.parse().ok()).collect()
}

/// True when `latest` is a higher version than `current`. Text that is not a version gives false.
pub fn is_newer(current: &str, latest: &str) -> bool {
    let (Some(a), Some(b)) = (parts(current), parts(latest)) else { return false };
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y { return y > x; }
    }
    false
}

/// Reads the release JSON. Gives None when there is no newer version.
/// The short list of what is new, in the player's language: the Portuguese part comes first in the release text, the English part after "English".
pub fn notes_for(notes: &str, portuguese: bool, max_lines: usize) -> Vec<String> {
    let mut parts = notes.splitn(2, "**English**");
    let first = parts.next().unwrap_or("");
    let text = if portuguese { first } else { parts.next().unwrap_or(first) };
    text.lines().map(|l| l.trim().trim_start_matches('-').trim().replace("**", ""))
        .filter(|l| !l.is_empty() && l != "Português" && !l.starts_with('#'))
        .take(max_lines)
        .map(|l| if l.chars().count() > 140 { l.chars().take(137).collect::<String>() + "..." } else { l })
        .collect()
}

pub fn parse_release(json: &str, current: &str) -> Option<Info> {
    let v: Value = serde_json::from_str(json).ok()?;
    let tag = v["tag_name"].as_str()?;
    if !is_newer(current, tag) { return None; }
    let urls: Vec<String> = v["assets"].as_array().into_iter().flatten()
        .filter_map(|a| a["browser_download_url"].as_str())
        .filter(|u| u.starts_with(DOWNLOAD) && !u.contains("..")).map(String::from).collect();
    let notes = v["body"].as_str().unwrap_or("").chars().take(4000).collect();
    Some(Info {
        version: tag.trim_start_matches('v').into(),
        exe_url: urls.iter().find(|u| u.ends_with("-windows.exe")).cloned(),
        sums_url: urls.iter().find(|u| u.ends_with("SHA256SUMS.txt")).cloned(),
        notes,
    })
}

/// SHA-256 as lowercase hex.
pub fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]); }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 { h[i] = h[i].wrapping_add(v[i]); }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// The hash listed for [file] in a SHA256SUMS.txt text ("hash  name" per line).
pub fn hash_for(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let (h, n) = (it.next()?, it.next()?);
        (n.trim_start_matches('*') == file && h.len() == 64).then(|| h.to_lowercase())
    })
}

/// "https://host/path" as (host, path). Only https.
fn split_url(url: &str) -> Result<(&str, &str), String> {
    let rest = url.strip_prefix("https://").ok_or("not https")?;
    let i = rest.find('/').ok_or("no path")?;
    Ok((&rest[..i], &rest[i..]))
}

/// Asks the repository for its latest release. Ok(None) means up to date.
pub fn check(current: &str) -> Result<Option<Info>, String> {
    let body = http_get(API_HOST, API_PATH, MAX_JSON)?;
    let text = String::from_utf8(body).map_err(|_| "bad text".to_string())?;
    Ok(parse_release(&text, current))
}

/// Downloads the new program, checks its hash, and swaps it in place of the running one.
/// The old file is kept as ".old" and removed at the next start. Returns the path to start.
pub fn install(info: &Info) -> Result<std::path::PathBuf, String> {
    let (Some(exe_url), Some(sums_url)) = (&info.exe_url, &info.sums_url) else { return Err("no file".into()) };
    let name = exe_url.rsplit('/').next().ok_or("bad url")?.to_string();
    let (h, p) = split_url(sums_url)?;
    let sums = String::from_utf8(http_get(h, p, 64 * 1024)?).map_err(|_| "bad sums")?;
    let want = hash_for(&sums, &name).ok_or("no hash")?;
    let (h, p) = split_url(exe_url)?;
    let data = http_get(h, p, MAX_EXE)?;
    if data.len() < 100_000 || &data[..2] != b"MZ" { return Err("not a program".into()); }
    if sha256(&data) != want { return Err("hash does not match".into()); }
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let new = me.with_extension("new");
    let old = me.with_extension("old");
    std::fs::write(&new, &data).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&me, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&new, &me) { let _ = std::fs::rename(&old, &me); return Err(e.to_string()); }
    Ok(me)
}

/// Removes the leftover of an earlier update.
pub fn cleanup() {
    if let Ok(me) = std::env::current_exe() { let _ = std::fs::remove_file(me.with_extension("old")); let _ = std::fs::remove_file(me.with_extension("new")); }
}

/// Downloads one page over HTTPS with the Windows network library. It fails on errors, bad status or a body bigger than `max`.
#[cfg(windows)]
fn http_get(host: &str, path: &str, max: usize) -> Result<Vec<u8>, String> {
    use std::ffi::c_void;
    #[link(name = "winhttp")]
    extern "system" {
        /// Starts a network session.
        fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut c_void;
        /// Connects to a server.
        fn WinHttpConnect(session: *mut c_void, server: *const u16, port: u16, reserved: u32) -> *mut c_void;
        /// Creates a request on a connection.
        fn WinHttpOpenRequest(conn: *mut c_void, verb: *const u16, path: *const u16, version: *const u16, referrer: *const u16, accept: *const *const u16, flags: u32) -> *mut c_void;
        /// Sends the request.
        fn WinHttpSendRequest(req: *mut c_void, headers: *const u16, hlen: u32, optional: *const c_void, olen: u32, total: u32, ctx: usize) -> i32;
        /// Waits for the answer.
        fn WinHttpReceiveResponse(req: *mut c_void, reserved: *mut c_void) -> i32;
        /// Reads a header value, here the status code.
        fn WinHttpQueryHeaders(req: *mut c_void, level: u32, name: *const u16, buf: *mut c_void, len: *mut u32, index: *mut u32) -> i32;
        /// Reads the next piece of the answer body.
        fn WinHttpReadData(req: *mut c_void, buf: *mut c_void, n: u32, read: *mut u32) -> i32;
        /// Sets how long each step may wait.
        fn WinHttpSetTimeouts(h: *mut c_void, resolve: i32, connect: i32, send: i32, recv: i32) -> i32;
        /// Frees a network handle.
        fn WinHttpCloseHandle(h: *mut c_void) -> i32;
    }
    /// Converts text to a zero-ended UTF-16 list for Windows.
    fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
    /// Owns a network handle and closes it when dropped, so no handle is leaked.
    struct H(*mut c_void);
    /// Closes the handle at the end of its life.
    impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { WinHttpCloseHandle(self.0); } } } }
    unsafe {
        // Open a session, then connect, then send the request.
        let session = H(WinHttpOpen(w("Almighty24").as_ptr(), 0, std::ptr::null(), std::ptr::null(), 0));
        if session.0.is_null() { return Err("open failed".into()); }
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000);
        let conn = H(WinHttpConnect(session.0, w(host).as_ptr(), 443, 0));
        if conn.0.is_null() { return Err("connect failed".into()); }
        // WINHTTP_FLAG_SECURE
        let req = H(WinHttpOpenRequest(conn.0, w("GET").as_ptr(), w(path).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0x0080_0000));
        if req.0.is_null() { return Err("request failed".into()); }
        if WinHttpSendRequest(req.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(req.0, std::ptr::null_mut()) == 0 { return Err("no answer".into()); }
        // Read the status code. Anything but 200 is an error.
        let (mut status, mut size) = (0u32, 4u32);
        // WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER
        if WinHttpQueryHeaders(req.0, 19 | 0x2000_0000, std::ptr::null(), &mut status as *mut u32 as *mut c_void, &mut size, std::ptr::null_mut()) == 0 || status != 200 { return Err(format!("http {status}")); }
        // Read the body piece by piece, and stop if it grows too big.
        let mut out = Vec::new();
        let mut buf = vec![0u8; 16 * 1024];
        loop {
            let mut n = 0u32;
            if WinHttpReadData(req.0, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut n) == 0 { return Err("read failed".into()); }
            if n == 0 { break; }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > max { return Err("too big".into()); }
        }
        Ok(out)
    }
}

/// Stub for other systems, where updates are not available.
#[cfg(not(windows))]
fn http_get(_host: &str, _path: &str, _max: usize) -> Result<Vec<u8>, String> { Err("updates only work on Windows".into()) }
