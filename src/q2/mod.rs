/// * Imports all public (pub) functions and enums defined in question 1
use crate::q1::*;

#[derive(Debug, Clone, PartialEq)]
pub enum WeatherCondition {
    Freezing, // < 0°C
    Cold,     // 0-10°C
    Cool,     // 10-20°C
    Warm,     // 20-30°C
    Hot,      // > 30°C
}

pub fn classify_weather(temp: Temperature) -> WeatherCondition {
    // TODO: Convert to Celsius first if needed, then classify
    // An if-else chain may be easier to set up than match here
    unimplemented!()
}

pub fn calculate_average(temperatures: &[Temperature]) -> Option<Temperature> {
    // Calculate the mean temperature, return in Celsius
    // Return None if array is empty
    unimplemented!()
}

pub fn find_min_max_in_c(temperatures: &[Temperature]) -> Option<(Temperature, Temperature)> {
    // TODO: Return the min and max temperature values in Celsius
    // Start by converting all temperatures to Celsius
    // Return None if array is empty
    unimplemented!()
}

///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
