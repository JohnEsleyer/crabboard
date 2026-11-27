# 03 - Potentiometer ADC to PWM Dimmer

Simulates analog voltage acquisition via a 10-bit ADC channel (`0 - 1023`), mapping the input range directly to timer PWM duty cycle (`0 - 255`) driving an LED.

### Running the Example
```bash
SKETCH_PATH=examples/03_potentiometer_pwm_dimmer/sketch.cpp cargo run -- --circuit examples/03_potentiometer_pwm_dimmer/circuit.spec
```

### Controls
* Press **`[Left Arrow]`** to decrease potentiometer resistance.
* Press **`[Right Arrow]`** to increase potentiometer resistance.
* Observe the changing PWM duty cycle and corresponding current draw.
