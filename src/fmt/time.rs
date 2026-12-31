//! Elapsed-time formatting.

use std::time::Duration;

/// Format a whole number of seconds as `HH:MM:SS` (or `Nd HH:MM:SS` past a day).
#[must_use]
pub fn time(seconds: u64) -> String {
    const MINUTE: u64 = 60;
    const HOUR: u64 = MINUTE * 60;
    const DAY: u64 = HOUR * 24;
    let (days, rest) = (seconds / DAY, seconds % DAY);
    let (hours, minutes, secs) = (rest / HOUR, (rest / MINUTE) % MINUTE, rest % MINUTE);
    if days > 0 {
        format!("{days}d {hours:02}:{minutes:02}:{secs:02}")
    } else {
        format!("{hours:02}:{minutes:02}:{secs:02}")
    }
}

/// Format a [`Duration`] as whole seconds via [`time`].
#[must_use]
pub fn duration(value: Duration) -> String {
    time(value.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_rolls_over_hours_and_days() {
        assert_eq!(time(0), "00:00:00");
        assert_eq!(time(59), "00:00:59");
        assert_eq!(time(3600), "01:00:00");
        assert_eq!(time(86_399), "23:59:59");
        assert_eq!(time(86_400), "1d 00:00:00");
        assert_eq!(time(95_400), "1d 02:30:00");
    }

    #[test]
    fn duration_slices_seconds() {
        assert_eq!(duration(Duration::from_millis(1500)), "00:00:01");
    }
}
