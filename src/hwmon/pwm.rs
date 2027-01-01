use super::error::HwmonError;
use super::autopoint::HwmonAutoPoint;

#[derive(Debug, Default)]
pub struct HwmonPwm {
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