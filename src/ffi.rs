use crate::core::{PinMode, PinState, VirtualMcu};
use std::ffi::CStr;
use std::os::raw::c_char;
use std::sync::{Arc, Mutex};

lazy_static::lazy_static! {
    pub static ref GLOBAL_MCU: Arc<Mutex<Option<VirtualMcu>>> = Arc::new(Mutex::new(None));
}

#[no_mangle]
pub extern "C" fn crabboard_pin_mode(pin: u8, mode: u8) {
    let m = match mode {
        0 => PinMode::Input,
        1 => PinMode::Output,
        2 => PinMode::InputPullup,
        _ => PinMode::Input,
    };
    if let Ok(mut guard) = GLOBAL_MCU.lock() {
        if let Some(mcu) = guard.as_mut() {
            mcu.pin_mode(pin, m);
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_digital_write(pin: u8, val: u8) {
    let state = if val == 1 { PinState::High } else { PinState::Low };
    if let Ok(mut guard) = GLOBAL_MCU.lock() {
        if let Some(mcu) = guard.as_mut() {
            mcu.digital_write(pin, state);
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_digital_read(pin: u8) -> u8 {
    if let Ok(guard) = GLOBAL_MCU.lock() {
        if let Some(mcu) = guard.as_ref() {
            return mcu.digital_read(pin) as u8;
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn crabboard_analog_write(pin: u8, duty: u8) {
    if let Ok(mut guard) = GLOBAL_MCU.lock() {
        if let Some(mcu) = guard.as_mut() {
            mcu.analog_write(pin, duty);
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_analog_read(pin: u8) -> u16 {
    if let Ok(guard) = GLOBAL_MCU.lock() {
        if let Some(mcu) = guard.as_ref() {
            return mcu.analog_read(pin);
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn crabboard_delay(ms: u32) {
    if let Ok(mut guard) = GLOBAL_MCU.lock() {
        if let Some(mcu) = guard.as_mut() {
            mcu.delay(ms as u64);
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
}

#[no_mangle]
pub extern "C" fn crabboard_delay_microseconds(us: u32) {
    std::thread::sleep(std::time::Duration::from_micros(us as u64));
}

#[no_mangle]
pub extern "C" fn crabboard_millis() -> u64 {
    if let Ok(guard) = GLOBAL_MCU.lock() {
        if let Some(mcu) = guard.as_ref() {
            return mcu.millis();
        }
    }
    0
}

#[no_mangle]
pub extern "C" fn crabboard_micros() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_micros() as u64
}

#[no_mangle]
pub extern "C" fn crabboard_serial_write_str(s: *const c_char) {
    if s.is_null() { return; }
    let c_str = unsafe { CStr::from_ptr(s) };
    if let Ok(slice) = c_str.to_str() {
        if let Ok(mut guard) = GLOBAL_MCU.lock() {
            if let Some(mcu) = guard.as_mut() {
                mcu.write_serial(slice);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn crabboard_tone(_pin: u8, _frequency_hz: u16) {}

#[no_mangle]
pub extern "C" fn crabboard_no_tone(_pin: u8) {}

// C++ Sketch Entrypoints
extern "C" {
    pub fn setup();
    pub fn loop_sketch();
}
