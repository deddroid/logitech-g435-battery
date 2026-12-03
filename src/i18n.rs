//! Tray language. Italian was the only UI; English is the other choice.
//! A saved choice in the config directory wins. Otherwise Italian is used when
//! the locale language is Italian, and English for every other locale. With no
//! locale at all, Italian stays the default.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::{env, fs};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    It = 0,
    En = 1,
}

impl Lang {
    fn code(self) -> &'static str {
        match self {
            Lang::It => "it",
            Lang::En => "en",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        match code {
            "it" => Some(Lang::It),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(Lang::It as u8);

pub fn init() {
    LANG.store(
        stored().unwrap_or_else(from_locale) as u8,
        Ordering::Relaxed,
    );
}

pub fn get() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        x if x == Lang::En as u8 => Lang::En,
        _ => Lang::It,
    }
}

pub fn set(lang: Lang) {
    LANG.store(lang as u8, Ordering::Relaxed);
    if let Err(e) = save(lang) {
        eprintln!("g435-tray: {}: {e}", config_error());
    }
    // Refresh the autostart entry's comment in the language just chosen.
    crate::autostart::sync_comment();
}

/// Failure shown in the tray. Kept separate from [`crate::device::Error`] so
/// the text can be formatted again after a language change.
#[derive(Clone, Debug)]
pub enum Fault {
    NotFound,
    HeadsetOff,
    NoReply,
    Hid(String),
}

impl Fault {
    pub fn message(&self) -> String {
        match self {
            Fault::NotFound => dongle_not_found().to_string(),
            Fault::HeadsetOff => headset_off().to_string(),
            Fault::NoReply => no_reply().to_string(),
            Fault::Hid(detail) => format!("{}: {detail}", hid_error()),
        }
    }
}

impl From<&crate::device::Error> for Fault {
    fn from(e: &crate::device::Error) -> Self {
        match e {
            crate::device::Error::NotFound => Fault::NotFound,
            crate::device::Error::HeadsetOff => Fault::HeadsetOff,
            crate::device::Error::NoReply => Fault::NoReply,
            crate::device::Error::Hid(err) => Fault::Hid(err.to_string()),
        }
    }
}

pub fn reading() -> &'static str {
    match get() {
        Lang::It => "G435: lettura in corso…",
        Lang::En => "G435: reading…",
    }
}

pub fn battery(percent: u8, millivolts: u16) -> String {
    format!("G435: {percent}% ({millivolts} mV)")
}

pub fn headset_buttons() -> &'static str {
    match get() {
        Lang::It => "Comandi della cuffia",
        Lang::En => "Headset buttons",
    }
}

pub fn refresh_now() -> &'static str {
    match get() {
        Lang::It => "Aggiorna ora",
        Lang::En => "Refresh now",
    }
}

pub fn start_at_login() -> &'static str {
    match get() {
        Lang::It => "Avvio automatico",
        Lang::En => "Start at login",
    }
}

pub fn language() -> &'static str {
    match get() {
        Lang::It => "Lingua",
        Lang::En => "Language",
    }
}

/// Language names stay in their own language, so either one is recognizable
/// while the rest of the menu is in the other.
pub fn italian() -> &'static str {
    "Italiano"
}

pub fn english() -> &'static str {
    "English"
}

pub fn quit() -> &'static str {
    match get() {
        Lang::It => "Esci",
        Lang::En => "Quit",
    }
}

pub fn autostart_comment() -> &'static str {
    match get() {
        Lang::It => "Batteria Logitech G435",
        Lang::En => "Logitech G435 battery",
    }
}

pub fn autostart_failed() -> &'static str {
    match get() {
        Lang::It => "avvio automatico",
        Lang::En => "start at login",
    }
}

pub fn tray_failed() -> &'static str {
    match get() {
        Lang::It => "impossibile creare l'icona nella tray",
        Lang::En => "could not create the tray icon",
    }
}

pub fn home_unset() -> &'static str {
    match get() {
        Lang::It => "HOME non impostata",
        Lang::En => "HOME is not set",
    }
}

pub fn audio_deferred() -> &'static str {
    match get() {
        Lang::It => "audio in uso, lettura rimandata",
        Lang::En => "audio in use, read postponed",
    }
}

pub fn interval_invalid() -> &'static str {
    match get() {
        Lang::It => "--interval richiede un numero di minuti > 0",
        Lang::En => "--interval needs a number of minutes > 0",
    }
}

pub fn unknown_option(option: &str) -> String {
    match get() {
        Lang::It => format!("opzione sconosciuta: {option}"),
        Lang::En => format!("unknown option: {option}"),
    }
}

pub fn config_error() -> &'static str {
    match get() {
        Lang::It => "impossibile salvare la lingua",
        Lang::En => "could not save the language",
    }
}

pub fn dongle_not_found() -> &'static str {
    match get() {
        Lang::It => "dongle non trovato",
        Lang::En => "dongle not found",
    }
}

pub fn headset_off() -> &'static str {
    match get() {
        Lang::It => "cuffia spenta o non collegata",
        Lang::En => "headset off or not connected",
    }
}

pub fn no_reply() -> &'static str {
    match get() {
        Lang::It => "nessuna risposta dalla cuffia",
        Lang::En => "no reply from the headset",
    }
}

pub fn hid_error() -> &'static str {
    match get() {
        Lang::It => "errore HID",
        Lang::En => "HID error",
    }
}

pub fn usage() -> &'static str {
    match get() {
        Lang::It => USAGE_IT,
        Lang::En => USAGE_EN,
    }
}

/// `(what it does, how to press it)` from the G435 quick start guide.
pub fn button_combos() -> [(&'static str, &'static str); 9] {
    match get() {
        Lang::It => [
            ("Mute microfono", "Mute, pressione breve"),
            (
                "Sidetone (senti la tua voce) on/off",
                "Mute, doppia pressione",
            ),
            ("Livello sidetone", "Mute + Volume +/−"),
            ("Volume max 100 dB", "tieni Mute + Volume + per 3 s"),
            ("Volume max 85 dB", "tieni Mute + Volume − per 3 s"),
            ("Batteria sul LED", "Power, pressione breve"),
            ("LIGHTSPEED ↔ Bluetooth", "tieni Mute per 3 s"),
            ("Abbinamento Bluetooth", "tieni Power + Mute per 3 s"),
            ("Accendi / spegni", "tieni Power 1,5 s / 3 s"),
        ],
        Lang::En => [
            ("Microphone mute", "Mute, short press"),
            (
                "Sidetone (hear your own voice) on/off",
                "Mute, double press",
            ),
            ("Sidetone level", "Mute + Volume +/−"),
            ("Max volume 100 dB", "hold Mute + Volume + for 3 s"),
            ("Max volume 85 dB", "hold Mute + Volume − for 3 s"),
            ("Battery on the LED", "Power, short press"),
            ("LIGHTSPEED ↔ Bluetooth", "hold Mute for 3 s"),
            ("Bluetooth pairing", "hold Power + Mute for 3 s"),
            ("Power on / off", "hold Power for 1.5 s / 3 s"),
        ],
    }
}

const USAGE_IT: &str = "\
g435-tray: icona nella tray con la batteria della Logitech G435 (LIGHTSPEED)

Uso: g435-tray [opzioni]
  --once            legge la batteria una volta, la stampa ed esce
  --interval <min>  minuti tra una lettura e l'altra (default 15)
  -h, --help        mostra questo aiuto

Le letture automatiche aspettano che la cuffia non stia riproducendo audio
(al massimo 30 minuti), perché ogni lettura ferma audio e microfono per circa 0,6 secondi.

Variabile G435_DEBUG=1 per stampare il traffico HID su stderr.";

const USAGE_EN: &str = "\
g435-tray: tray icon with the Logitech G435 battery (LIGHTSPEED)

Usage: g435-tray [options]
  --once            read the battery once, print it and exit
  --interval <min>  minutes between reads (default 15)
  -h, --help        show this help

Automatic reads wait until the headset is not playing audio
(at most 30 minutes), because each read stops audio and the microphone
for about 0.6 seconds.

Set G435_DEBUG=1 to print HID traffic on stderr.";

fn config_file() -> Option<PathBuf> {
    if let Some(config) = env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(config).join("g435-tray").join("language"));
    }
    if let Some(home) = env::var_os("HOME") {
        return Some(
            PathBuf::from(home)
                .join(".config")
                .join("g435-tray")
                .join("language"),
        );
    }
    env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("g435-tray").join("language"))
}

fn stored() -> Option<Lang> {
    let text = fs::read_to_string(config_file()?).ok()?;
    Lang::from_code(text.trim())
}

fn save(lang: Lang) -> io::Result<()> {
    let path = config_file().ok_or_else(|| io::Error::other(home_unset()))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, format!("{}\n", lang.code()))
}

fn from_locale() -> Lang {
    for var in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        let Ok(value) = env::var(var) else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() || value == "C" || value == "POSIX" {
            continue;
        }
        return lang_from_locale_tag(value);
    }
    Lang::It
}

fn lang_from_locale_tag(tag: &str) -> Lang {
    let primary = tag.split([':', '.', '@']).next().unwrap_or(tag);
    if primary.len() >= 2 && primary[..2].eq_ignore_ascii_case("it") {
        Lang::It
    } else {
        Lang::En
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_tag_picks_italian_only_for_it() {
        assert_eq!(lang_from_locale_tag("it_IT.UTF-8"), Lang::It);
        assert_eq!(lang_from_locale_tag("it"), Lang::It);
        assert_eq!(lang_from_locale_tag("en_US.UTF-8"), Lang::En);
        assert_eq!(lang_from_locale_tag("en_US:it"), Lang::En);
        assert_eq!(lang_from_locale_tag("el_GR.UTF-8"), Lang::En);
    }

    #[test]
    fn language_codes_round_trip() {
        assert_eq!(Lang::from_code(Lang::En.code()), Some(Lang::En));
        assert_eq!(Lang::from_code(Lang::It.code()), Some(Lang::It));
        assert_eq!(Lang::from_code("fr"), None);
    }
}
