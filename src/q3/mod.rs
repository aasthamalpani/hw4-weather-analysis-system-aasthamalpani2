use crate::q1::*;
use crate::q2::*;

pub fn detect_heat_wave(temperatures: &[Temperature]) -> bool {
    // TODO: Return true if 3+ consecutive days classified as Hot
    // Hint- Use pattern matching on WeatherCondition
    // Hint - for this and the next function, you probably want to "clone" the
    // temperatures as you loop over them to avoid compiler errors
    // we will understand this more after the midterm!
    // For example, your loop might start like:
    //
    // for temp in temperatures {
    //    let temp_clone = temp.clone();
    //    (... doing something with temp_clone ...)
    unimplemented!()
}

pub fn detect_cold_snap(temperatures: &[Temperature]) -> bool {
    // TODO: Return true if 3+ consecutive days classified as Freezing
    unimplemented!()
}

pub fn analyze_trend(temperatures: &[Temperature]) -> &'static str {
    // TODO: Compare first half vs second half average (convert to Celsius for comparison)
    // Return "Rising" if second half > first half + 1.0°C
    // Return "Falling" if second half < first half - 1.0°C
    // Return "Stable" otherwise

    // If there are an odd number of temperature values in the array,
    // exclude the middle value from both halves
    // (eg if the values are [10, 12, 15, 16, 18] the first half average
    // should be 11 and the second half should be 17)
    unimplemented!()
}

///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
