use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonFan {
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