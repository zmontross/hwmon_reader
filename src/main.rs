use std::path::{Path, PathBuf};
use std::collections::BTreeMap;
// use regex::Regex;

// TODO "enable"-type should be bool or something.
// TODO Alarms... "Section 5.10 Alarms: Each channel or limit may have an associated alarm file, containing a boolean value. 1 means than an alarm condition exists, 0 means no alarm."
// TODO Intrusion Detection
// TODO Average Sample configuration

#[derive(Debug, Default)]
struct HwmonChip {
    name: String,                   // "the only mandatory attribute"
    sysfs_path: PathBuf,
    label: Option<String>,
    update_interval: Option<u64>,
    update_interval_us: Option<u64>,
    vrm: Option<String>,            // Formatting variations unknown to me; "String" is safest universal type.
    beep_enable: Option<bool>,
    uevent: Option<String>,

    voltage: BTreeMap<usize, HwmonVoltage>,
    cpu_vid: BTreeMap<usize, HwmonCpuVidVoltage>,
    fan: BTreeMap<usize, HwmonFan>,
    pwm: BTreeMap<usize, HwmonPwm>,
    temperature: BTreeMap<usize, HwmonTemperature>,
    current: BTreeMap<usize, HwmonCurrent>,
    power: BTreeMap<usize, HwmonPower>,
    energy: BTreeMap<usize, HwmonEnergy>,
    humidity: BTreeMap<usize, HwmonHumidity>
}

impl HwmonChip {
    
    fn from_sysfs(path: &PathBuf) -> Result<Self, String> {

        let mut chip: HwmonChip = Self {
            sysfs_path: path.to_owned(),
            ..Self::default()
        };
        
        let available_files: Vec<PathBuf> = std::fs::read_dir(path)
            .expect( &format!("Failed to read '{}'.", path.to_str().unwrap()) )
            .map(|dir_entry| dir_entry.unwrap().path())
            .filter(|filepath| filepath.is_file())
            .collect();


        for file in available_files {
            
            let filename = file.file_name().and_then(|name| name.to_str()).unwrap();

            let raw_data = std::fs::read_to_string(&file)
                .expect(&format!("Failed to read file '{}'", &filename));

            let raw_data = raw_data.trim(); // Shadowing due to lifetime concerns.

            match filename {
                //
                // Global Characteristics
                //
                "name" => chip.name = raw_data.to_owned(),
                "label" => chip.label = Some(raw_data.to_owned()),
                "update_interval" => {
                    let data_parse: u64 = raw_data.parse().expect(&format!("Parse Error: {} with '{}' to u64.", filename, raw_data));
                    chip.update_interval = Some(data_parse);
                },
                "update_interval_us" => {
                    let data_parse: u64 = raw_data.parse().expect(&format!("Parse Error: {} with '{}' to u64.", filename, raw_data));
                    chip.update_interval_us = Some(data_parse);
                },
                "vrm" => chip.vrm = Some(raw_data.to_owned()),
                "beep_enable" => {
                    match raw_data {
                        "true" | "1" => Some(true),
                        "false" | "0" => Some(false),
                        _ => return Err(format!("Parse Error: {} with '{}' to bool.", filename, raw_data))
                    };
                },
                "uevent" => chip.uevent = Some(raw_data.to_owned()),
                _ => {

                    let (attribute_prefix, attribute_suffix) = file
                        .file_name()
                        .and_then(|name| name.to_str())
                        .map(|name| name.split_once('_').unwrap_or((name, "")))  // Ensures unsplittable items, e.g. "pwm7", parse properly.
                        .unwrap();
                    let type_channel_boundary = attribute_prefix.find(|c: char| c.is_ascii_digit()).unwrap();
                    let (attribute_type, attribute_channel_str) = attribute_prefix.split_at(type_channel_boundary);
                    let attribute_channel: usize = attribute_channel_str.parse::<usize>().unwrap();
                    //
                    // Attributes
                    //
                    match attribute_type {
                        "in" => {
                            let voltage = chip.voltage.entry(attribute_channel).or_default();  // TODO this does not set runtime_prefix. Unnecessary? Getter can calculate this.
                            voltage.set(attribute_suffix, raw_data);
                        },
                        "cpu" => println!("Not yet implemented! ({attribute_type})"),
                        "fan" => println!("Not yet implemented! ({attribute_type})"),
                        "pwm" => println!("Not yet implemented! ({attribute_type})"),
                        "temp" => println!("Not yet implemented! ({attribute_type})"),
                        "curr" => println!("Not yet implemented! ({attribute_type})"),
                        "power" => println!("Not yet implemented! ({attribute_type})"),
                        "energy" => println!("Not yet implemented! ({attribute_type})"),
                        "humidity" => println!("Not yet implemented! ({attribute_type})"),
                        "intrusion" => println!("Not yet implemented! ({attribute_type})"),
                        _ => panic!("THE SKY IS FALLING! WE SAW AN UNEXPECTED ATTRIBUTE TYPE!") // todo replace me!
                    }
                }
                
            }

        }

        Ok(chip)
    }

    // TODO voltages -> in_reset_history (reset inX_lowest and inX_highest for all inX).
    // TODO set_vrm, "but changing it should no more be necessary (...) but now an arbitrary number (..) Affects the way the driver calculates the CPU core ref. voltage from vid pins"
    // TODO temperatures -> temp_reset_history (reset tempX_lowest and tempX_highest for all tempX).
    // TODO currents -> curr_reset_history (reset currX_lowest and currX_highest for all currX).
}

#[derive(Debug, Default)]
struct HwmonVoltage {
    // Zero-indexed names, measurements in millivolts, "inX_TYPE"
    runtime_prefix: String,         // "in#"
    minimum_millivolts: Option<i64>,
    critical_minimum_millivolts: Option<i64>,  // "lcrit"
    emergency_minimum_millivolts: Option<i64>,
    maximum_millivolts: Option<i64>,
    critical_maximum_millivolts: Option<i64>,  // "critical max"
    emergency_maximum_millivolts: Option<i64>,
    input_millivolts: Option<i64>,
    average_millivolts: Option<i64>,
    lowest_millivolts: Option<i64>,
    highest_millivolts: Option<i64>,
    label: Option<String>,           // Suggested voltage channel label (from driver)
    enable: Option<bool>,     // On/Off
    rated_minimum_millivolts: Option<i64>,
    rated_maximum_millivolts: Option<i64>,
}

impl HwmonVoltage {
    
    fn from_sysfs(hwmon_paths: &[PathBuf]) -> Result<Self, String> {

        // Method expects only paths corresponding to a specific attribute group will be provided.
        // Example:
        // [
        // "/sys/class/hwmon/hwmon0/in1_alarm",
        // "/sys/class/hwmon/hwmon0/in1_beep",
        // "/sys/class/hwmon/hwmon0/in1_input",
        // "/sys/class/hwmon/hwmon0/in1_max",
        // "/sys/class/hwmon/hwmon0/in1_min"
        // ]

        // "in#"
        let runtime_prefix: &str = hwmon_paths.first().expect("No hwmon paths were given!")
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.split('_').next())
            .unwrap();

        let mut voltage_attribute = Self {
            runtime_prefix: runtime_prefix.to_owned(),
            ..Self::default()
        };

        // TODO overhaul error-handling
        for path in hwmon_paths{

            let attribute = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.split_once('_'));

            let raw_value = std::fs::read_to_string(path).expect("Failed to read file");
            let value = raw_value.trim();
            
            // TODO consider universal parsing method, takes prefix+suffix (or just file_name)
            if let Some((prefix, suffix)) = attribute {

                if prefix != runtime_prefix {
                    eprintln!("Prefix {prefix} does not match expected prefix {runtime_prefix}");
                    continue;
                }

                match suffix {
                    "min" => voltage_attribute.minimum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "lcrit" => voltage_attribute.critical_minimum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "lemergency" => voltage_attribute.emergency_minimum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "max" => voltage_attribute.maximum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "crit" => voltage_attribute.critical_maximum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "emergency" => voltage_attribute.emergency_maximum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "input" => voltage_attribute.input_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "average" => voltage_attribute.average_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "lowest" => voltage_attribute.lowest_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "highest" => voltage_attribute.highest_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "label" => voltage_attribute.label = Some(value.to_owned()),
                    "enable" => voltage_attribute.enable = match value {
                        "true" | "1" => Some(true),
                        "false" | "0" => Some(false),
                        _ => return Err(format!("Failed to parse boolean for {prefix}_{suffix}: '{value}'"))
                    },
                    "rated_min" => voltage_attribute.rated_minimum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    "rated_max" => voltage_attribute.rated_maximum_millivolts = Some(value.parse::<i64>().expect(&format!("Failed to parse value for {prefix}_{suffix}: '{value}'"))),
                    _ => eprintln!("Unrecognized attribute {prefix}_{suffix}")
                }
            }

        }

        Ok(voltage_attribute)

    }

    fn set(&mut self, characteristic: &str, value: &str) {
        //
        // Set characteristic of attribute using keyword.
        //

        match characteristic {
            "min" => self.minimum_millivolts = Some(value.parse::<i64>().unwrap()),
            "lcrit" => self.critical_minimum_millivolts = Some(value.parse::<i64>().unwrap()),
            "lemergency" => self.emergency_minimum_millivolts = Some(value.parse::<i64>().unwrap()),
            "max" => self.maximum_millivolts = Some(value.parse::<i64>().unwrap()),
            "crit" => self.critical_maximum_millivolts = Some(value.parse::<i64>().unwrap()),
            "emergency" => self.emergency_maximum_millivolts = Some(value.parse::<i64>().unwrap()),
            "input" => self.input_millivolts = Some(value.parse::<i64>().unwrap()),
            "average" => self.average_millivolts = Some(value.parse::<i64>().unwrap()),
            "lowest" => self.lowest_millivolts = Some(value.parse::<i64>().unwrap()),
            "highest" => self.highest_millivolts = Some(value.parse::<i64>().unwrap()),
            "label" => self.label = Some(value.to_owned()),
            "enable" => self.enable = match value {
                "true" | "1" => Some(true),
                "false" | "0" | _ => Some(false)
            },
            "rated_min" => self.rated_minimum_millivolts = Some(value.parse::<i64>().unwrap()),
            "rated_max" => self.rated_maximum_millivolts = Some(value.parse::<i64>().unwrap()),
            _ => eprintln!("Unrecognized attribute {characteristic}={value}")
        }
    }

    // TODO reset_history, check if sysfs file exists first.
    // TODO set_enable, check if sysfs file exists first.
    // TODO set_minimum
    // TODO set_critical_minimum
    // TODO set_maximum
    // TODO set_critical_maximum
}

#[derive(Debug, Default)]
struct HwmonCpuVidVoltage {
    // CPU Core reference voltage, zero-indexed, measured in millivolts.
    runtime_prefix: String,     // "cpuX_vid"
    value: u32
}

impl HwmonCpuVidVoltage {
    // TODO default
}

#[derive(Debug, Default)]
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
    // TODO default
    // TODO set_minimum
    // TODO set_maximum, "only rarely supported by the hardware"
    // TODO set_divisor, "some chips only support 1/2/4/8. Actually an internal clock divisor"
    // TODO set_pulses, "In the absence (this attribute) value assumed by all devices is 2 pulses per fan revolution."
    // TODO set_target
    // TODO set_enable
}

#[derive(Debug, Default)]
struct HwmonPwm {
    runtime_prefix: String,
    value: Option<u8>,     // PWM, 0:255
    enable: Option<u32>,    // TODO cannot be binary; 0:no control / 1:manual control / 2+:auto speed control (varies by chip)
    mode: Option<u32>,
    frequency: Option<u32>, // Base frequency in Hz. "mode" must be defined.
    auto_channels_temperature: Option<u32>, // bitfields. 1==temp1,2==temp2... Possibilities depend on chip used.
    pwm_auto_points: Option<Vec<HwmonAutoPoint>>, // temperature curve, trip points to PWM output
    temperature_auto_points: Option<Vec<HwmonAutoPoint>>, // temperature curve, tip points to temperature
}

impl HwmonPwm {
    // TODO default
    // TODO set_enable
    // TODO set_mode
    // TODO set_frequency, Base frequency in Hz, "mode" must be defined.
    // TODO set_auto_channels_temperature, bitfields, 1==temp1,2==temp2,4==temp3... Chip-dependent.
    // TODO set_pwm_auto_points
    // TODO set_temperature_auto_points
}

#[derive(Debug, Default)]
struct HwmonAutoPoint {
    index: u32,
    pwm: Option<u8>,
    temperature: Option<i32>,      // milliCelsius

}

impl HwmonAutoPoint {
    // TODO default
}

#[derive(Debug, Default)]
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
    critical_maximum: Option<u32>,      // MilliCelsius
    critical_maximum_hysteresis: Option<u32>,   // MilliCelsius
    offset: Option<u32>,        // MilliCelsius
    label: Option<String>,      // Suggested by driver
    historical_lowest: Option<u32>, // MilliCelsius
    historical_highest: Option<u32>,    // MilliCelsius
    enable: Option<bool>         // On/Off
}

impl HwmonTemperature {
    // TODO default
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
    // TODO set_critical_maximum
    // TODO set_critical_maximum_hysteresis
    // TODO set_offset
    // TODO reset_history
    // TODO set_enable
}

#[derive(Debug, Default)]
struct HwmonCurrent {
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
    enable: Option<bool>,   // On/Off
}

impl HwmonCurrent {
    // TODO default
    // TODO set_maximum
    // TODO set_minimum
    // TODO set_critical_minimum
    // TODO set_critical_maximum
    // TODO reset_history
    // TODO set_enable
}

#[derive(Debug, Default)]
struct HwmonPower {
    // One-indexed, "powerX"
    runtime_prefix: String,
    average: Option<u32>,    // microWatt
    historical_average_interval: Option<u32>,    // milliseconds
    historical_average_interval_max: Option<u32>,    // milliseconds
    historical_average_interval_minimum: Option<u32>,    // milliseconds
    historical_average_highest: Option<u32>,    // microWatt        // TODO "historical observation" - naming conventions
    historical_average_lowest: Option<u32>,     // microWatt
    average_maximum_threshold: Option<u32>,    // microWatt         // TODO "config threshold assoc w/ notifications" - naming conventions
    average_minimum_threshold: Option<u32>,    // microWatt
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
    enable: Option<bool>     // On/Off
}

impl HwmonPower {
    // TODO default
    // TODO set_historical_average_interval
    // TODO set_average_maximum_threshold
    // TODO set_average_minimum_threshold
    // TODO reset_historiy
    // TODO set_cap
    // TODO set_cap_hysteresis
    // TODO set_maximum
    // TODO set_critical_maximum
    // TODO set_enable
}

#[derive(Debug, Default)]
struct HwmonEnergy {
    runtime_prefix: String,
    input: Option<u32>, // microJoule
    enable: Option<bool>, // On/Off
}

impl HwmonEnergy {
    // TODO default
    // TODO set_enable
}

#[derive(Debug, Default)]
struct HwmonHumidity {
    runtime_prefix: String,
    input: Option<u32>, // milli-percent or "pcm"
    enable: Option<bool>, // On/Off
}

impl HwmonHumidity {
    // TODO default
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
            Err(error) => eprintln!("Cannot enumerate directory entry: {}", error)
        }
    }


    // println!("Test: Vec of PathBuf");
    // let mut test_paths: Vec<PathBuf> = Vec::new();
    // test_paths.push(PathBuf::from("/sys/class/hwmon/hwmon0/in1_alarm"));
    // test_paths.push(PathBuf::from("/sys/class/hwmon/hwmon0/in0_alarm"));
    // test_paths.push(PathBuf::from("/sys/class/hwmon/hwmon0/in1_beep"));
    // test_paths.push(PathBuf::from("/sys/class/hwmon/hwmon0/in1_input"));
    // test_paths.push(PathBuf::from("/sys/class/hwmon/hwmon0/in0_input"));
    // test_paths.push(PathBuf::from("/sys/class/hwmon/hwmon0/in1_max"));
    // test_paths.push(PathBuf::from("/sys/class/hwmon/hwmon0/in1_min"));
    // dbg!(&test_paths);

    // println!("\n\nTest: Voltage Struct");
    // let test_voltage = HwmonVoltage::from_sysfs(&test_paths).unwrap();
    // dbg!(&test_voltage);

    println!("\n\nTest: Single HwmonChip struct with all local voltage attributes for that chip");
    let hwmon0_path= PathBuf::from("/sys/class/hwmon/hwmon0");
    let chip: HwmonChip = HwmonChip::from_sysfs(&hwmon0_path).unwrap();
    dbg!(&chip);

    Ok(())

}