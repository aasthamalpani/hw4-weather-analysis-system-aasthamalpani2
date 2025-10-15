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
    let (value, scale_str) = temp_data;
    let scale = scale_str.to_lowercase();

    if ["c", "celsius"].contains(&scale.as_str()) {
        Ok(Temperature::Celsius(*value))
    } else if ["f", "fahrenheit"].contains(&scale.as_str()) {
        Ok(Temperature::Fahrenheit(*value))
    } else {
        Err("Invalid temperature scale")
    }
}


pub fn import_a_week_of_temperatures(temp_data: &[(f64, &str)]) -> Result<[Temperature; 7], &'static str> {
    if temp_data.len() != 7 {
        return Err("Expected exactly 7 temperature readings");
    }

    let mut result: [Temperature; 7] = [
        Temperature::Celsius(0.0),
        Temperature::Celsius(0.0),
        Temperature::Celsius(0.0),
        Temperature::Celsius(0.0),
        Temperature::Celsius(0.0),
        Temperature::Celsius(0.0),
        Temperature::Celsius(0.0),
    ];

    for (i, temp_tuple) in temp_data.iter().enumerate() {
        match tuple_to_temperature(temp_tuple) {
            Ok(t) => result[i] = t,
            Err(_) => return Err("Invalid temperature data in input"),
        }
    }

    Ok(result)
}


///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
