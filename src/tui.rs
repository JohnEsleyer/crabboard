use crate::components::{VirtualButton, VirtualLed, VirtualPotentiometer, VirtualServo};
use crate::core::{PinMode, PinState, VirtualMcu};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{
        Block, BorderType, Borders, Cell, Gauge, List, ListItem, Paragraph, Row, Table, Wrap,
    },
    Frame,
};

pub struct TuiState {
    pub pot_pos: f32,
    pub btn_pressed: bool,
    pub active_warning: Option<String>,
}

pub fn render_ui(
    f: &mut Frame,
    mcu: &VirtualMcu,
    leds: &[VirtualLed],
    buttons: &[VirtualButton],
    pots: &[VirtualPotentiometer],
    servos: &[VirtualServo],
    state: &TuiState,
) {
    let size = f.area();

    // Vertical Root Layout: Header, Main Body, Footer Keybinds
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header bar
            Constraint::Min(15),   // Main viewport
            Constraint::Length(3), // Keybinds footer
        ])
        .split(size);

    render_header(f, chunks[0], mcu);
    render_body(f, chunks[1], mcu, leds, buttons, pots, servos, state);
    render_footer(f, chunks[2]);
}

fn render_header(f: &mut Frame, area: Rect, mcu: &VirtualMcu) {
    let total_current = mcu.total_current();
    let is_brownout = mcu.is_browned_out;

    let (status_text, status_color) = if is_brownout {
        ("⚡ BROWNOUT HALTED", Color::Red)
    } else if total_current > 160 {
        ("⚠️ HIGH CURRENT LOAD", Color::Yellow)
    } else {
        ("● NOMINAL", Color::Green)
    };

    let title_line = Line::from(vec![
        Span::styled("🦀 CrabBoard ", Style::default().fg(Color::Cyan).bold()),
        Span::styled(
            "⚡ Virtual ATmega328P Simulation Engine",
            Style::default().fg(Color::White),
        ),
        Span::raw(" │ Status: "),
        Span::styled(status_text, Style::default().fg(status_color).bold()),
        Span::raw(format!(" │ Load: {}mA / 200mA", total_current)),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));

    let header_para = Paragraph::new(title_line)
        .block(block)
        .alignment(Alignment::Left);

    f.render_widget(header_para, area);
}

fn render_body(
    f: &mut Frame,
    area: Rect,
    mcu: &VirtualMcu,
    leds: &[VirtualLed],
    buttons: &[VirtualButton],
    pots: &[VirtualPotentiometer],
    servos: &[VirtualServo],
    state: &TuiState,
) {
    // Split into Left (Pins & Components) and Right (Power & Serial)
    let main_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(48), Constraint::Percentage(52)])
        .split(area);

    let left_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(main_cols[0]);

    let right_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5), // Thermal Current Gauge
            Constraint::Length(4), // Health & Warnings
            Constraint::Min(7),    // Serial Monitor
        ])
        .split(main_cols[1]);

    render_pin_matrix(f, left_rows[0], mcu);
    render_components(f, left_rows[1], leds, buttons, pots, servos);
    render_power_gauge(f, right_rows[0], mcu);
    render_health_card(f, right_rows[1], state, mcu);
    render_serial_monitor(f, right_rows[2], mcu);
}

fn render_pin_matrix(f: &mut Frame, area: Rect, mcu: &VirtualMcu) {
    let header_cells = ["Pin", "Mode", "State", "PWM/ADC", "Current"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).bold()));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    // Active pins of interest: 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, A0 (14)
    let display_pins: [u8; 13] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
    let rows: Vec<Row> = display_pins
        .iter()
        .map(|pin| {
            let pin_name = if *pin >= 14 {
                format!("A{}", pin - 14)
            } else {
                format!("D{}", pin)
            };

            let mode_span = match mcu.pin_modes.get(pin).cloned().unwrap_or(PinMode::Input) {
                PinMode::Input => Span::styled("INPUT", Style::default().fg(Color::Gray)),
                PinMode::Output => Span::styled("OUTPUT", Style::default().fg(Color::Cyan)),
                PinMode::InputPullup => {
                    Span::styled("PULLUP", Style::default().fg(Color::LightBlue))
                }
            };

            let state_span = match mcu.pin_states.get(pin).cloned().unwrap_or(PinState::Low) {
                PinState::High => {
                    Span::styled("HIGH", Style::default().fg(Color::Green).bold())
                }
                PinState::Low => Span::styled("LOW", Style::default().fg(Color::DarkGray)),
            };

            let extra_val = if *pin >= 14 {
                format!("ADC: {}", mcu.pin_analog_in.get(pin).unwrap_or(&0))
            } else {
                let pwm = mcu.pin_pwm.get(pin).cloned().unwrap_or(0);
                if pwm > 0 {
                    format!("PWM: {}", pwm)
                } else {
                    "-".to_string()
                }
            };

            let current_ma = mcu.pin_current_draw.get(pin).cloned().unwrap_or(0);
            let current_color = if current_ma > 30 {
                Color::Red
            } else if current_ma > 0 {
                Color::Yellow
            } else {
                Color::DarkGray
            };

            Row::new(vec![
                Cell::from(pin_name),
                Cell::from(mode_span),
                Cell::from(state_span),
                Cell::from(extra_val),
                Cell::from(Span::styled(
                    format!("{}mA", current_ma),
                    Style::default().fg(current_color),
                )),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Length(9),
            Constraint::Length(7),
            Constraint::Length(10),
            Constraint::Length(8),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 📌 ATmega328P Pin Matrix "),
    );

    f.render_widget(table, area);
}

fn render_components(
    f: &mut Frame,
    area: Rect,
    leds: &[VirtualLed],
    buttons: &[VirtualButton],
    pots: &[VirtualPotentiometer],
    servos: &[VirtualServo],
) {
    let mut items: Vec<ListItem> = Vec::new();

    for led in leds {
        let (icon, desc, color) = if led.is_burned_out {
            ("💥", "BURNED OUT (Magic Smoke)", Color::Red)
        } else if led.is_lit {
            ("💡", "LIT (Nominal)", Color::Green)
        } else {
            ("⚪", "OFF", Color::DarkGray)
        };

        items.push(ListItem::new(Line::from(vec![
            Span::raw(format!("{} LED '{}' (Pin {}): ", icon, led.name, led.pin)),
            Span::styled(desc, Style::default().fg(color).bold()),
            Span::raw(format!(
                " [{}Ω, PWM: {}]",
                led.resistor_ohms.unwrap_or(0),
                led.duty_cycle
            )),
        ])));
    }

    for btn in buttons {
        let (icon, state_text) = if btn.is_pressed {
            ("⬇️", "PRESSED (Low)")
        } else {
            ("⬆️", "RELEASED (High)")
        };
        items.push(ListItem::new(Line::from(vec![
            Span::raw(format!(
                "{} Button '{}' (Pin {}): ",
                icon, btn.name, btn.pin
            )),
            Span::styled(state_text, Style::default().fg(Color::Yellow).bold()),
        ])));
    }

    for pot in pots {
        let fill = (pot.wiper_position * 10.0).round() as usize;
        let fill = fill.min(10);
        let meter = format!("[{}{}]", "█".repeat(fill), "░".repeat(10 - fill));
        items.push(ListItem::new(Line::from(vec![
            Span::raw(format!(
                "🎚 Pot '{}' (A{}): {} ",
                pot.name,
                pot.pin - 14,
                meter
            )),
            Span::styled(
                format!(
                    "{:.0}% (ADC: {})",
                    pot.wiper_position * 100.0,
                    pot.adc_value()
                ),
                Style::default().fg(Color::Cyan),
            ),
        ])));
    }

    for servo in servos {
        items.push(ListItem::new(Line::from(vec![
            Span::raw(format!(
                "📐 Servo '{}' (Pin {}): ",
                servo.name, servo.pin
            )),
            Span::styled(
                format!("{}°", servo.angle_deg),
                Style::default().fg(Color::Magenta).bold(),
            ),
        ])));
    }

    if items.is_empty() {
        items.push(ListItem::new(Span::styled(
            "No components declared in circuit.spec",
            Style::default().fg(Color::DarkGray),
        )));
    }

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 🔌 Active Circuit Components "),
    );

    f.render_widget(list, area);
}

fn render_power_gauge(f: &mut Frame, area: Rect, mcu: &VirtualMcu) {
    let total = mcu.total_current();
    let ratio = (total as f64 / 200.0).clamp(0.0, 1.0);

    let gauge_color = if mcu.is_browned_out {
        Color::Red
    } else if ratio > 0.8 {
        Color::LightRed
    } else if ratio > 0.6 {
        Color::Yellow
    } else {
        Color::Green
    };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" ⚡ Thermal Current Budget (200mA Max) "),
        )
        .gauge_style(Style::default().fg(gauge_color).bg(Color::DarkGray))
        .ratio(ratio)
        .label(format!("{}mA / 200mA (ATmega328P)", total));

    f.render_widget(gauge, area);
}

fn render_health_card(f: &mut Frame, area: Rect, state: &TuiState, mcu: &VirtualMcu) {
    let (icon, msg, color) = if mcu.is_browned_out {
        (
            "💥",
            "CRITICAL: MCU BROWNED OUT! Overcurrent triggered thermal halt.".to_string(),
            Color::Red,
        )
    } else if let Some(w) = &state.active_warning {
        ("⚠️", w.clone(), Color::Yellow)
    } else {
        (
            "✅",
            "Nominal: All component currents within safe operating tolerances.".to_string(),
            Color::Green,
        )
    };

    let p = Paragraph::new(Line::from(vec![
        Span::raw(format!("{} ", icon)),
        Span::styled(msg, Style::default().fg(color).bold()),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 🛡️ Heuristics & Protection "),
    )
    .wrap(Wrap { trim: true });

    f.render_widget(p, area);
}

fn render_serial_monitor(f: &mut Frame, area: Rect, mcu: &VirtualMcu) {
    let max_lines = area.height.saturating_sub(2) as usize;
    let logs = &mcu.serial_buffer;
    let start_idx = logs.len().saturating_sub(max_lines);

    let items: Vec<ListItem> = logs[start_idx..]
        .iter()
        .map(|line| {
            let clean = line.replace('\r', "").replace('\n', "");
            ListItem::new(Line::from(vec![
                Span::styled(">", Style::default().fg(Color::DarkGray)),
                Span::raw(" "),
                Span::styled(clean, Style::default().fg(Color::White)),
            ]))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 📟 Serial Telemetry Monitor (9600 Baud) "),
    );

    f.render_widget(list, area);
}

fn render_footer(f: &mut Frame, area: Rect) {
    let keys = Line::from(vec![
        Span::styled(" [SPACE] ", Style::default().fg(Color::Cyan).bold()),
        Span::raw("Toggle Button  "),
        Span::styled(" [←/→] ", Style::default().fg(Color::Cyan).bold()),
        Span::raw("Adjust Potentiometer  "),
        Span::styled(" [Q/ESC] ", Style::default().fg(Color::Red).bold()),
        Span::raw("Safe Exit"),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));

    let footer = Paragraph::new(keys).block(block).alignment(Alignment::Center);
    f.render_widget(footer, area);
}
