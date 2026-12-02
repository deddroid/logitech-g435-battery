//! System locale detection for `rust_i18n`.

/// Detects the system locale and switches `rust_i18n` to it, falling back to
/// the configured fallback locale ("en") when the locale isn't available.
pub fn setup_locale() {
    let detected = detect_locale();
    let available = rust_i18n::available_locales!();
    let locale = if available.iter().any(|l| l.as_ref() == detected.as_str()) {
        detected
    } else {
        String::from("en")
    };
    rust_i18n::set_locale(&locale);
}

/// Returns the two-letter language code of the current system locale.
fn detect_locale() -> String {
    #[cfg(not(windows))]
    {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Some(value) = std::env::var_os(var) {
                let value = value.to_string_lossy();
                // "it_IT.UTF-8" -> "it", "en_US.utf8" -> "en"
                if let Some(lang) = value
                    .split(['.', '@'])
                    .next()
                    .and_then(|l| l.split('_').next())
                {
                    if !lang.is_empty() {
                        return lang.to_string();
                    }
                }
            }
        }
        String::from("en")
    }

    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;

        // LOCALE_NAME_MAX_LENGTH is 85 UTF-16 code units including the NUL.
        let mut buf = [0u16; 85];
        let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            // "it-IT" -> "it", "en-US" -> "en"
            let locale = String::from_utf16_lossy(&buf[..len as usize - 1]);
            if let Some(lang) = locale.split(['-', '_']).next() {
                if !lang.is_empty() {
                    return lang.to_string();
                }
            }
        }
        String::from("en")
    }
}
