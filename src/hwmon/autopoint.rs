use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonAutoPoint {
    index: u32,
    pwm: Option<u8>,
    temperature: Option<i32>,      // milliCelsius

}

impl HwmonAutoPoint {
    // TODO default
}
