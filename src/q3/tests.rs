use super::*;

/// `detect_heat_wave` returns true for 3+ consecutive hot days
#[test]
fn detect_heat_wave_true_case() {
    let temps = [
        Temperature::Celsius(35.0), // Hot
        Temperature::Celsius(36.0), // Hot
        Temperature::Celsius(37.0), // Hot
        Temperature::Celsius(25.0), // Warm
    ];
    assert!(detect_heat_wave(&temps));
}

/// `detect_heat_wave` returns false when there are no 3+ consecutive hot days
#[test]
fn detect_heat_wave_false_case() {
    let temps = [
        Temperature::Celsius(35.0), // Hot
        Temperature::Celsius(25.0), // Warm
        Temperature::Celsius(37.0), // Hot
        Temperature::Celsius(25.0), // Warm
    ];
    assert!(!detect_heat_wave(&temps));
}

/// `detect_cold_snap` returns true for 3+ consecutive freezing days
#[test]
fn detect_cold_snap_true_case() {
    let temps = [
        Temperature::Celsius(-5.0), // Freezing
        Temperature::Celsius(-6.0), // Freezing
        Temperature::Celsius(-7.0), // Freezing
        Temperature::Celsius(5.0),  // Cold
    ];
    assert!(detect_cold_snap(&temps));
}

/// `detect_cold_snap` returns false when there are no 3+ consecutive freezing days
#[test]
fn detect_cold_snap_false_case() {
    let temps = [
        Temperature::Celsius(-5.0), // Freezing
        Temperature::Celsius(5.0),  // Cold
        Temperature::Celsius(-7.0), // Freezing
        Temperature::Celsius(5.0),  // Cold
    ];
    assert!(!detect_cold_snap(&temps));
}

/// `analyze_trend` returns "Rising" when the second half average is significantly higher
#[test]
fn analyze_trend_rising() {
    let temps = [
        Temperature::Celsius(10.0),
        Temperature::Celsius(12.0),
        Temperature::Celsius(15.0),
        Temperature::Celsius(20.0),
        Temperature::Celsius(25.0),
    ];
    assert_eq!(analyze_trend(&temps), "Rising");
}

/// `analyze_trend` returns "Falling" when the second half average is significantly lower
#[test]
fn analyze_trend_falling() {
    let temps = [
        Temperature::Celsius(25.0),
        Temperature::Celsius(20.0),
        Temperature::Celsius(15.0),
        Temperature::Celsius(12.0),
        Temperature::Celsius(10.0),
    ];
    assert_eq!(analyze_trend(&temps), "Falling");
}

/// `analyze_trend` returns "Stable" when the averages are close
#[test]
fn analyze_trend_stable() {
    let temps = [
        Temperature::Celsius(15.0),
        Temperature::Celsius(16.0),
        Temperature::Celsius(17.0),
        Temperature::Celsius(16.0),
        Temperature::Celsius(15.0),
    ];
    assert_eq!(analyze_trend(&temps), "Stable");
}

/// `analyze_trend` handles odd-length arrays by excluding the middle value
#[test]
fn analyze_trend_odd_length() {
    let temps = [
        Temperature::Celsius(10.0),
        Temperature::Celsius(12.0),
        Temperature::Celsius(15.0), // Middle value (excluded)
        Temperature::Celsius(20.0),
        Temperature::Celsius(25.0),
    ];
    assert_eq!(analyze_trend(&temps), "Rising");
}
