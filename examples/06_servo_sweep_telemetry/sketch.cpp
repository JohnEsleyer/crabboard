#include "Arduino.h"

const int SERVO_PIN = 9;

void setup() {
    Serial.begin(9600);
    pinMode(SERVO_PIN, OUTPUT);
    Serial.println("Servo sweeping active: 0 -> 180 degrees.");
}

void loop_sketch() {
    for (int pos = 0; pos <= 180; pos += 15) {
        int pwm_val = map(pos, 0, 180, 0, 255);
        analogWrite(SERVO_PIN, pwm_val);
        Serial.print("Target Position: ");
        Serial.print(pos);
        Serial.println(" deg");
        delay(100);
    }

    for (int pos = 180; pos >= 0; pos -= 15) {
        int pwm_val = map(pos, 0, 180, 0, 255);
        analogWrite(SERVO_PIN, pwm_val);
        Serial.print("Target Position: ");
        Serial.print(pos);
        Serial.println(" deg");
        delay(100);
    }
}
