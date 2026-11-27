# 01 - Blink & Magic Smoke Burnout

This example demonstrates CrabBoard's **Magic Smoke Heuristic**. An LED connected directly across 5V without an in-series resistor draws excessive current ($I = \frac{5.0V - 1.8V}{R_{internal}} \approx 320\text{mA}$).

### Wiring Diagram
```text
(Pin 13) ─────────► [LED Anode]
                    [LED Cathode] ──► (GND)
(NO RESISTOR!)
```

### Running the Example
```bash
SKETCH_PATH=examples/01_blink_and_burnout/sketch.cpp cargo run -- --circuit examples/01_blink_and_burnout/circuit.spec
```

### Expected Behavior
1. As soon as the sketch sets `pin 13` to `HIGH`, the physics engine intercepts the excessive current.
2. A critical heuristic alert is issued:
   `💥 POP! StatusLed on Pin 13 had no current-limiting resistor! Excess current destroyed diode.`
3. The LED becomes permanently `💥 [BURNED OUT]` and will no longer light up.
