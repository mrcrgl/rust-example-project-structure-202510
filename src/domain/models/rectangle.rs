use crate::domain::{area::Area, models::InputError};

pub struct Rect {
    width: f64,
    height: f64,
}

impl Rect {
    pub fn try_new(width: f64, height: f64) -> Result<Self, InputError> {
        if width.is_sign_negative() || height.is_sign_negative() {
            Err(InputError::NegativeValue)
        } else {
            Ok(Self { width, height })
        }
    }
}

impl Area for Rect {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}
