use super::*;

/// Converts Celsius to Fahrenheit correctly
#[test]
fn convert_temperature_celsius_to_fahrenheit() {
    assert_eq!(
        convert_temperature(Temperature::Celsius(0.0), TemperatureScale::Fahrenheit),
        Temperature::Fahrenheit(32.0)
    );
}

/// Converts Fahrenheit to Celsius correctly
#[test]
fn convert_temperature_fahrenheit_to_celsius() {
    assert_eq!(
        convert_temperature(Temperature::Fahrenheit(32.0), TemperatureScale::Celsius),
        Temperature::Celsius(0.0)
    );
}

/// Extracts the numeric value from a Celsius temperature
#[test]
fn get_temperature_value_basic_case() {
    assert_eq!(get_temperature_value(Temperature::Celsius(25.0)), 25.0);
}

/// Extracts the numeric value from a Fahrenheit temperature
#[test]
fn get_temperature_value_fahrenheit_case() {
    assert_eq!(get_temperature_value(Temperature::Fahrenheit(77.0)), 77.0);
}

/// Extracts the scale from a Celsius temperature
#[test]
fn get_temperature_scale_celsius_case() {
    assert_eq!(
        get_temperature_scale(Temperature::Celsius(25.0)),
        TemperatureScale::Celsius
    );
}

/// Extracts the scale from a Fahrenheit temperature
#[test]
fn get_temperature_scale_fahrenheit_case() {
    assert_eq!(
        get_temperature_scale(Temperature::Fahrenheit(77.0)),
        TemperatureScale::Fahrenheit
    );
}

/// Checks if a temperature above absolute zero is valid
#[test]
fn is_valid_temperature_above_absolute_zero() {
    assert!(is_valid_temperature(Temperature::Celsius(0.0)));
}

/// Checks if a temperature below absolute zero is invalid
#[test]
fn is_valid_temperature_below_absolute_zero() {
    assert!(!is_valid_temperature(Temperature::Celsius(-300.0)));
}

/// Converts valid tuples into Temperature enums
#[test]
fn tuple_to_temperature_valid_celsius() {
    assert_eq!(
        tuple_to_temperature(&(25.0, "C")),
        Ok(Temperature::Celsius(25.0))
    );
    assert_eq!(
        tuple_to_temperature(&(25.0, "c")),
        Ok(Temperature::Celsius(25.0))
    );
    assert_eq!(
        tuple_to_temperature(&(25.0, "Celsius")),
        Ok(Temperature::Celsius(25.0))
    );
    assert_eq!(
        tuple_to_temperature(&(25.0, "celsius")),
        Ok(Temperature::Celsius(25.0))
    );
    assert_eq!(
        tuple_to_temperature(&(32.0, "faHrenheit")),
        Ok(Temperature::Fahrenheit(32.0))
    );
    assert_eq!(
        tuple_to_temperature(&(0.0, "F")),
        Ok(Temperature::Fahrenheit(0.0))
    )
}

/// Returns an error for invalid temperature scales
#[test]
fn tuple_to_temperature_invalid_scale() {
    assert!(matches!(tuple_to_temperature(&(25.0, "K")), Err(_)));
}

/// Converts a valid array of tuples into an array of Temperature enums
#[test]
fn import_a_week_of_temperatures_valid_input() {
    let input = [
        (0.0, "C"),
        (32.0, "F"),
        (100.0, "C"),
        (212.0, "F"),
        (25.0, "C"),
        (77.0, "F"),
        (50.0, "C"),
    ];
    let expected = [
        Temperature::Celsius(0.0),
        Temperature::Fahrenheit(32.0),
        Temperature::Celsius(100.0),
        Temperature::Fahrenheit(212.0),
        Temperature::Celsius(25.0),
        Temperature::Fahrenheit(77.0),
        Temperature::Celsius(50.0),
    ];
    assert_eq!(import_a_week_of_temperatures(&input), Ok(expected));
}

/// Returns an error for invalid input scales in the array
#[test]
fn import_a_week_of_temperatures_invalid_input() {
    let invalid_input = [
        (0.0, "C"),
        (32.0, "F"),
        (100.0, "C"),
        (212.0, "F"),
        (25.0, "C"),
        (77.0, "K"),
        (50.0, "C"),
    ];
    assert!(matches!(
        import_a_week_of_temperatures(&invalid_input),
        Err(_)
    ));
}
