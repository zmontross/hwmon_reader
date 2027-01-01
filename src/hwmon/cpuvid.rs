use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonCpuVidVoltage {
    // CPU Core reference voltage, zero-indexed, measured in millivolts.
    value: u32
}

impl HwmonCpuVidVoltage {
    // TODO default
}