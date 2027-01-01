use super::error::HwmonError;


#[derive(Debug, Default)]
pub struct HwmonTemperature {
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
