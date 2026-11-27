mod circuit;
mod components;
mod core;
mod ffi;
mod tui;

use circuit::{CircuitSpec, ComponentKind};
use clap::Parser;
use components::{PhysicsResult, VirtualButton, VirtualLed, VirtualPotentiometer, VirtualServo};
use core::VirtualMcu;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ffi::{loop_sketch, setup, GLOBAL_MCU};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::stdout;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(author, version, about = "CrabBoard Virtual Arduino Engine", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "circuit.spec")]
    circuit: String,

    #[arg(long, default_value_t = false)]
    headless: bool,

    #[arg(long, default_value_t = 0)]
    max_ticks: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let spec =
        CircuitSpec::load_from_file(&args.circuit).expect("Failed to load circuit specification");

    // Populate component collections from spec
    let mut leds: Vec<VirtualLed> = Vec::new();
    let mut buttons: Vec<VirtualButton> = Vec::new();
    let mut pots: Vec<VirtualPotentiometer> = Vec::new();
    let mut servos: Vec<VirtualServo> = Vec::new();

    for comp in &spec.components {
        match comp.kind {
            ComponentKind::Led => {
                leds.push(VirtualLed::new(
                    comp.name.clone(),
                    comp.pins[0],
                    comp.resistor_ohms,
                ));
            }
            ComponentKind::Button => {
                buttons.push(VirtualButton::new(comp.name.clone(), comp.pins[0]));
            }
            ComponentKind::Potentiometer => {
                pots.push(VirtualPotentiometer::new(comp.name.clone(), comp.pins[0]));
            }
            ComponentKind::Servo => {
                servos.push(VirtualServo::new(comp.name.clone(), comp.pins[0]));
            }
            _ => {}
        }
    }

    let leds_arc = Arc::new(Mutex::new(leds));
    let last_warning = Arc::new(Mutex::new(None::<String>));

    // Initialize Virtual MCU
    let mut mcu = VirtualMcu::new();

    let leds_hook = Arc::clone(&leds_arc);
    let warn_hook = Arc::clone(&last_warning);

    // Wire physics simulation callbacks.
    // The subscriber receives `(&mut VirtualMcu, &SimulationEvent)` and can call
    // m.update_pin_current() directly — no re-entrant GLOBAL_MCU lock needed.
    mcu.subscribe(move |m, evt| match evt {
        core::SimulationEvent::PinStateChanged { pin, state } => {
            let mut list = leds_hook.lock().unwrap();
            for led in list.iter_mut() {
                if led.pin == *pin {
                    match led.evaluate(*state, 0) {
                        PhysicsResult::BurnedOut { reason } => {
                            *warn_hook.lock().unwrap() = Some(reason);
                        }
                        PhysicsResult::Nominal { current_draw_ma } => {
                            m.update_pin_current(*pin, current_draw_ma);
                        }
                    }
                }
            }
        }
        core::SimulationEvent::PwmChanged { pin, duty } => {
            let mut list = leds_hook.lock().unwrap();
            for led in list.iter_mut() {
                if led.pin == *pin {
                    match led.evaluate(core::PinState::High, *duty) {
                        PhysicsResult::BurnedOut { reason } => {
                            *warn_hook.lock().unwrap() = Some(reason);
                        }
                        PhysicsResult::Nominal { current_draw_ma } => {
                            m.update_pin_current(*pin, current_draw_ma);
                        }
                    }
                }
            }
        }
        core::SimulationEvent::BrownoutTriggered { total_ma } => {
            *warn_hook.lock().unwrap() = Some(format!(
                "💥 BROWNOUT! Drawn: {}mA (Exceeded 200mA ATmega328P thermal budget).",
                total_ma
            ));
        }
        _ => {}
    });

    *GLOBAL_MCU.lock().unwrap() = Some(mcu);

    // Call sketch setup()
    unsafe {
        setup();
    }

    let running = Arc::new(Mutex::new(true));
    let running_firmware = Arc::clone(&running);

    // C++ Firmware Execution Thread
    let firmware_handle = std::thread::spawn(move || {
        while *running_firmware.lock().unwrap() {
            unsafe {
                loop_sketch();
            }
        }
    });

    // Headless mode for CI/testing
    if args.headless {
        let mut ticks = 0u64;
        loop {
            std::thread::sleep(Duration::from_millis(50));
            ticks += 1;
            if args.max_ticks > 0 && ticks >= args.max_ticks {
                break;
            }
        }
        *running.lock().unwrap() = false;
        firmware_handle.join().unwrap();
        return Ok(());
    }

    // Terminal Initialisation — alternate screen, raw mode
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut state = tui::TuiState {
        pot_pos: 0.5,
        btn_pressed: false,
        active_warning: None,
    };

    // Update servo angles from PWM before each frame
    while *running.lock().unwrap() {
        if let Some(w) = last_warning.lock().unwrap().take() {
            state.active_warning = Some(w);
        }

        // Update servo angles from live PWM values
        if let Ok(guard) = GLOBAL_MCU.lock() {
            if let Some(mcu_ref) = guard.as_ref() {
                for servo in servos.iter_mut() {
                    let pwm_val = *mcu_ref.pin_pwm.get(&servo.pin).unwrap_or(&0);
                    servo.update_from_pwm(pwm_val);
                }
            }
        }

        // Draw Ratatui Frame
        terminal.draw(|f| {
            if let Ok(guard) = GLOBAL_MCU.lock() {
                if let Some(mcu_ref) = guard.as_ref() {
                    let leds_guard = leds_arc.lock().unwrap();
                    tui::render_ui(f, mcu_ref, &leds_guard, &buttons, &pots, &servos, &state);
                }
            }
        })?;

        // Process Interactive Input
        if event::poll(Duration::from_millis(30))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char(' ') => {
                            if let Some(first_btn) = buttons.first_mut() {
                                let new_pin_state = first_btn.toggle();
                                state.btn_pressed = first_btn.is_pressed;
                                if let Ok(mut g) = GLOBAL_MCU.lock() {
                                    if let Some(m) = g.as_mut() {
                                        m.digital_write(first_btn.pin, new_pin_state);
                                    }
                                }
                            }
                        }
                        KeyCode::Left => {
                            state.pot_pos = (state.pot_pos - 0.05).clamp(0.0, 1.0);
                            if let Some(first_pot) = pots.first_mut() {
                                first_pot.set_wiper(state.pot_pos);
                                if let Ok(mut g) = GLOBAL_MCU.lock() {
                                    if let Some(m) = g.as_mut() {
                                        m.set_analog_input(first_pot.pin, first_pot.adc_value());
                                    }
                                }
                            }
                        }
                        KeyCode::Right => {
                            state.pot_pos = (state.pot_pos + 0.05).clamp(0.0, 1.0);
                            if let Some(first_pot) = pots.first_mut() {
                                first_pot.set_wiper(state.pot_pos);
                                if let Ok(mut g) = GLOBAL_MCU.lock() {
                                    if let Some(m) = g.as_mut() {
                                        m.set_analog_input(first_pot.pin, first_pot.adc_value());
                                    }
                                }
                            }
                        }
                        KeyCode::Char('q') | KeyCode::Esc => {
                            *running.lock().unwrap() = false;
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    firmware_handle.join().unwrap();

    // Clean Terminal Teardown
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    println!("🦀 CrabBoard Engine exited safely.");
    Ok(())
}
