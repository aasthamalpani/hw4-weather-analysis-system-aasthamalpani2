use super::*;

/// Weather classification works for all conditions celsius
#[test]
fn classify_weather_all_conditions_celsius() {
    assert_eq!(
        classify_weather(Temperature::Celsius(-5.0)),
        WeatherCondition::Freezing
    ); // < 0°C
    assert_eq!(
        classify_weather(Temperature::Celsius(5.0)),
        WeatherCondition::Cold
    ); // 0-10°C
    assert_eq!(
        classify_weather(Temperature::Celsius(15.0)),
        WeatherCondition::Cool
    ); // 10-20°C
    assert_eq!(
        classify_weather(Temperature::Celsius(25.0)),
        WeatherCondition::Warm
    ); // 20-30°C
    assert_eq!(
        classify_weather(Temperature::Celsius(35.0)),
        WeatherCondition::Hot
    ); // > 30°C
}

#[test]
/// Weather classification works for all conditions fahrenheit
fn classify_weather_all_conditions_fahrenheit() {
    assert_eq!(
        classify_weather(Temperature::Fahrenheit(20.0)),
        WeatherCondition::Freezing
    ); // < 0°C
    assert_eq!(
        classify_weather(Temperature::Fahrenheit(45.0)),
        WeatherCondition::Cold
    ); // 0-10°C
    assert_eq!(
        classify_weather(Temperature::Fahrenheit(60.0)),
        WeatherCondition::Cool
    ); // 10-20°C
    assert_eq!(
        classify_weather(Temperature::Fahrenheit(77.0)),
        WeatherCondition::Warm
    ); // 20-30°C
    assert_eq!(
        classify_weather(Temperature::Fahrenheit(95.0)),
        WeatherCondition::Hot
    ); // > 30°C
}

/// Calculate average function works in the basic case
#[test]
fn calculate_average_all_conditions() {
    let temps = [
        Temperature::Celsius(-5.0),
        Temperature::Celsius(5.0),
        Temperature::Celsius(15.0),
        Temperature::Celsius(25.0),
        Temperature::Celsius(35.0),
    ];
    assert_eq!(calculate_average(&temps), Some(Temperature::Celsius(15.0)));
}

/// `calculate_average` returns None when passed an empty array
#[test]
fn calculate_average_empty_array() {
    // Test average calculation for an empty array
    let temps: [Temperature; 0] = [];
    assert_eq!(calculate_average(&temps), None);
}

/// `find_min_max_in_c` find min and max temperatures in Celsius
#[test]
fn find_min_max_in_c_all_conditions() {
    // Test
    let temps = [
        Temperature::Celsius(-5.0),
        Temperature::Celsius(5.0),
        Temperature::Celsius(15.0),
        Temperature::Celsius(25.0),
        Temperature::Celsius(35.0),
    ];
    assert_eq!(
        find_min_max_in_c(&temps),
        Some((Temperature::Celsius(-5.0), Temperature::Celsius(35.0)))
    );
}

/// `find_min_max_in_c` works with Fahrenheit inputs and outputs in Celsius.
#[test]
fn find_min_max_in_c_fahrenheit_inputs() {
    // May have to tweak input values
    let temps = [
        Temperature::Fahrenheit(14.0), // ~ -10°C
        Temperature::Fahrenheit(32.0), // 0°C
        Temperature::Fahrenheit(59.0), // ~ 15°C
        Temperature::Fahrenheit(77.0), // ~ 25°C
        Temperature::Fahrenheit(95.0), // ~ 35°C
    ];
    assert_eq!(
        find_min_max_in_c(&temps),
        Some((Temperature::Celsius(-10.0), Temperature::Celsius(35.0)))
    );
}

/// `find_min_max_c` returns None on empty array
#[test]
fn find_min_max_in_c_empty_array() {
    let temps: [Temperature; 0] = [];
    assert_eq!(find_min_max_in_c(&temps), None);
}
