pub fn auto_download(enabled: bool, deferred: &str, version: &str) -> bool {
    enabled && deferred != version
}

pub fn due(choice: &str, last: u64, now: u64) -> bool {
    let interval = match choice {
        "manual" => return false,
        "hourly" => 3600,
        "weekly" => 604800,
        _ => 86400,
    };
    last == 0 || last > now || now - last >= interval
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_daily_and_respects_manual_checks_and_clock_changes() {
        for (choice, interval) in [
            ("", 86400),
            ("daily", 86400),
            ("weekly", 604800),
            ("hourly", 3600),
        ] {
            assert!(due(choice, 0, 10));
            assert!(!due(choice, 10, 10 + interval - 1));
            assert!(due(choice, 10, 10 + interval));
            assert!(due(choice, 100, 10));
        }
        assert!(!due("manual", 0, 1234567));
    }

    #[test]
    fn only_download_when_enabled_and_not_deferred() {
        assert!(!auto_download(false, "", "1.2.3"));
        assert!(auto_download(true, "", "1.2.3"));
        assert!(!auto_download(true, "1.2.3", "1.2.3"));
        assert!(auto_download(true, "1.2.3", "1.2.4"));
    }
}
