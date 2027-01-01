use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonPower {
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
