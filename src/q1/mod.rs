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



///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
