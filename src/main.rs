use std::num::ParseIntError;
use std::path::{Path, PathBuf};
use std::collections::BTreeMap;

// TODO "enable"-type should be bool or something.
// TODO "partial" flag to indicate attribute was unreadable
// TODO Alarms... "Section 5.10 Alarms: Each channel or limit may have an associated alarm file, containing a boolean value. 1 means than an alarm condition exists, 0 means no alarm."
// TODO Intrusion Detection
// TODO Average Sample configuration

#[derive(Debug)]
enum HwmonError {
    Io {
        path: PathBuf,
        source: std::io::Error
    },
    ParseIntError{
        path: PathBuf,
        raw_data: String,
        source: ParseIntError
    },
    InvalidBoolean{
        path: PathBuf,
        raw_data: String,
    },
    AttributeParseErrorI64{
        characteristic: String,
        value: String,
        source: ParseIntError
    },
    AttributeParseErrorBool{
        characteristic: String,
        value: String,
        // source: ParseBoolError  // TODO Cannot implement this as-is; no source-err to provide!
    },
    AttributeUnrecognized{
        characteristic: String,
        value: String
    }
}


#[derive(Debug, Default)]
enum AccessFlags {
    #[default]
    RO,
    WO,
    RW
}

#[derive(Debug, Default)]
struct AttributeFile {
    atype: String,
    number: Option<usize>,
    item: Option<String>,
    generic_template: String,
    path: PathBuf
}

impl AttributeFile {
    fn from(filename: &str) -> Result<Self, HwmonError> {

        let mut attribute = AttributeFile {
            ..Self::default()
        };

        // Ensures unsplittable items, e.g. "pwm7", parse properly.
        let (prefix, item) = match filename.split_once('_') {
            Some((prefix, item)) => (prefix, Some(item)),
            None => (filename, None)
        };
        attribute.item = item.map(str::to_owned);

        let has_index_number = prefix.find(|c: char| c.is_ascii_digit());
        match has_index_number {
            Some(index) => {
                let (atype, number) = prefix.split_at(index);

                attribute.atype = atype.to_owned();
                attribute.number = Some(number.parse::<usize>()
                    .map_err(
                        |error| 
                        HwmonError::ParseIntError {
                                    path: PathBuf::from(filename), // TODO Re-evaluate.
                                    raw_data: number.to_owned(),
                                    source: error
                                }
                    )?);
            },
            None => {
                // Covers cases like "samples" or "temp_samples" or something unknown/unclassified.
                attribute.atype = prefix.to_owned();
                attribute.number = None;
            }
        }

        attribute.generic_template = match (&attribute.number, &attribute.item) {
            (Some(_), Some(item)) => {
                format!("{}Y_{}", attribute.atype, item)
            },
            (Some(_), None) => {
                format!("{}Y", attribute.atype)
            },
            _ => filename.to_owned()
        };

        attribute.path = PathBuf::from(filename);

        Ok(attribute)

    }
}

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

    fn read_file(path: &Path) -> Result<String, HwmonError> {
        let raw_data: String = std::fs::read_to_string(&path)
            .map_err(|error|
                // Problem reading file
                HwmonError::Io{
                    path: path.to_path_buf(),
                    source: error
                }
            )?;

        let raw_data = raw_data.trim(); // Shadowing due to lifetime concerns.

        Ok(raw_data.to_owned())
    }
    
    fn from_sysfs(path: &PathBuf) -> Result<Self, HwmonError> {
        // "Name" file is special. It is the only mandatory file.
        // Errors here indicate we should not continue.
        let name = Self::read_file(&path.join("name"))?;

        let mut chip: HwmonChip = Self {
            sysfs_path: path.to_owned(),
            name: name,
            ..Self::default()
        };

        let entries = std::fs::read_dir(path)
            .map_err(|error|
                // Problem reading directory
                HwmonError::Io{
                    path: path.to_owned(),
                    source: error
                }
            )?;
        
        let mut available_files: Vec<PathBuf> = Vec::new();

        for entry in entries {
            let filepath = entry
                .map_err(|error|
                    // Problem enumerating entry within directory.
                    HwmonError::Io{
                        path: path.to_owned(),
                        source: error
                })?
                .path();

            if filepath.is_file() {
                // Other paths are collected for later processing.
                available_files.push(filepath);
            }
        }

        for file in available_files {

            let Some(filename) = file
                .file_name()
                .and_then(|name| name.to_str())
            else {
                // Unlikely we'll have an empty filename. This protects against that problem however.
                eprintln!("Invalid attribute filename: {}", file.display());
                continue;
            };

            match filename {
                //
                // Global Characteristics
                //
                "label" => {
                    let raw_data = match Self::read_file(&file) {
                        Ok(data) => data,
                        Err(hwmon_error) => {
                            eprintln!("ERROR Failed to read file: {hwmon_error:?}");
                            continue;
                        }
                    };

                    chip.label = Some(raw_data);
                },
                "update_interval" => {
                    let raw_data = match Self::read_file(&file) {
                        Ok(data) => data,
                        Err(hwmon_error) => {
                            eprintln!("ERROR Failed to read file: {hwmon_error:?}");
                            continue;
                        }
                    };

                    let data_parse: u64 = raw_data.parse()
                        .map_err(|error|
                            HwmonError::ParseIntError {
                                path: file,
                                raw_data: raw_data,
                                source: error
                            }
                        )?;
                    chip.update_interval = Some(data_parse);
                },
                "update_interval_us" => {
                    let raw_data = match Self::read_file(&file) {
                        Ok(data) => data,
                        Err(hwmon_error) => {
                            eprintln!("ERROR Failed to read file: {hwmon_error:?}");
                            continue;
                        }
                    };
                    let data_parse: u64 = raw_data.parse()
                        .map_err(|error|
                            HwmonError::ParseIntError {
                                path: file.to_owned(),
                                raw_data: raw_data,
                                source: error
                            }
                        )?;
                    chip.update_interval_us = Some(data_parse);
                },
                "vrm" => {
                    let raw_data = match Self::read_file(&file) {
                        Ok(data) => data,
                        Err(hwmon_error) => {
                            eprintln!("ERROR Failed to read file: {hwmon_error:?}");
                            continue;
                        }
                    };
                    chip.vrm = Some(raw_data);
                },
                "beep_enable" => {
                    let raw_data = match Self::read_file(&file) {
                        Ok(data) => data,
                        Err(hwmon_error) => {
                            eprintln!("ERROR Failed to read file: {hwmon_error:?}");
                            continue;
                        }
                    };
                    match raw_data.as_str() {
                        "true" | "1" => chip.beep_enable = Some(true),
                        "false" | "0" => chip.beep_enable = Some(false),
                        _ => return Err(
                            HwmonError::InvalidBoolean {
                                path: file.to_owned(),
                                raw_data: raw_data
                            }
                        )
                    };
                },
                "uevent" => {
                    let raw_data = match Self::read_file(&file) {
                        Ok(data) => data,
                        Err(hwmon_error) => {
                            eprintln!("ERROR Failed to read file: {hwmon_error:?}");
                            continue;
                        }
                    };
                    chip.uevent = Some(raw_data);
                },
                _ => {

                    let (attribute_prefix, attribute_suffix) = filename
                        .split_once('_')
                        .unwrap_or((filename, "")); // Ensures unsplittable items, e.g. "pwm7", parse properly.

                    let Some(type_channel_boundary) = attribute_prefix
                        .find(|c: char| c.is_ascii_digit())
                    else {
                        // Covers cases like "samples" or "temp_samples" or something unknown/unclassified.
                        continue
                    };

                    let (attribute_type, attribute_channel_str) = attribute_prefix.split_at(type_channel_boundary);
                    let attribute_channel: usize = attribute_channel_str.parse()
                        .map_err(|error|
                            HwmonError::ParseIntError {
                                path: file.to_owned(),
                                raw_data: attribute_channel_str.to_owned(),
                                source: error
                            }
                        )?;
                    //
                    // Attributes
                    //
                    match attribute_type {
                        "in" => {
                            let voltage = chip.voltage.entry(attribute_channel).or_default();
                            let raw_data = match Self::read_file(&file) {
                                Ok(data) => data,
                                Err(hwmon_error) => {
                                    eprintln!("ERROR Failed to read attribute file: {hwmon_error:?}");
                                    continue;
                                }
                            };

                            match voltage.set_characteristic(attribute_suffix, raw_data.as_str()) {
                                Err(hwmon_error) => eprintln!("ERROR Failed to parse attribute file content: {} - {:?}", file.display(), hwmon_error),
                                _ => continue
                            }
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
                        _ => eprintln!("Unrecognized attribute type '{attribute_type}'")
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

    fn set_characteristic(&mut self, characteristic: &str, value: &str) -> Result<(), HwmonError> {
        //
        // Set characteristic of attribute using keyword.
        //

        match characteristic {
            "min" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.minimum_millivolts = Some(data_parse);
            },
            "lcrit" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.critical_minimum_millivolts = Some(data_parse);
            },
            "lemergency" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.emergency_minimum_millivolts = Some(data_parse);
            },
            "max" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.maximum_millivolts = Some(data_parse);
            },
            "crit" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.critical_maximum_millivolts = Some(data_parse);
            },
            "emergency" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.emergency_maximum_millivolts = Some(data_parse);
            },
            "input" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.input_millivolts = Some(data_parse);
            },
            "average" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.average_millivolts = Some(data_parse);
            },
            "lowest" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.lowest_millivolts = Some(data_parse);
            },
            "highest" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.highest_millivolts = Some(data_parse);
            },
            "label" => {
                self.label = Some(value.to_owned())
            },
            "enable" => {
                match value {
                        "true" | "1" => self.enable = Some(true),
                        "false" | "0" => self.enable = Some(false),
                        _ => return Err(
                            HwmonError::AttributeParseErrorBool {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned()
                            }
                        )
                    };
            },
            "rated_min" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.rated_minimum_millivolts = Some(data_parse);
            },
            "rated_max" => {
                let data_parse: i64 = value.parse()
                    .map_err(|error|
                            HwmonError::AttributeParseErrorI64 {
                                characteristic: characteristic.to_owned(),
                                value: value.to_owned(),
                                source: error
                            }
                        )?;
                self.rated_maximum_millivolts = Some(data_parse);
            },
            _ =>  {
                return Err(
                    HwmonError::AttributeUnrecognized {
                        characteristic: characteristic.to_owned(),
                        value: value.to_owned()
                    }
                )
            }
        }

        Ok(())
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
    value: u32
}

impl HwmonCpuVidVoltage {
    // TODO default
}

#[derive(Debug, Default)]
struct HwmonFan {
    // One-indexed, most units in RPM, others are scalar multipliers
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
    input: Option<u32>, // microJoule
    enable: Option<bool>, // On/Off
}

impl HwmonEnergy {
    // TODO default
    // TODO set_enable
}

#[derive(Debug, Default)]
struct HwmonHumidity {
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


    let attribute_test_1 = AttributeFile::from("in7_rated_min").unwrap();
    println!("{} -> {}", attribute_test_1.atype, attribute_test_1.generic_template);

    let attribute_test_2 = AttributeFile::from("pwm19").unwrap();
    println!("{} -> {}", attribute_test_2.atype, attribute_test_2.generic_template);

    let attribute_test_3 = AttributeFile::from("vrm").unwrap();
    println!("{} -> {}", attribute_test_3.atype, attribute_test_3.generic_template);

    let attribute_test_4 = AttributeFile::from("update_interval_us").unwrap();
    println!("{} -> {}", attribute_test_4.atype, attribute_test_4.generic_template);

    let attribute_test_5 = AttributeFile::from("cpu3_vid").unwrap();
    println!("{} -> {}", attribute_test_5.atype, attribute_test_5.generic_template);

    Ok(())

}