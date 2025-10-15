use crate::q1::{Temperature, TemperatureScale, convert_temperature};
use crate::q2::{classify_weather, WeatherCondition};


pub fn detect_heat_wave(temperatures: &[Temperature]) -> bool {
    let mut count = 0;
    for t in temperatures {
        if classify_weather(t.clone()) == WeatherCondition::Hot {
            count += 1;
            if count >= 3 {
                return true;
            }
        } else {
            count = 0;
        }
    }
    false
}



pub fn detect_cold_snap(temperatures: &[Temperature]) -> bool {
    let mut count = 0;
    for t in temperatures {
        if classify_weather(t.clone()) == WeatherCondition::Freezing {
            count += 1;
            if count >= 3 {
                return true;
            }
        } else {
            count = 0;
        }
    }
    false
}



pub fn analyze_trend(temperatures: &[Temperature]) -> &'static str {
    let len = temperatures.len();
    if len < 2 {
        return "Stable";
    }

    let (first_half, second_half) = if len % 2 == 0 {
        temperatures.split_at(len / 2)
    } else {
        let mid = len / 2;
        (&temperatures[..mid], &temperatures[mid+1..])
    };

    let avg = |temps: &[Temperature]| {
        let sum: f64 = temps.iter().map(|t| {
            match convert_temperature(t.clone(), TemperatureScale::Celsius) {
                Temperature::Celsius(v) => v,
                _ => 0.0,
            }
        }).sum();
        sum / temps.len() as f64
    };

    let first_avg = avg(first_half);
    let second_avg = avg(second_half);

    if second_avg > first_avg + 1.0 {
        "Rising"
    } else if second_avg < first_avg - 1.0 {
        "Falling"
    } else {
        "Stable"
    }
}



///! Test MODULE DO NOT TOUCH
#[cfg(test)]
pub mod tests;
