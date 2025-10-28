use std::f64::consts::PI;

use crate::domain::{area::Area, models::InputError};

pub struct Circle {
    radius: f64,
}

impl Circle {
    pub fn try_new(radius: f64) -> Result<Self, InputError> {
        if radius.is_sign_negative() {
            Err(InputError::NegativeValue)
        } else {
            Ok(Self { radius })
        }
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        self.radius * self.radius * PI
    }
}
