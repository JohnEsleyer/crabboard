# 05 - Thermal Budget Brownout Cascade

Simulates total current capacity constraints on the ATmega328P. When cumulative current across all output pins exceeds **200mA**, the internal voltage regulator drops out, triggering a brownout and halting the processor.

### Running the Example
```bash
SKETCH_PATH=examples/05_thermal_brownout_cascade/sketch.cpp cargo run -- --circuit examples/05_thermal_brownout_cascade/circuit.spec
```

### Expected Behavior
* As each LED turns on, current rises in increments of ~32mA.
* Upon energizing Pin 9, total current hits **224mA**.
* The core emits `SimulationEvent::BrownoutTriggered`, Halts the MCU, and changes the dashboard state to `⚡ [BROWNOUT - MCU HALTED]`.
