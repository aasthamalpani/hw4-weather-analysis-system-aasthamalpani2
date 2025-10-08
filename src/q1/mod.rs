// * Given Enum Outlines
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

// TODO: Implement the following functions using the above enums and constants

pub fn convert_temperature(temp: Temperature, target_scale: TemperatureScale) -> Temperature {
    // TODO: Convert between Celsius and Fahrenheit using match statements
    // Remember to onsider all combinations of input scale and target scale
    unimplemented!()
}

pub fn get_temperature_value(temp: Temperature) -> f64 {
    // TODO Extract the numeric value from Temperature enum
    unimplemented!()
}

pub fn get_temperature_scale(temp: Temperature) -> TemperatureScale {
    // TODO: Extract the scale from Temperature enum
    unimplemented!()
}

pub fn is_valid_temperature(temp: Temperature) -> bool {
    // TODO: Check if temperature is above absolute zero
    unimplemented!()
}

pub fn tuple_to_temperature(temp_data: &(f64, &str)) -> Result<Temperature, &'static str> {
    // TODO: Convert a tuple like (82.5, "F") or (25.0, "C") into a Temperature enum
    // Return an error if the scale string is invalid
    // Accept "C", "F", "Celsius", "Fahrenheit" (CASE INSENSITIVE - accept anything)
    // Hint: Use str::to_lowercase() method to convert a &str to lowercase
    // Hint: You can extract the first element of the tuple with temp_data.0
    // but you'll want to extract the second element with &temp_data.1
    // eg. let scale_str = &temp_data.1;
    unimplemented!()
}

pub fn import_a_week_of_temperatures(
    temp_data: &[(f64, &str)],
) -> Result<[Temperature; 7], &'static str> {
    // TODO: Convert an array of 7 tuples into a array of 7 Temperature enums
    // Use a loop to process each tuple
    // If the input has more or less than 7 tuples, OR if the input has one invalid scale string
    // return an Err() value

    // Hint: Create an empty array of 7 Temperatures and before looping and overwriting them

    unimplemented!()
}

///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
