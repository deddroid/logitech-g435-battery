//! "Informazioni" submenu: name, version and project links, shared by both trays.

pub const TITLE: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
pub const NEW_ISSUE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new");

/// Opens `url` in the default browser; failures are reported on stderr like
/// the other menu actions.
#[cfg(target_os = "linux")]
pub fn open_url(url: &'static str) {
    // xdg-open can wait for the browser to exit: run it off the menu thread,
    // which also reaps the child.
    std::thread::spawn(
        move || match std::process::Command::new("xdg-open").arg(url).status() {
            Ok(status) if status.success() => {}
            Ok(status) => eprintln!("g435-tray: apertura di {url}: xdg-open {status}"),
            Err(e) => eprintln!("g435-tray: apertura di {url}: xdg-open: {e}"),
        },
    );
}

/// Opens `url` in the default browser; failures are reported on stderr like
/// the other menu actions.
#[cfg(windows)]
pub fn open_url(url: &'static str) {
    use std::ptr;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() };
    let (verb, file) = (wide("open"), wide(url));
    // SAFETY: both strings are NUL-terminated and outlive the call; the other
    // pointers may be null.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Values up to 32 are error codes (documented ShellExecuteW contract).
    if result as usize <= 32 {
        eprintln!(
            "g435-tray: apertura di {url}: ShellExecuteW errore {}",
            result as usize
        );
    }
}
