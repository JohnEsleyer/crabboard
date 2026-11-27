use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinState {
    Low = 0,
    High = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinMode {
    Input,
    Output,
    InputPullup,
}

#[derive(Debug, Clone)]
pub enum SimulationEvent {
    PinStateChanged { pin: u8, state: PinState },
    PwmChanged { pin: u8, duty: u8 },
    PinModeChanged { pin: u8, mode: PinMode },
    BrownoutTriggered { total_ma: u32 },
    SerialOutput { text: String },
}

pub struct VirtualMcu {
    pub pin_modes: HashMap<u8, PinMode>,
    pub pin_states: HashMap<u8, PinState>,
    pub pin_pwm: HashMap<u8, u8>,
    pub pin_analog_in: HashMap<u8, u16>,
    pub pin_current_draw: HashMap<u8, u32>,
    pub is_browned_out: bool,
    current_time_ms: u64,
    pub serial_buffer: Vec<String>,
    event_subscribers: Vec<Box<dyn Fn(&mut VirtualMcu, &SimulationEvent) + Send>>,
}

impl VirtualMcu {
    pub fn new() -> Self {
        let mut pin_states = HashMap::new();
        let mut pin_modes = HashMap::new();
        let mut pin_pwm = HashMap::new();
        let mut pin_analog_in = HashMap::new();
        let mut pin_current_draw = HashMap::new();

        for pin in 0..=19 {
            pin_states.insert(pin, PinState::Low);
            pin_modes.insert(pin, PinMode::Input);
            pin_pwm.insert(pin, 0);
            pin_analog_in.insert(pin, 0);
            pin_current_draw.insert(pin, 0);
        }

        Self {
            pin_modes,
            pin_states,
            pin_pwm,
            pin_analog_in,
            pin_current_draw,
            is_browned_out: false,
            current_time_ms: 0,
            serial_buffer: Vec::new(),
            event_subscribers: Vec::new(),
        }
    }

    pub fn subscribe<F>(&mut self, callback: F)
    where
        F: Fn(&mut VirtualMcu, &SimulationEvent) + Send + 'static,
    {
        self.event_subscribers.push(Box::new(callback));
    }

    pub fn emit(&mut self, event: SimulationEvent) {
        let subs = std::mem::take(&mut self.event_subscribers);
        for sub in &subs {
            sub(self, &event);
        }
        self.event_subscribers = subs;
    }

    pub fn pin_mode(&mut self, pin: u8, mode: PinMode) {
        self.pin_modes.insert(pin, mode);
        if mode == PinMode::InputPullup {
            self.pin_states.insert(pin, PinState::High);
        }
        self.emit(SimulationEvent::PinModeChanged { pin, mode });
    }

    pub fn digital_write(&mut self, pin: u8, state: PinState) {
        if self.is_browned_out { return; }
        self.pin_states.insert(pin, state);
        self.emit(SimulationEvent::PinStateChanged { pin, state });
    }

    pub fn analog_write(&mut self, pin: u8, duty: u8) {
        if self.is_browned_out { return; }
        self.pin_pwm.insert(pin, duty);
        let state = if duty > 0 { PinState::High } else { PinState::Low };
        self.pin_states.insert(pin, state);
        self.emit(SimulationEvent::PwmChanged { pin, duty });
    }

    // Heuristic: Floating Pin Noise
    pub fn digital_read(&self, pin: u8) -> PinState {
        if self.is_browned_out { return PinState::Low; }
        match self.pin_modes.get(&pin) {
            Some(PinMode::Input) => {
                let noise = (std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .subsec_nanos() % 7) == 0;
                if noise { PinState::High } else { PinState::Low }
            }
            Some(PinMode::InputPullup) | Some(PinMode::Output) => {
                *self.pin_states.get(&pin).unwrap_or(&PinState::Low)
            }
            None => PinState::Low,
        }
    }

    pub fn analog_read(&self, pin: u8) -> u16 {
        if self.is_browned_out { return 0; }
        *self.pin_analog_in.get(&pin).unwrap_or(&0)
    }

    pub fn set_analog_input(&mut self, pin: u8, val: u16) {
        self.pin_analog_in.insert(pin, val);
    }

    pub fn write_serial(&mut self, s: &str) {
        self.serial_buffer.push(s.to_string());
        if self.serial_buffer.len() > 100 {
            self.serial_buffer.remove(0);
        }
        self.emit(SimulationEvent::SerialOutput { text: s.to_string() });
    }

    // Heuristic: Thermal Budget Brownout (ATmega328P 200mA limit)
    pub fn update_pin_current(&mut self, pin: u8, ma: u32) {
        self.pin_current_draw.insert(pin, ma);
        let total: u32 = self.pin_current_draw.values().sum();
        if total > 200 {
            self.is_browned_out = true;
            self.emit(SimulationEvent::BrownoutTriggered { total_ma: total });
        }
    }

    pub fn total_current(&self) -> u32 {
        self.pin_current_draw.values().sum()
    }

    pub fn delay(&mut self, ms: u64) {
        self.current_time_ms += ms;
    }

    pub fn millis(&self) -> u64 {
        self.current_time_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brownout() {
        let mut mcu = VirtualMcu::new();
        mcu.update_pin_current(3, 100);
        assert!(!mcu.is_browned_out);
        mcu.update_pin_current(4, 105);
        assert!(mcu.is_browned_out);
        assert_eq!(mcu.total_current(), 205);
    }
}
