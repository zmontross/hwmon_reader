use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonCurrent {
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
