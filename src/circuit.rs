use pest::Parser;
use pest_derive::Parser;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[grammar = "circuit.pest"]
pub struct CircuitParser;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ComponentKind {
    Led,
    RgbLed,
    Button,
    Potentiometer,
    Servo,
    Buzzer,
}

#[derive(Debug, Clone)]
pub struct Component {
    pub name: String,
    pub kind: ComponentKind,
    pub pins: Vec<u8>,
    pub resistor_ohms: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct CircuitSpec {
    pub mcu_name: String,
    pub components: Vec<Component>,
}

pub fn parse_resistor_ohms(val_str: &str) -> Result<u32, String> {
    let clean = val_str.trim().trim_end_matches('Ω').trim_end_matches('R');
    if let Some(rest) = clean.strip_suffix('k') {
        let base: f32 = rest.parse().map_err(|e| format!("Invalid resistor value: {}", e))?;
        Ok((base * 1000.0) as u32)
    } else if let Some(rest) = clean.strip_suffix('M') {
        let base: f32 = rest.parse().map_err(|e| format!("Invalid resistor value: {}", e))?;
        Ok((base * 1_000_000.0) as u32)
    } else {
        clean.parse::<u32>().map_err(|e| format!("Invalid resistor integer: {}", e))
    }
}

impl CircuitSpec {
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let content = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read circuit spec file {:?}: {}", path.as_ref(), e))?;
        Self::parse_spec(&content)
    }

    pub fn parse_spec(input: &str) -> Result<Self, String> {
        let pairs = CircuitParser::parse(Rule::circuit_file, input)
            .map_err(|e| format!("Syntax Error in circuit.spec:\n{}", e))?;

        let mut mcu_name = String::from("ArduinoUno");
        let mut components = Vec::new();

        for pair in pairs {
            for inner in pair.into_inner() {
                if let Rule::statement = inner.as_rule() {
                    let stmt = inner.into_inner().next().unwrap();
                    match stmt.as_rule() {
                        Rule::mcu_decl => {
                            let id = stmt.into_inner().next().unwrap();
                            mcu_name = id.as_str().to_string();
                        }
                        Rule::component_decl => {
                            let mut parts = stmt.into_inner();
                            let kind_rule = parts.next().unwrap();
                            let id_rule = parts.next().unwrap();
                            let conn_rule = parts.next().unwrap();
                            let resistor_rule = parts.next();

                            let kind = match kind_rule.as_str() {
                                "LED" => ComponentKind::Led,
                                "RGB_LED" => ComponentKind::RgbLed,
                                "BUTTON" => ComponentKind::Button,
                                "POTENTIOMETER" => ComponentKind::Potentiometer,
                                "SERVO" => ComponentKind::Servo,
                                "BUZZER" => ComponentKind::Buzzer,
                                other => return Err(format!("Unknown component: {}", other)),
                            };

                            let name = id_rule.as_str().to_string();
                            let mut pins = Vec::new();

                            match conn_rule.as_rule() {
                                Rule::single_pin => {
                                    let target_pair = conn_rule.into_inner().next().unwrap();
                                    let pin_token = target_pair.as_str();
                                    let pin_num: u8 = if let Some(stripped) = pin_token.strip_prefix('A') {
                                        14 + stripped.parse::<u8>().map_err(|_| "Invalid analog pin")?
                                    } else {
                                        let num_str = target_pair.into_inner().next().unwrap().as_str();
                                        num_str.parse().map_err(|_| "Invalid pin number")?
                                    };
                                    pins.push(pin_num);
                                }
                                Rule::pins_spec => {
                                    for p in conn_rule.into_inner() {
                                        let num: u8 = p.as_str().parse().map_err(|_| "Invalid pin in pins()")?;
                                        pins.push(num);
                                    }
                                }
                                _ => {}
                            }

                            let resistor_ohms = if let Some(res) = resistor_rule {
                                let val_str = res.into_inner().next().unwrap().as_str();
                                Some(parse_resistor_ohms(val_str)?)
                            } else {
                                None
                            };

                            components.push(Component {
                                name,
                                kind,
                                pins,
                                resistor_ohms,
                            });
                        }
                        _ => {}
                    }
                }
            }
        }

        // Validate pin collisions
        let mut used_pins = HashSet::new();
        for comp in &components {
            for pin in &comp.pins {
                if !used_pins.insert(*pin) {
                    return Err(format!("💥 Pin Conflict: Multiple components claim pin {}", pin));
                }
            }
        }

        Ok(CircuitSpec { mcu_name, components })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_resistor_ohms() {
        assert_eq!(parse_resistor_ohms("220R").unwrap(), 220);
        assert_eq!(parse_resistor_ohms("330").unwrap(), 330);
        assert_eq!(parse_resistor_ohms("10k").unwrap(), 10000);
        assert_eq!(parse_resistor_ohms("1M").unwrap(), 1000000);
        assert_eq!(parse_resistor_ohms("220Ω").unwrap(), 220);
    }

    #[test]
    fn test_parse_spec_valid() {
        let spec_str = r#"
            MCU ArduinoUno
            LED StatusLed -> pin(13) [resistor: 220R]
            BUTTON Btn -> pin(2)
            POTENTIOMETER Dial -> A0
            SERVO Motor -> pin(9)
        "#;
        let spec = CircuitSpec::parse_spec(spec_str).unwrap();
        assert_eq!(spec.mcu_name, "ArduinoUno");
        assert_eq!(spec.components.len(), 4);
        assert_eq!(spec.components[0].name, "StatusLed");
        assert_eq!(spec.components[0].pins, vec![13]);
        assert_eq!(spec.components[0].resistor_ohms, Some(220));
        assert_eq!(spec.components[2].pins, vec![14]); // A0 -> 14
    }

    #[test]
    fn test_pin_conflict() {
        let spec_str = r#"
            MCU ArduinoUno
            LED Led1 -> pin(13)
            LED Led2 -> pin(13)
        "#;
        let res = CircuitSpec::parse_spec(spec_str);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("Pin Conflict"));
    }
}
