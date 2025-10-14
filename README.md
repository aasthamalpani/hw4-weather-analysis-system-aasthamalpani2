[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/0gtWTaft)
# HW4 - Weather Analysis System

**Due Date:** Wednesday, October 15th at 11:59pm.

## Overview

In this homework, you will build a weather analysis system that processes daily temperature readings, calculates statistics, and provides weather insights.  You will get to practice using types, enums, pattern matching, and control flow.

Of note, some of this will feel a little clunky, because we are avoiding more advanced Rust features that we will cover after the midterm, (such as `&`, `*`, `impl`, `vec!`).  There are a couple places where using these are a bit unavoidable, and we have left specific hints (such as using `.clone()` in `detect_heat_wave` and `detect_cold_snap`).  As usual, if you have questions, don't hesitate to ask on Piazza or come to office hours.

The parts of this problem build on one another, so you will want to complete them in order.  We also set up `use` statements in the `src/q2/mod.rs` and `src/q3/mod.rs` files to help you access functions from earlier parts of the assignment.

## Getting Started

1. Accept the assignment (you are here!)
2. Clone your repo locally - remember to use the HTTPS or SSH link corresponding to how you authenticated!

```bash
git clone <your-repo-url>
```

3. Open in VS Code (or your editor of choice) to get started

```bash
cd <repo-name>-yourname
code .
```

4. Complete or modify the functions as described in the assignment below.
You can write your own checks and tests in `main.rs`.

5. Check that your code works by running:

```bash
cargo test
```

6. When you're ready, push your changes back to GitHub:

```bash
git add .
git commit -m "Completed assignment"
git push origin main
```

Once you push to `main`, your submission is considered complete. You can push again before the deadline if you make updates.

## Part 1: Enums and Temperature Data Types

### Temperature System with Enums

Implement a temperature system using enums to handle different scales and temperature readings.  (Don't worry about the `#[derive(...)]` language here, you can just copy these as is into your module.)

These should be implemented in `src/q1/mod.rs`. Function signatures and goals are listed here - there are some more hints in the `src/q1/mod.rs` file itself.

**Enums to define:**

```rust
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
```

**Functions to implement:**

```rust
pub fn convert_temperature(temp: Temperature, target_scale: TemperatureScale) -> Temperature {
    // Convert between Celsius and Fahrenheit using match statements
    // Use the constants for boiling and freezing points for fahrenheit and celsius in your conversion
}

pub fn get_temperature_value(temp: Temperature) -> f64 {
    // Extract the numeric value from Temperature enum
}

pub fn get_temperature_scale(temp: Temperature) -> TemperatureScale {
    // Extract the scale from Temperature enum
}

pub fn is_valid_temperature(temp: Temperature) -> bool {
    // Check if temperature is above absolute zero (-273.15°C)
}

pub fn tuple_to_temperature(temp_data: &(f64, &str)) -> Result<Temperature, &'static str> {
    // Convert a tuple like (82.5, "F") or (25.0, "C") into a Temperature enum
    // Return an error if the scale string is invalid
    // Accept "C", "F", "Celsius", "Fahrenheit" (CASE INSENSITIVE - accept anything)
}

pub fn import_a_week_of_temperatures(temp_data: &[(f64, &str)]) -> Result<[Temperature; 7], &'static str> {
    // Convert an array of tuples into a array of Temperature enums
    // Use a loop to process each tuple
    // If the input has more or less than 7 tuples, return an error
}
```

**Important:** Your functions should handle edge cases gracefully:

- Empty arrays should return `None` or appropriate defaults
- Single-element arrays should work correctly
- Invalid temperatures should be detected properly

## Part 2: Temperature Analysis Functions

These should be implemented in `src/q2/mod.rs`.  Since this builds on part 1 you will want to use functions from the q1 module (hint: `use crate::q1;`).
**Enums to define:**

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum WeatherCondition {
    Freezing,      // < 0°C
    Cold,          // 0-10°C
    Cool,          // 10-20°C
    Warm,          // 20-30°C
    Hot,           // > 30°C
}
```

**Functions to implement:**

```rust
pub fn classify_weather(temp: Temperature) -> WeatherCondition {
    // Convert to Celsius first if needed, then classify using match
}

pub fn calculate_average(temperatures: &[Temperature]) -> Option<Temperature> {
    // Calculate the mean temperature, return in Celsius
    // Return None if array is empty
}

pub fn find_min_max_in_c(temperatures: &[Temperature]) -> Option<(Temperature, Temperature)> {
    // Start by converting all temperatures to Celsius
    // Then return the min and max temperature values in Celsius
    // Return None if array is empty
}


## Part 3: Analyzing trends

These should be implemented in `src/q3/mod.rs`.

**Functions to implement:**

```rust
pub fn detect_heat_wave(temperatures: &[Temperature]) -> bool {
    // Return true if 3+ consecutive days classified as Hot
    // Hint- Use pattern matching on WeatherCondition
}

pub fn detect_cold_snap(temperatures: &[Temperature]) -> bool {
    // Return true if 3+ consecutive days classified as Freezing
}

pub fn analyze_trend(temperatures: &[Temperature]) -> &'static str {
    // Compare first half vs second half average (convert to Celsius for comparison)
    // Return "Rising" if second half > first half + 1.0°C
    // Return "Falling" if second half < first half - 1.0°C  
    // Return "Stable" otherwise

    // If there are an odd number of temperature values in the array, 
    // exclude the middle value from both halves 
    // (eg if the values are [10, 12, 15, 16, 18] the first half average 
    // should be 11 and the second half should be 17)
}
```

## Test arrays and the autograder

Your code will be tested automatically. Your function signatures are set up for you - please don't change them.  You can run the autograder tests yourself with `cargo test` as you did in HW2.  

We also recommend that you implement some of your own tests for your use as you develop your solution.  Here are some example arrays to get started:

### Example temperature arrays

```rust
// A typical summer week (should trigger heat wave detection)
let summer_week = [
    Temperature::Celsius(28.5),
    Temperature::Fahrenheit(89.6),
    Temperature::Celsius(35.7),
    Temperature::Celsius(33.2),
    Temperature::Fahrenheit(98.2),
    Temperature::Celsius(31.4),
    Temperature::Fahrenheit(85.8),
];

// A winter week with cold snap
let winter_week = [
    Temperature::Celsius(-5.2),
    Temperature::Fahrenheit(25.2),
    Temperature::Celsius(-1.5),
    Temperature::Fahrenheit(18.9),
    Temperature::Celsius(-4.6),
    Temperature::Celsius(-2.1),
    Temperature::Fahrenheit(28.4),
];

// A mild spring week (good for testing averages and trends)
let spring_week = [
    Temperature::Celsius(15.3),
    Temperature::Fahrenheit(64.4),
    Temperature::Celsius(22.1),
    Temperature::Fahrenheit(73.4),
    Temperature::Celsius(25.6),
    Temperature::Fahrenheit(80.6),
    Temperature::Celsius(29.8),
];

// Mixed tuple data for testing import function
let temp_data = [
    (75.2, "F"),
    (20.5, "C"),
    (68.0, "F"),
    (25.0, "C"),
    (30.5, "C"),
    (85.1, "F"),
    (22.0, "C"),
];
```

### Autograder tests

See the table at the bottom of this readme for complete details.  These points simply summarize the key areas being tested.

Part 1:

- Converting from C to F, F to C
- "Converting" from C to C and F to F (should just return what went in!)
- `is_valid_temperature` correctly flags values above or below absolute 0
- `tuple_to_temperature` correctly converts tuples like (32.0, "F") and (0.0, "C")
- `import_a_week_of_temperatures` processes arrays of tuples and skips invalid entries
- Tests ensuring proper behavior on empty inputs and arrays with one element

Part 2:

- Correct mapping of temperatures (C and F) to weather conditions
- Correct average results (including input arrays that mix C and F)
- Correct mins, maxes, and counts

Part 3:

- Correct detection (both true and false) on weeks with/without heat waves and cold snaps
- Correct detection of temperature trends, with odd and even-length inputs

---

## Grading Criteria

### Code Quality

- Use appropriate types (const vs let, signed vs unsigned integers)
- Include meaningful comments
- Make principled choices between for, while, `loop` loops
- For this assignment, avoid running `cargo clippy` - it may suggest changes that are too advanced for this stage of the course

### Git Requirements

- Create branches: `part1-conversion`, `part2-analysis`, `part3-trends`
- Each branch should have meaningful commits showing incremental progress
- Merge branches back to `main` when complete
- Final `main` branch should have a clean, working solution

### Documentation

- Update README.md with usage instructions
- Add doc strings (`///` or `//!`) to each of your functions stating what they do
- Include examples of function usage and expected results
- Explain your design choices

### Tips

- Start with the temperature conversion functions - they're the foundation
- Test each function individually before integrating
- Use `cargo check` frequently and pay attention to warnings
- Remember that conditional expressions must return the same type in both branches

## Autograder Test Cases

| Name                                          | Points | Description                                                                           |
|-----------------------------------------------|--------|---------------------------------------------------------------------------------------|
| `convert_temperature_celsius_to_fahrenheit`   | 1      | Converts Celsius to Fahrenheit correctly                                              |
| `convert_temperature_fahrenheit_to_celsius`   | 1      | Converts Fahrenheit to Celsius correctly                                              |
| `get_temperature_value_basic_case`            | 1      | Extracts the numeric value from a Celsius temperature                                 |
| `get_temperature_value_fahrenheit_case`       | 1      | Extracts the numeric value from a Fahrenheit temperature                              |
| `get_temperature_scale_celsius_case`          | 1      | Extracts the scale from a Celsius temperature                                         |
| `get_temperature_scale_fahrenheit_case`       | 1      | Extracts the scale from a Fahrenheit temperature                                      |
| `is_valid_temperature_above_absolute_zero`    | 1      | Checks if a temperature above absolute zero is valid                                  |
| `is_valid_temperature_below_absolute_zero`    | 1      | Checks if a temperature below absolute zero is invalid                                |
| `tuple_to_temperature_valid_celsius`          | 2      | Converts valid tuples into Temperature enums                                          |
| `tuple_to_temperature_invalid_scale`          | 1      | Returns an error for invalid temperature scales                                       |
| `import_a_week_of_temperatures_valid_input`   | 2      | Converts a valid array of tuples into an array of Temperature enums                   |
| `import_a_week_of_temperatures_invalid_input` | 1      | Returns an error for invalid input scales in the array                                |
| `classify_weather_all_conditions_celsius`     | 1      | Weather classification works for all conditions celsius                               |
| `classify_weather_all_conditions_fahrenheit`  | 1      | Weather classification works for all conditions fahrenheit                            |
| `calculate_average_all_conditions`            | 1      | Calculate average function works in the basic case                                    |
| `calculate_average_empty_array`               | 1      | `calculate_average` returns None when passed an empty array                           |
| `find_min_max_in_c_all_conditions`            | 1      | `find_min_max_in_c` find min and max temperatures in Celsius                          |
| `find_min_max_in_c_fahrenheit_inputs`         | 1      | `find_min_max_in_c` works with Fahrenheit inputs and outputs in Celsius.              |
| `find_min_max_in_c_empty_array`               | 1      | `find_min_max_c` returns None on empty array                                          |
| `detect_heat_wave_true_case`                  | 1      | `detect_heat_wave` returns true for 3+ consecutive hot days                           |
| `detect_heat_wave_false_case`                 | 1      | `detect_heat_wave` returns false when there are no 3+ consecutive hot days            |
| `detect_cold_snap_true_case`                  | 1      | `detect_cold_snap` returns true for 3+ consecutive freezing days                      |
| `detect_cold_snap_false_case`                 | 1      | `detect_cold_snap` returns false when there are no 3+ consecutive freezing days       |
| `analyze_trend_rising`                        | 1      | `analyze_trend` returns "Rising" when the second half average is significantly higher |
| `analyze_trend_falling`                       | 1      | `analyze_trend` returns "Falling" when the second half average is significantly lower |
| `analyze_trend_stable`                        | 1      | `analyze_trend` returns "Stable" when the averages are close                          |
| `analyze_trend_odd_length`                    | 1      | `analyze_trend` handles odd-length arrays by excluding the middle value               |
| `COMMIT_COUNT_1`                              | 1      | Ensures at least 5 commits.                                                           |
| `COMMIT_COUNT_2`                              | 1      | Ensures at least 10 commits.                                                          |
| `COMMIT_COUNT_3`                              | 1      | Ensures at least 15 commits.                                                          |
| `COMMIT_COUNT_4`                              | 1      | Ensures at least 20 commits.                                                          |
