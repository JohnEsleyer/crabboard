#ifndef ARDUINO_H
#define ARDUINO_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdio.h>

#define LOW  0
#define HIGH 1

#define INPUT        0
#define OUTPUT       1
#define INPUT_PULLUP 2

#define A0 14
#define A1 15
#define A2 16
#define A3 17
#define A4 18
#define A5 19

#define min(a, b) ((a) < (b) ? (a) : (b))
#define max(a, b) ((a) > (b) ? (a) : (b))
#define constrain(amt, low, high) ((amt) < (low) ? (low) : ((amt) > (high) ? (high) : (amt)))

inline long map(long x, long in_min, long in_max, long out_min, long out_max) {
    if (in_max == in_min) return out_min;
    return (x - in_min) * (out_max - out_min) / (in_max - in_min) + out_min;
}

#ifdef __cplusplus
extern "C" {
#endif

// Core Rust FFI Bindings
void     crabboard_pin_mode(uint8_t pin, uint8_t mode);
void     crabboard_digital_write(uint8_t pin, uint8_t val);
uint8_t  crabboard_digital_read(uint8_t pin);
void     crabboard_analog_write(uint8_t pin, uint8_t duty_cycle);
uint16_t crabboard_analog_read(uint8_t pin);
void     crabboard_delay(uint32_t ms);
void     crabboard_delay_microseconds(uint32_t us);
uint64_t crabboard_millis(void);
uint64_t crabboard_micros(void);
void     crabboard_serial_write_str(const char* str);
void     crabboard_tone(uint8_t pin, uint16_t frequency_hz);
void     crabboard_no_tone(uint8_t pin);

// Arduino Standard Functions
inline void     pinMode(uint8_t pin, uint8_t mode) { crabboard_pin_mode(pin, mode); }
inline void     digitalWrite(uint8_t pin, uint8_t val) { crabboard_digital_write(pin, val); }
inline uint8_t  digitalRead(uint8_t pin) { return crabboard_digital_read(pin); }
inline void     analogWrite(uint8_t pin, int val) { crabboard_analog_write(pin, (uint8_t)constrain(val, 0, 255)); }
inline int      analogRead(uint8_t pin) { return (int)crabboard_analog_read(pin); }
inline void     delay(uint32_t ms) { crabboard_delay(ms); }
inline void     delayMicroseconds(uint32_t us) { crabboard_delay_microseconds(us); }
inline uint64_t millis(void) { return crabboard_millis(); }
inline uint64_t micros(void) { return crabboard_micros(); }
inline void     tone(uint8_t pin, unsigned int freq) { crabboard_tone(pin, (uint16_t)freq); }
inline void     noTone(uint8_t pin) { crabboard_no_tone(pin); }

// Sketch Entry Points
void setup(void);
void loop_sketch(void);

#ifdef __cplusplus
}

// C++ Serial Emulation Class
class HardwareSerial {
public:
    void begin(long baud) { (void)baud; }
    void print(const char* str) { crabboard_serial_write_str(str); }
    void print(int val) {
        char buf[32];
        snprintf(buf, sizeof(buf), "%d", val);
        crabboard_serial_write_str(buf);
    }
    void print(double val, int digits = 2) {
        char buf[32];
        char fmt[16];
        snprintf(fmt, sizeof(fmt), "%%.%df", digits);
        snprintf(buf, sizeof(buf), fmt, val);
        crabboard_serial_write_str(buf);
    }
    void println(const char* str) {
        crabboard_serial_write_str(str);
        crabboard_serial_write_str("\r\n");
    }
    void println(int val) {
        print(val);
        crabboard_serial_write_str("\r\n");
    }
    void println(double val, int digits = 2) {
        print(val, digits);
        crabboard_serial_write_str("\r\n");
    }
    void println(void) {
        crabboard_serial_write_str("\r\n");
    }
};

#if __cplusplus >= 201703L
inline HardwareSerial Serial;
#else
static HardwareSerial Serial;
#endif
#endif

#endif // ARDUINO_H
