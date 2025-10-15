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



///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
