use std::path::{Path, PathBuf};
use std::collections::BTreeMap;

use super::voltage::HwmonVoltage;
use super::cpuvid::HwmonCpuVidVoltage;
use super::fan::HwmonFan;
use super::pwm::HwmonPwm;
// use super::autopoint::HwmonAutoPoint;
use super::temperature::HwmonTemperature;
use super::current::HwmonCurrent;
use super::power::HwmonPower;
use super::energy::HwmonEnergy;
use super::humidity::HwmonHumidity;

use super::error::HwmonError;


#[derive(Debug, Default)]
pub struct HwmonChip {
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
    
    pub fn from_sysfs(path: &PathBuf) -> Result<Self, HwmonError> {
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