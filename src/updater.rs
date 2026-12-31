use std::ffi::c_void;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

const RELEASES_API: &str = "https://api.github.com/repos/grtgee/Rust-Mix/releases/latest";
const FALLBACK_RELEASE: &str = "https://github.com/grtgee/Rust-Mix/releases/latest";
const WM_UPDATE_EXIT: u32 = 0x8003;
type InternetHandle = isize;

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub page_url: String,
    pub download_url: Option<String>,
    pub sha256: Option<String>,
}

static RELEASE: OnceLock<Mutex<Option<Release>>> = OnceLock::new();
static INSTALLING: AtomicBool = AtomicBool::new(false);

fn release_slot() -> &'static Mutex<Option<Release>> {
    RELEASE.get_or_init(|| Mutex::new(None))
}

pub fn has_update() -> bool {
    release_slot()
        .lock()
        .map(|release| release.is_some())
        .unwrap_or(false)
}

pub fn check_in_background() {
    std::thread::spawn(|| {
        if let Ok(Some(release)) = check_latest() {
            if let Ok(mut slot) = release_slot().lock() {
                *slot = Some(release);
            }
        }
    });
}

pub fn start_install(hwnd: isize) {
    if INSTALLING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let release = release_slot().lock().ok().and_then(|slot| slot.clone());
    let Some(release) = release else {
        INSTALLING.store(false, Ordering::Release);
        return;
    };
    std::thread::spawn(move || {
        let installed = release
            .download_url
            .as_deref()
            .zip(release.sha256.as_deref())
            .and_then(|(url, digest)| download_and_stage(url, digest, &release.version).ok())
            .and_then(|stage| launch_replacer(stage, &release.page_url, std::process::id()).ok());
        if installed.is_some() {
            unsafe {
                PostMessageW(hwnd, WM_UPDATE_EXIT, 0, 0);
            }
        } else {
            INSTALLING.store(false, Ordering::Release);
            crate::native::open_url(&release.page_url);
        }
    });
}

fn check_latest() -> Result<Option<Release>, String> {
    let body = get_https(RELEASES_API, 2 * 1024 * 1024)?;
    let json: serde_json::Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    let tag = json
        .get("tag_name")
        .and_then(serde_json::Value::as_str)
        .ok_or("GitHub release has no tag_name")?;
    if !is_newer(tag, env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    let page_url = json
        .get("html_url")
        .and_then(serde_json::Value::as_str)
        .unwrap_or(FALLBACK_RELEASE)
        .to_owned();
    let asset = json
        .get("assets")
        .and_then(serde_json::Value::as_array)
        .and_then(|assets| {
            assets.iter().find(|asset| {
                asset
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|name| name.to_ascii_lowercase().ends_with(".exe"))
                    && asset
                        .get("browser_download_url")
                        .and_then(serde_json::Value::as_str)
                        .is_some()
            })
        });
    let download_url = asset.and_then(|asset| {
        asset
            .get("browser_download_url")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    });
    let sha256 = asset.and_then(|asset| {
        asset
            .get("digest")
            .and_then(serde_json::Value::as_str)
            .and_then(|digest| digest.strip_prefix("sha256:"))
            .map(str::to_owned)
    });
    Ok(Some(Release {
        version: tag.trim_start_matches('v').to_owned(),
        page_url,
        download_url,
        sha256,
    }))
}

fn is_newer(remote: &str, current: &str) -> bool {
    fn parts(version: &str) -> Vec<u64> {
        version
            .trim_start_matches(['v', 'V'])
            .split(['-', '+'])
            .next()
            .unwrap_or_default()
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    }
    let remote = parts(remote);
    let current = parts(current);
    for i in 0..remote.len().max(current.len()) {
        let a = *remote.get(i).unwrap_or(&0);
        let b = *current.get(i).unwrap_or(&0);
        if a != b {
            return a > b;
        }
    }
    false
}

fn download_and_stage(url: &str, expected_sha256: &str, version: &str) -> Result<PathBuf, String> {
    if expected_sha256.len() != 64 || !expected_sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("The release asset has no valid SHA-256 digest".into());
    }
    let bytes = get_https(url, 160 * 1024 * 1024)?;
    if bytes.len() < 64 || &bytes[..2] != b"MZ" {
        return Err("The downloaded file is not a Windows executable".into());
    }
    if !sha256(&bytes)?.eq_ignore_ascii_case(expected_sha256) {
        return Err("The downloaded file failed its SHA-256 check".into());
    }
    let safe_version: String = version
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
        .collect();
    let path = std::env::temp_dir().join(format!(
        "rustmix-update-{safe_version}-{}.exe",
        std::process::id()
    ));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

fn launch_replacer(stage: PathBuf, page_url: &str, parent_pid: u32) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let target = std::env::current_exe().map_err(|e| e.to_string())?;
    let script_path = std::env::temp_dir().join(format!("rustmix-update-{}.ps1", parent_pid));
    let quote = |value: &str| format!("'{}'", value.replace('\'', "''"));
    let script = format!(
        "$targetPid = {parent_pid}\n$stage = {}\n$target = {}\n$release = {}\n$deadline = (Get-Date).AddSeconds(45)\nwhile ((Get-Date) -lt $deadline) {{ if (-not (Get-Process -Id $targetPid -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 250 }}\ntry {{ Copy-Item -LiteralPath $stage -Destination $target -Force -ErrorAction Stop }} catch {{ Start-Process -FilePath $release; exit 1 }}\nStart-Process -FilePath $target\nRemove-Item -LiteralPath $stage -Force -ErrorAction SilentlyContinue\nRemove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue\n",
        quote(&stage.to_string_lossy()),
        quote(&target.to_string_lossy()),
        quote(page_url),
    );
    std::fs::write(&script_path, script).map_err(|e| e.to_string())?;
    let result = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&script_path)
        .creation_flags(0x0800_0000)
        .spawn();
    if let Err(error) = result {
        let _ = std::fs::remove_file(script_path);
        return Err(error.to_string());
    }
    Ok(())
}

fn get_https(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or("Only HTTPS update URLs are allowed")?;
    let (host, suffix) = rest.split_once('/').ok_or("Invalid update URL")?;
    let path = format!("/{suffix}");
    let host_w = wide(host);
    let path_w = wide(&path);
    let agent = wide(concat!("RustMix/", env!("CARGO_PKG_VERSION")));
    let verb = wide("GET");
    let headers = wide("Accept: application/vnd.github+json\r\nUser-Agent: RustMix-updater\r\n");
    unsafe {
        let session = WinHttpOpen(agent.as_ptr(), 0, std::ptr::null(), std::ptr::null(), 0);
        if session == 0 {
            return Err("Could not initialize the Windows HTTP client".into());
        }
        WinHttpSetTimeouts(session, 5_000, 5_000, 5_000, 15_000);
        let connection = WinHttpConnect(session, host_w.as_ptr(), 443, 0);
        if connection == 0 {
            WinHttpCloseHandle(session);
            return Err("Could not connect to GitHub".into());
        }
        let request = WinHttpOpenRequest(
            connection,
            verb.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            0x0080_0000,
        );
        if request == 0 {
            WinHttpCloseHandle(connection);
            WinHttpCloseHandle(session);
            return Err("Could not create the GitHub request".into());
        }
        let mut result = Err("GitHub did not return a response".to_owned());
        if WinHttpSendRequest(
            request,
            headers.as_ptr(),
            u32::MAX,
            std::ptr::null_mut(),
            0,
            0,
            0,
        ) != 0
            && WinHttpReceiveResponse(request, std::ptr::null_mut()) != 0
        {
            let mut body = Vec::new();
            loop {
                let mut available = 0u32;
                if WinHttpQueryDataAvailable(request, &mut available) == 0 {
                    result = Err("Could not read the GitHub response".into());
                    break;
                }
                if available == 0 {
                    result = Ok(body);
                    break;
                }
                if body.len().saturating_add(available as usize) > max_bytes {
                    result = Err("The update response exceeds the size limit".into());
                    break;
                }
                let start = body.len();
                body.resize(start + available as usize, 0);
                let mut read = 0u32;
                if WinHttpReadData(
                    request,
                    body[start..].as_mut_ptr().cast::<c_void>(),
                    available,
                    &mut read,
                ) == 0
                {
                    result = Err("Could not download the update file".into());
                    break;
                }
                body.truncate(start + read as usize);
            }
        }
        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connection);
        WinHttpCloseHandle(session);
        result
    }
}

fn sha256(bytes: &[u8]) -> Result<String, String> {
    type Provider = usize;
    type Hash = usize;
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn CryptAcquireContextW(
            provider: *mut Provider,
            container: *const u16,
            provider_name: *const u16,
            provider_type: u32,
            flags: u32,
        ) -> i32;
        fn CryptCreateHash(
            provider: Provider,
            algorithm: u32,
            key: usize,
            flags: u32,
            hash: *mut Hash,
        ) -> i32;
        fn CryptHashData(hash: Hash, data: *const u8, len: u32, flags: u32) -> i32;
        fn CryptGetHashParam(
            hash: Hash,
            param: u32,
            data: *mut u8,
            len: *mut u32,
            flags: u32,
        ) -> i32;
        fn CryptDestroyHash(hash: Hash) -> i32;
        fn CryptReleaseContext(provider: Provider, flags: u32) -> i32;
    }
    unsafe {
        let mut provider = 0;
        if CryptAcquireContextW(
            &mut provider,
            std::ptr::null(),
            std::ptr::null(),
            24,
            0xf000_0000,
        ) == 0
        {
            return Err("Could not initialize SHA-256".into());
        }
        let mut hash = 0;
        if CryptCreateHash(provider, 0x800c, 0, 0, &mut hash) == 0 {
            CryptReleaseContext(provider, 0);
            return Err("Could not create SHA-256 hash".into());
        }
        let mut digest = [0u8; 32];
        let mut size = digest.len() as u32;
        let ok = CryptHashData(hash, bytes.as_ptr(), bytes.len() as u32, 0) != 0
            && CryptGetHashParam(hash, 2, digest.as_mut_ptr(), &mut size, 0) != 0;
        CryptDestroyHash(hash);
        CryptReleaseContext(provider, 0);
        if !ok || size != 32 {
            return Err("Could not calculate SHA-256".into());
        }
        Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access_type: u32,
        proxy: *const u16,
        proxy_bypass: *const u16,
        flags: u32,
    ) -> InternetHandle;
    fn WinHttpConnect(
        session: InternetHandle,
        server: *const u16,
        port: u16,
        reserved: u32,
    ) -> InternetHandle;
    fn WinHttpOpenRequest(
        connection: InternetHandle,
        verb: *const u16,
        object: *const u16,
        version: *const u16,
        referrer: *const u16,
        accept_types: *const *const u16,
        flags: u32,
    ) -> InternetHandle;
    fn WinHttpSendRequest(
        request: InternetHandle,
        headers: *const u16,
        headers_len: u32,
        optional: *mut c_void,
        optional_len: u32,
        total_len: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(request: InternetHandle, reserved: *mut c_void) -> i32;
    fn WinHttpQueryDataAvailable(request: InternetHandle, available: *mut u32) -> i32;
    fn WinHttpReadData(
        request: InternetHandle,
        buffer: *mut c_void,
        to_read: u32,
        read: *mut u32,
    ) -> i32;
    fn WinHttpSetTimeouts(
        handle: InternetHandle,
        resolve: i32,
        connect: i32,
        send: i32,
        receive: i32,
    ) -> i32;
    fn WinHttpCloseHandle(handle: InternetHandle) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn PostMessageW(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> i32;
}
