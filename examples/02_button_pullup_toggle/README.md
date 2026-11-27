# 02 - Pushbutton Pull-Up & State Toggle

Demonstrates internal pull-up resistor configuration (`INPUT_PULLUP`). The input pin defaults to `HIGH` when the button is open and transitions to `LOW` when pressed to Ground.

### Wiring Diagram
```text
(Pin 13) ──[ 220Ω ]──► [LED] ──► (GND)
(Pin 2)  ────────────► [Pushbutton] ──► (GND)
```

### Running the Example
```bash
SKETCH_PATH=examples/02_button_pullup_toggle/sketch.cpp cargo run -- --circuit examples/02_button_pullup_toggle/circuit.spec
```

### Controls
* Tap **`[SPACE]`** to toggle the virtual push-button.
* Watch the live Serial Monitor report toggle events.
