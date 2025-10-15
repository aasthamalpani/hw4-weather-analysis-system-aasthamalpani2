use crate::q1::*;

#[derive(Debug, Clone, PartialEq)]
pub enum WeatherCondition {
    Freezing,
    Cold,
    Cool,
    Warm,
    Hot,
}



pub fn classify_weather(temp: Temperature) -> WeatherCondition {
    let temp_c = match convert_temperature(temp, TemperatureScale::Celsius) {
        Temperature::Celsius(c) => c,
        _ => 0.0,
    };

    match temp_c {
        c if c < 0.0 => WeatherCondition::Freezing,
        c if c < 10.0 => WeatherCondition::Cold,
        c if c < 20.0 => WeatherCondition::Cool,
        c if c < 30.0 => WeatherCondition::Warm,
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
