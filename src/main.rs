use std::path::{Path, PathBuf};
use std::collections::HashMap;

// TODO "enable"-type should be bool or something.
// TODO Alarms... "Section 5.10 Alarms: Each channel or limit may have an associated alarm file, containing a boolean value. 1 means than an alarm condition exists, 0 means no alarm."
// TODO Intrusion Detection

struct HwmonChip {
    name: String,                   // "the only mandatory attribute"
    sysfs_path: PathBuf,
    update_interval: Option<u32>,
    vrm: Option<String>,
    voltages: HashMap<String, HwmonVoltage>,

}

impl HwmonChip {
    // TODO new
    // TODO voltages -> in_reset_history (reset inX_lowest and inX_highest for all inX).
    // TODO set_vrm, "but changing it should no more be necessary (...) but now an arbitrary number (..) Affects the way the driver calculates the CPU core ref. voltage from vid pins"
    // TODO temperatures -> temp_reset_history (reset tempX_lowest and tempX_highest for all tempX).
    // TODO currents -> curr_reset_history (reset currX_lowest and currX_highest for all currX).
}

struct HwmonVoltage {
    // Zero-indexed names, measurements in millivolts, "inX_TYPE"
    runtime_prefix: String,         // "in#"
    minimum: Option<u32>,
    critical_minimum: Option<u32>,  // "lcrit"
    maximum: Option<u32>,
    critical_maximum: Option<u32>,  // "critical max"
    input: Option<u32>,
    historical_average: Option<u32>,
    historical_lowest: Option<u32>,
    historical_highest: Option<u32>,
    label: Option<String>,           // Suggested voltage channel label (from driver)
    enable: Option<u32>     // On/Off
}

impl HwmonVoltage {
    // TODO new
    // TODO reset_history, check if sysfs file exists first.
    // TODO set_enable, check if sysfs file exists first.
    // TODO set_minimum
    // TODO set_critical_minimum
    // TODO set_maximum
    // TODO set_critical_maximum
}

struct HwmonCpuVidVoltage {
    // CPU Core reference voltage, zero-indexed, measured in millivolts.
    runtime_prefix: String,     // "cpuX_vid"
    value: u32
}

impl HwmonCpuVidVoltage {
    // TODO new
}

struct HwmonFan {
    // One-indexed, most units in RPM, others are scalar multipliers
    runtime_prefix: String,
    minimum: Option<u32>,   // RPM
    maximum: Option<u32>,   // RPM
    input: Option<u32>,     // RPM
    divisor: Option<u32>,   // Scalar, 1/2/4/8/16/32/64/128
    pulses: Option<u32>,    // Tachometer pulses per fan revolution. "In the absence (this attribute) value assumed by all devices is 2 pulses per fan revolution."
    target: Option<u32>,    // RPM, target fan speed
    label: Option<String>,  // Hint directly from driver.
    enable: Option<bool>    // Enabled?
}

impl HwmonFan {
    // TODO new
    // TODO set_minimum
    // TODO set_maximum, "only rarely supported by the hardware"
    // TODO set_divisor, "some chips only support 1/2/4/8. Actually an internal clock divisor"
    // TODO set_pulses, "In the absence (this attribute) value assumed by all devices is 2 pulses per fan revolution."
    // TODO set_target
    // TODO set_enable
}

struct HwmonPwm {
    runtime_prefix: String,
    value: Option<u32>,     // PWM, 0:255
    enable: Option<u32>,
    mode: Option<u32>,
    frequency: Option<u32>, // Base frequency in Hz. "mode" must be defined.
    auto_channels_temperature: Option<u32>, // bitfields. 1==temp1,2==temp2... Possibilities depend on chip used.
    pwm_auto_points: Option<Vec<HwmonAutoPoint>>, // temperature curve, trip points to PWM output
    temperature_auto_points: Option<Vec<HwmonAutoPoint>>, // temperature curve, tip points to temperature
}

impl HwmonPwm {
    // TODO new
    // TODO set_enable
    // TODO set_mode
    // TODO set_frequency, Base frequency in Hz, "mode" must be defined.
    // TODO set_auto_channels_temperature, bitfields, 1==temp1,2==temp2,4==temp3... Chip-dependent.
    // TODO set_pwm_auto_points
    // TODO set_temperature_auto_points
}

struct HwmonAutoPoint {
    pwm: u32,       // TODO bounded 0:255
    temperature: u32,      // milliCelsius
}

impl HwmonAutoPoint {
    // TODO new
}

struct HwmonTemperature {
    // One-indexed
    runtime_prefix: String,
    sensor_type: Option<u32>,   // Integer 1:6
    maximum: Option<u32>,       // MilliCelsius
    minimum: Option<u32>,       // MilliCelsius
    maximum_hysteresis: Option<u32>,    // MilliCelsius
    minimum_hysteresis: Option<u32>,    // MilliCelsius
    input: Option<u32>,         // MilliCelsius
    critical_hysteresis: Option<u32>,   // MilliCelsius
    emergency: Option<u32>,     // MilliCelsius
    emergency_hysteresis: Option<u32>,  // MilliCelsius
    critical_minimum: Option<u32>,      // MilliCelsius
    critical_minimum_hysteresis: Option<u32>,   // MilliCelsius
    offset: Option<u32>,        // MilliCelsius
    label: Option<String>,      // Suggested by driver
    historical_lowest: Option<u32>, // MilliCelsius
    historical_highest: Option<u32>,    // MilliCelsius
    enable: Option<u32>         // On/Off
}

impl HwmonTemperature {
    // TODO new
    // TODO get_sensor_type_name, decode 1:6 to PDF name.
    // TODO set_maximum
    // TODO set_minimum
    // TODO set_maximum_hysteresis
    // TODO set_minimum_hysteresis
    // TODO set_critical_hysteresis
    // TODO set_emergency
    // TODO set_emergency_hysteresis
    // TODO set_critical_minimum
    // TODO set_critical_minimum_hysteresis
    // TODO set_offset
    // TODO reset_history
    // TODO set_enable
}

struct HwmonCurrents {
    // One-indexed, "currX"
    runtime_prefix: String,
    maximum: Option<u32>,   // milliampere
    minimum: Option<u32>,   // milliampere
    critical_minimum: Option<u32>,   // milliampere
    critical_maximum: Option<u32>,   // milliampere
    input: Option<u32>,   // milliampere
    historical_average: Option<u32>,   // milliampere
    historical_lowest: Option<u32>,   // milliampere
    historical_highest: Option<u32>,   // milliampere
    // reste hist
    // global reset hist
    enable: Option<u32>,   // On/Off
}

impl HwmonCurrents {
    // TODO new
    // TODO set_maximum
    // TODO set_minimum
    // TODO set_critical_minimum
    // TODO set_critical_maximum
    // TODO reset_history
    // TODO set_enable
}

struct HwmonPower {
    // One-indexed, "powerX"
    runtime_prefix: String,
    historical_average: Option<u32>,    // microWatt
    historica_average_interval: Option<u32>,    // milliseconds
    historical_average_interval_max: Option<u32>,    // milliseconds
    historical_average_interval_minimum: Option<u32>,    // milliseconds
    historical_average_highest: Option<u32>,    // microWatt
    historical_average_lowest: Option<u32>,     // microWatt
    historical_average_maximum: Option<u32>,    // microWatt
    historical_average_minimum: Option<u32>,    // microWatt
    input: Option<u32>,     // microWatt
    historical_input_highest: Option<u32>,  // microWatt
    historical_input_lowest: Option<u32>,  // microWatt
    accuracy: Option<u32>,  // Percent
    cap: Option<u32>,   // microWatt
    cap_hysteresis: Option<u32>,    // microWatt
    cap_maximum: Option<u32>,   // microWatt
    cap_minimum: Option<u32>,   // microWatt
    maximum: Option<u32>,   // microWatt
    critical_maximum: Option<u32>,   //microWatt
    enable: Option<u32>     // On/Off
}

impl HwmonPower {
    // TODO new
    // TODO set_historical_average_interval
    // TODO set_historical_average_maximum
    // TODO set_historical_average_minimum
    // TODO reset_historiy
    // TODO set_cap
    // TODO set_cap_hysteresis
    // TODO set_maximum
    // TODO set_critical_maximum
    // TODO set_enable
}

struct HwmonEnergy {
    input: Option<u32>, // microJoule
    enable: Option<u32>, // On/Off
}

impl HwmonEnergy {
    // TODO new
    // TODO set_enable
}

struct HwmonHumidity {
    input: Option<u32>, // milli-percent or "pcm"
    enable: Option<u32>, // On/Off
}

impl HwmonHumidity {
    // TODO new
    // TODO set_enable
}




fn main() -> Result<(), String> {
    let hwmon_path = Path::new("/sys/class/hwmon");

    //
    // Does the hwmon directory exist? Is it readable?
    //
    let entries = match std::fs::read_dir(hwmon_path) {
        Ok(entries) => entries,
        Err(error) => {
            return Err(format!(
                "Cannot enumerate '{}': {}",
                hwmon_path.display(),
                error
            ));
        }
    };

    let mut paths: Vec<PathBuf>  = Vec::new();

    //
    // Gather every path within the hwmon directory.
    // TODO Verify what it really means when we fail to read an entry. Should the program stop altogether?
    //
    for entry in entries {
        match entry {
            Ok(dir_entry) => paths.push(dir_entry.path()),
            Err(error) => println!("Cannot enumerate directory entry: {}", error)
        }
    }


    Ok(())

}