//! Numbers as text, short enough that the layout stays still while they change.

const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// "31.7 GB". Steps of 1024 with these labels, as Windows shows them.
pub fn bytes(amount: u64) -> String {
    let unit = unit_for(amount as f64);
    format!("{} {}", scaled(amount as f64, unit), UNITS[unit])
}

/// "11.3 of 31.7 GB": both in the unit of the total.
pub fn bytes_of(part: u64, total: u64) -> String {
    let unit = unit_for(total as f64);
    let (part, total) = (scaled(part as f64, unit), scaled(total as f64, unit));
    format!("{part} of {total} {}", UNITS[unit])
}

/// "12.4 MB/s".
pub fn rate(bytes_per_second: f64) -> String {
    format!("{}/s", bytes(bytes_per_second.round() as u64))
}

/// "325 Mbit/s". Steps of 1000, as usual for links.
pub fn link_speed(bits_per_second: u64) -> String {
    let (value, unit) = if bits_per_second >= 1_000_000_000 {
        (bits_per_second as f64 / 1e9, "Gbit/s")
    } else {
        (bits_per_second as f64 / 1e6, "Mbit/s")
    };
    // "2.5", but "1" and not "1.0"
    format!("{} {unit}", (value * 10.0).round() / 10.0)
}

/// 0.274 as "27". Without the sign: the gauge draws it as its unit.
pub fn percent(fraction: f64) -> String {
    format!("{:.0}", fraction * 100.0)
}

/// The largest unit that needs at most three digits: 1000 KB is "1.0 MB" already.
fn unit_for(amount: f64) -> usize {
    (0..UNITS.len() - 1)
        .find(|unit| (amount / 1024_f64.powi(*unit as i32)).round() < 1000.0)
        .unwrap_or(UNITS.len() - 1)
}

/// One decimal below 100, none above, so the width stays about the same.
fn scaled(amount: f64, unit: usize) -> String {
    let value = amount / 1024_f64.powi(unit as i32);
    // 99.95 would become "100.0"
    if unit == 0 || value >= 99.95 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_have_at_most_three_digits() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(999), "999 B");
        assert_eq!(bytes(1023), "1.0 KB");
        assert_eq!(bytes(1024), "1.0 KB");
        assert_eq!(bytes(99 * 1024 + 1000), "100 KB");
        assert_eq!(bytes(1000 * 1024), "1.0 MB");
        assert_eq!(bytes(34_009_276_416), "31.7 GB");
        assert_eq!(bytes(510_534_873_088), "475 GB");
        assert_eq!(bytes(4_000_787_030_016), "3.6 TB");
    }

    #[test]
    fn parts_use_the_unit_of_the_total() {
        assert_eq!(bytes_of(12_178_944_000, 34_009_276_416), "11.3 of 31.7 GB");
        assert_eq!(bytes_of(0, 5_368_709_120), "0.0 of 5.0 GB");
    }

    #[test]
    fn rates_are_bytes_per_second() {
        assert_eq!(rate(0.0), "0 B/s");
        assert_eq!(rate(12_361_791.4), "11.8 MB/s");
    }

    #[test]
    fn link_speeds_use_steps_of_1000() {
        assert_eq!(link_speed(292_500_000), "292.5 Mbit/s");
        assert_eq!(link_speed(325_000_000), "325 Mbit/s");
        assert_eq!(link_speed(1_000_000_000), "1 Gbit/s");
        assert_eq!(link_speed(2_500_000_000), "2.5 Gbit/s");
    }

    #[test]
    fn percent_has_no_decimals() {
        assert_eq!(percent(0.0), "0");
        assert_eq!(percent(0.274), "27");
        assert_eq!(percent(1.0), "100");
    }
}
