#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod autostart;
mod device;
mod i18n;
mod icon;
mod protocol;
#[cfg(target_os = "linux")]
mod tray_linux;
#[cfg(windows)]
mod tray_windows;

use device::{Reader, Reading};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// While something is wrong (dongle unplugged, headset off) retry sooner.
const ERROR_RETRY: Duration = Duration::from_secs(60);
/// While audio is playing, check again for silence this often...
const BUSY_RECHECK: Duration = Duration::from_secs(30);
/// ...but read anyway once a scheduled read is this late.
const MAX_DEFER: Duration = Duration::from_secs(30 * 60);

#[derive(Clone, Debug)]
pub enum Status {
    Pending,
    Ok(Reading),
    Err(i18n::Fault),
}

impl Status {
    pub fn percent(&self) -> Option<u8> {
        match self {
            Status::Ok(r) => Some(r.percent),
            _ => None,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Status::Pending => i18n::reading().to_string(),
            Status::Ok(r) => i18n::battery(r.percent, r.millivolts),
            Status::Err(e) => format!("G435: {}", e.message()),
        }
    }
}

/// Reads the battery every `interval` (or when something arrives on
/// `refresh`) and reports each result. Scheduled reads wait until the headset
/// is silent, up to `MAX_DEFER`; manual ones happen right away.
/// Returns when `refresh` is closed.
pub fn poll_loop(refresh: Receiver<()>, interval: Duration, on_update: impl Fn(Status)) {
    let mut reader = Reader::new();
    let mut due = Instant::now();
    // The first read happens right away: games and browsers keep the stream
    // open even when silent, and the icon would otherwise stay empty.
    let mut manual = true;
    loop {
        let wait = if !manual && due.elapsed() < MAX_DEFER && audio::headset_busy() {
            device::debug(|| i18n::audio_deferred().into());
            BUSY_RECHECK
        } else {
            let status = match reader.read_battery() {
                Ok(r) => Status::Ok(r),
                Err(e) => Status::Err(i18n::Fault::from(&e)),
            };
            let wait = if matches!(status, Status::Ok(_)) {
                interval
            } else {
                ERROR_RETRY.min(interval)
            };
            on_update(status);
            due = Instant::now() + wait;
            wait
        };
        manual = match refresh.recv_timeout(wait) {
            Ok(()) => {
                while refresh.try_recv().is_ok() {}
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
    }
}

/// Headset-side functions from the G435 quick start guide. They are handled
/// inside the headset and send nothing over USB, so the tray can only list them.
pub fn combo_labels() -> impl Iterator<Item = String> {
    i18n::button_combos()
        .into_iter()
        .map(|(what, how)| format!("{what}: {how}"))
}

fn main() {
    i18n::init();
    let mut once = false;
    let mut interval = Duration::from_secs(15 * 60);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--once" => once = true,
            "--interval" => match args.next().and_then(|v| v.parse::<u64>().ok()) {
                Some(min) if min > 0 => interval = Duration::from_secs(min * 60),
                _ => fail(i18n::interval_invalid()),
            },
            "-h" | "--help" => {
                println!("{}", i18n::usage());
                return;
            }
            other => fail(&i18n::unknown_option(other)),
        }
    }

    if once {
        match Reader::new().read_battery() {
            Ok(r) => println!("{}% ({} mV)", r.percent, r.millivolts),
            Err(e) => fail(&e.to_string()),
        }
        return;
    }

    #[cfg(target_os = "linux")]
    tray_linux::run(interval);
    #[cfg(windows)]
    tray_windows::run(interval);
}

fn fail(msg: &str) -> ! {
    eprintln!("g435-tray: {msg}");
    std::process::exit(1);
}
