#[derive(Debug, Clone, PartialEq)]
pub enum TemperatureScale {
    Celsius,
    Fahrenheit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
}
pub fn get_temperature_value(temp: Temperature) -> f64 {
    match temp {
        Temperature::Celsius(val) => val,
        Temperature::Fahrenheit(val) => val,
    }
}
pub fn get_temperature_scale(temp: Temperature) -> TemperatureScale {
    match temp {
        Temperature::Celsius(_) => TemperatureScale::Celsius,
        Temperature::Fahrenheit(_) => TemperatureScale::Fahrenheit,
    }
}
pub fn is_valid_temperature(temp: Temperature) -> bool {
    let value = match temp {
        Temperature::Celsius(v) => v,
        Temperature::Fahrenheit(v) => (v - 32.0) * 5.0 / 9.0,
    };
    value > -273.15
}
pub fn convert_temperature(temp: Temperature, target_scale: TemperatureScale) -> Temperature {
    match (temp, target_scale) {
        (Temperature::Celsius(v), TemperatureScale::Fahrenheit) => Temperature::Fahrenheit(v * 9.0 / 5.0 + 32.0),
        (Temperature::Fahrenheit(v), TemperatureScale::Celsius) => Temperature::Celsius((v - 32.0) * 5.0 / 9.0),
        (t, _) => t,
    }
}
pub fn tuple_to_temperature(temp_data: &(f64, &str)) -> Result<Temperature, &'static str> {
    let &(value, scale_str) = temp_data;
    match scale_str.to_lowercase().as_str() {
        "c" | "celsius" => Ok(Temperature::Celsius(value)),
        "f" | "fahrenheit" => Ok(Temperature::Fahrenheit(value)),
        _ => Err("Invalid temperature scale"),
    }
}



///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
