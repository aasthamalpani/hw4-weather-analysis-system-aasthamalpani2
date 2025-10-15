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
    let sum: f64 = temperatures.iter()
        .map(|t| match convert_temperature(t.clone(), TemperatureScale::Celsius) {
            Temperature::Celsius(v) => v,
            _ => unreachable!(),
        })
        .sum();
    Some(Temperature::Celsius(sum / temperatures.len() as f64))
}


pub fn find_min_max_in_c(temperatures: &[Temperature]) -> Option<(Temperature, Temperature)> {
    if temperatures.is_empty() {
        return None;
    }

    let mut temps_c: Vec<f64> = temperatures.iter()
        .map(|t| match convert_temperature(t.clone(), TemperatureScale::Celsius) {
            Temperature::Celsius(v) => v,
            _ => unreachable!(),
        })
        .collect();

    temps_c.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Some((
        Temperature::Celsius(temps_c[0]),
        Temperature::Celsius(temps_c[temps_c.len() - 1]),
    ))
}



///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
