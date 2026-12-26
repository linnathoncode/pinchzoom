//! Notices a newer release on GitHub. The page of the latest release forwards to the page of its
//! version, so one small request says enough: nothing is downloaded and nothing about you is sent.

use super::*;
use std::sync::OnceLock;
use std::time::Duration;

/// Where to ask: host, port, and whether it's https.
const SITE: (&str, u16, bool) = ("github.com", 443, true);
const PATH: &str = "/linnathoncode/pinchzoom/releases/latest";
const PAGE: &str = "https://github.com/linnathoncode/pinchzoom/releases/latest";

/// Right after sign-in there may be no network yet, so the first look waits a little.
const FIRST: Duration = Duration::from_secs(15);
const AGAIN: Duration = Duration::from_secs(24 * 60 * 60);
const AFTER_FAILURE: Duration = Duration::from_secs(30 * 60);

static NEWER: OnceLock<String> = OnceLock::new();

/// The newer version, once one was found.
pub(crate) fn newer() -> Option<&'static str> {
    NEWER.get().map(String::as_str)
}

/// Look now and then in the background, until there is something to show.
pub(crate) fn watch(hwnd: HWND) {
    std::thread::spawn(move || {
        std::thread::sleep(FIRST);
        loop {
            let pause = match unsafe { latest_page() } {
                Some(page) => {
                    if let Some(version) = version_in(&page).filter(|v| is_newer(v, env!("CARGO_PKG_VERSION"))) {
                        let _ = NEWER.set(version.to_string());
                        unsafe { PostMessageW(hwnd, WM_APP_UPDATE, 0, 0) };
                        return;
                    }
                    AGAIN
                }
                None => AFTER_FAILURE,
            };
            std::thread::sleep(pause);
        }
    });
}

/// Its number in the window's own menu. Windows keeps the last four bits, and everything from 0xF000.
pub(crate) const IN_WINDOW_MENU: usize = 0x1010;

/// Add it to the menu under the app icon in the title bar.
pub(crate) unsafe fn add_to_menu(hwnd: HWND) {
    let Some(version) = newer() else { return };
    let menu = GetSystemMenu(hwnd, 0);
    let label = wide(&format!("Update to {version}"));
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, MF_STRING, IN_WINDOW_MENU, label.as_ptr());
}

/// Open the release page. On its own thread: opening a page can run the message loop, which must not
/// happen while the state is borrowed.
pub(crate) fn open_page() {
    std::thread::spawn(|| unsafe {
        let (verb, page) = (wide("open"), wide(PAGE));
        ShellExecuteW(0, verb.as_ptr(), page.as_ptr(), ptr::null(), ptr::null(), SW_SHOWNORMAL);
    });
}

/// The version at the end of a release page's address. None when there is no release yet.
fn version_in(page: &str) -> Option<&str> {
    let version = page.split_once("/releases/tag/v")?.1;
    numbers(version).map(|_| version)
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

fn is_newer(version: &str, than: &str) -> bool {
    matches!((numbers(version), numbers(than)), (Some(a), Some(b)) if a > b)
}

/// Where the latest release's address forwards to. None when GitHub can't be reached.
unsafe fn latest_page() -> Option<String> {
    let (host, port, secure) = SITE;
    let (agent, host, verb, path) = (wide(APP_NAME), wide(host), wide("HEAD"), wide(PATH));
    let session = Internet(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, ptr::null(), ptr::null(), 0));
    WinHttpSetTimeouts(session.0, 10_000, 10_000, 10_000, 10_000);
    let connection = Internet(WinHttpConnect(session.0, host.as_ptr(), port, 0));
    let flags = if secure { WINHTTP_FLAG_SECURE } else { 0 };
    let request = Internet(WinHttpOpenRequest(
        connection.0, verb.as_ptr(), path.as_ptr(), ptr::null(), ptr::null(), ptr::null(), flags,
    ));
    let stay = WINHTTP_DISABLE_REDIRECTS;
    WinHttpSetOption(request.0, WINHTTP_OPTION_DISABLE_FEATURE, (&stay as *const DWORD).cast(), 4);
    if WinHttpSendRequest(request.0, ptr::null(), 0, ptr::null(), 0, 0, 0) == 0
        || WinHttpReceiveResponse(request.0, ptr::null_mut()) == 0
    {
        return None;
    }
    let mut text = [0u16; 512];
    let mut size = std::mem::size_of_val(&text) as DWORD;
    if WinHttpQueryHeaders(
        request.0, WINHTTP_QUERY_LOCATION, ptr::null(), text.as_mut_ptr().cast(), &mut size, ptr::null_mut(),
    ) == 0
    {
        return None;
    }
    Some(String::from_utf16_lossy(&text[..size as usize / 2]))
}

/// A WinHTTP handle that closes itself. The calls above take a missing one and just fail.
struct Internet(HANDLE);

impl Drop for Internet {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_from_a_release_page() {
        let page = |tag: &str| format!("https://github.com/linnathoncode/pinchzoom/releases/tag/{tag}");
        assert_eq!(version_in(&page("v0.1.3")), Some("0.1.3"));
        for other in [page("nightly"), page("v1.2"), page("v1.2.3-beta"), page("v1.2.3.4"), page("v")] {
            assert_eq!(version_in(&other), None, "{other}");
        }
        assert_eq!(version_in("https://github.com/linnathoncode/pinchzoom/releases"), None);
    }

    #[test]
    fn only_a_higher_version_is_newer() {
        for (version, than) in [("0.1.4", "0.1.3"), ("0.1.10", "0.1.9"), ("1.0.0", "0.9.9")] {
            assert!(is_newer(version, than));
            assert!(!is_newer(than, version));
        }
        assert!(!is_newer("0.1.3", "0.1.3"));
    }
}
