use crate::core::PinState;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum PhysicsResult {
    Nominal { current_draw_ma: u32 },
    BurnedOut { reason: String },
}

pub trait Device: Send {
    fn name(&self) -> &str;
    fn primary_pin(&self) -> u8;
    fn on_pin_update(&mut self, pin: u8, state: PinState, pwm: u8) -> PhysicsResult;
}

// ================= Virtual LED =================
pub struct VirtualLed {
    pub name: String,
    pub pin: u8,
    pub resistor_ohms: Option<u32>,
    pub is_lit: bool,
    pub is_burned_out: bool,
    pub duty_cycle: u8,
}

impl VirtualLed {
    pub fn new(name: String, pin: u8, resistor_ohms: Option<u32>) -> Self {
        Self {
            name,
            pin,
            resistor_ohms,
            is_lit: false,
            is_burned_out: false,
            duty_cycle: 0,
        }
    }

    pub fn evaluate(&mut self, state: PinState, pwm: u8) -> PhysicsResult {
        if self.is_burned_out {
            self.is_lit = false;
            return PhysicsResult::Nominal { current_draw_ma: 0 };
        }

        let is_active = state == PinState::High || pwm > 0;
        if !is_active {
            self.is_lit = false;
            self.duty_cycle = 0;
            return PhysicsResult::Nominal { current_draw_ma: 0 };
        }

        // Ohm's law: I = (V_cc - V_forward) / R
        // Red LED V_forward ~ 1.8V, V_cc = 5.0V -> Drop = 3.2V
        match self.resistor_ohms {
            None => {
                // Internal impedance ~ 10 ohms -> Current draws ~ 320mA -> Magic smoke!
                self.is_burned_out = true;
                self.is_lit = false;
                PhysicsResult::BurnedOut {
                    reason: format!(
                        "💥 POP! {} on Pin {} had no current-limiting resistor! 320mA surged through diode.",
                        self.name, self.pin
                    ),
                }
            }
            Some(ohms) if ohms < 100 => {
                self.is_burned_out = true;
                self.is_lit = false;
                PhysicsResult::BurnedOut {
                    reason: format!(
                        "💥 Overheat! {} resistor ({}Ω) is too low. Exceeded diode maximum forward current rating.",
                        self.name, ohms
                    ),
                }
            }
            Some(ohms) => {
                self.is_lit = true;
                self.duty_cycle = if pwm > 0 { pwm } else { 255 };
                let current_ma = ((3.2 / ohms as f32) * 1000.0) as u32;
                let scaled_current = ((current_ma as f32) * (self.duty_cycle as f32 / 255.0)) as u32;
                PhysicsResult::Nominal { current_draw_ma: scaled_current }
            }
        }
    }
}

// ================= Virtual Button =================
pub struct VirtualButton {
    pub name: String,
    pub pin: u8,
    pub is_pressed: bool,
}

impl VirtualButton {
    pub fn new(name: String, pin: u8) -> Self {
        Self { name, pin, is_pressed: false }
    }

    pub fn toggle(&mut self) -> PinState {
        self.is_pressed = !self.is_pressed;
        if self.is_pressed { PinState::Low } else { PinState::High }
    }
}

// ================= Virtual Potentiometer =================
pub struct VirtualPotentiometer {
    pub name: String,
    pub pin: u8,
    pub wiper_position: f32, // 0.0 to 1.0
}

impl VirtualPotentiometer {
    pub fn new(name: String, pin: u8) -> Self {
        Self { name, pin, wiper_position: 0.5 }
    }

    pub fn set_wiper(&mut self, position: f32) {
        self.wiper_position = position.clamp(0.0, 1.0);
    }

    pub fn adc_value(&self) -> u16 {
        (self.wiper_position * 1023.0).round() as u16
    }
}

// ================= Virtual Servo =================
pub struct VirtualServo {
    pub name: String,
    pub pin: u8,
    pub angle_deg: u8,
}

impl VirtualServo {
    pub fn new(name: String, pin: u8) -> Self {
        Self { name, pin, angle_deg: 90 }
    }

    pub fn update_from_pwm(&mut self, pwm: u8) {
        // Map 0-255 PWM to 0-180 degrees
        self.angle_deg = ((pwm as f32 / 255.0) * 180.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_led_burnout_no_resistor() {
        let mut led = VirtualLed::new("Led".to_string(), 13, None);
        let res = led.evaluate(PinState::High, 0);
        assert!(matches!(res, PhysicsResult::BurnedOut { .. }));
        assert!(led.is_burned_out);
    }

    #[test]
    fn test_led_nominal() {
        let mut led = VirtualLed::new("Led".to_string(), 13, Some(220));
        let res = led.evaluate(PinState::High, 0);
        assert!(matches!(res, PhysicsResult::Nominal { current_draw_ma: 14 }));
        assert!(led.is_lit);
    }
}
