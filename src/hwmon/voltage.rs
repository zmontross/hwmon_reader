use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonVoltage {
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

    pub fn set_characteristic(&mut self, characteristic: &str, value: &str) -> Result<(), HwmonError> {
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