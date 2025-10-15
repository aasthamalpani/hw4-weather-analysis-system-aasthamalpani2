use crate::q1::*;

#[derive(Debug, Clone, PartialEq)]
pub enum WeatherCondition {
    Freezing,
    Cold,
    Cool,
    Warm,
    Hot,
}



use crate::q1::{Temperature, convert_temperature, TemperatureScale};

pub fn classify_weather(temp: Temperature) -> WeatherCondition {
    let temp_c = convert_temperature(temp, TemperatureScale::Celsius);
    match temp_c {
        Temperature::Celsius(v) if v < 0.0 => WeatherCondition::Freezing,
        Temperature::Celsius(v) if v < 10.0 => WeatherCondition::Cold,
        Temperature::Celsius(v) if v < 20.0 => WeatherCondition::Cool,
        Temperature::Celsius(v) if v < 30.0 => WeatherCondition::Warm,
        _ => WeatherCondition::Hot,
    }
}



pub fn calculate_average(temperatures: &[Temperature]) -> Option<Temperature> {
    if temperatures.is_empty() {
        return None;
    }

    let sum: f64 = temperatures
        .iter()
        .map(|t| match convert_temperature(t.clone(), TemperatureScale::Celsius) {
            Temperature::Celsius(c) => c,
            _ => 0.0,
        })
        .sum();

    let avg = sum / temperatures.len() as f64;
    Some(Temperature::Celsius(avg))
}

pub fn find_min_max_in_c(temperatures: &[Temperature]) -> Option<(Temperature, Temperature)> {
    if temperatures.is_empty() {
        return None;
    }

    let temps_c: Vec<f64> = temperatures
        .iter()
        .map(|t| match convert_temperature(t.clone(), TemperatureScale::Celsius) {
            Temperature::Celsius(c) => c,
            _ => 0.0,
        })
        .collect();

    let min = temps_c.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = temps_c.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    Some((Temperature::Celsius(min), Temperature::Celsius(max)))
}


///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
