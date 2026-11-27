#include "Arduino.h"

const int LED_PIN = 13;

void setup() {
    Serial.begin(9600);
    Serial.println("Starting blink test without resistor...");
    pinMode(LED_PIN, OUTPUT);
}

void loop_sketch() {
    Serial.println("Setting Pin 13 HIGH...");
    digitalWrite(LED_PIN, HIGH);
    delay(500);

    Serial.println("Setting Pin 13 LOW...");
    digitalWrite(LED_PIN, LOW);
    delay(500);
}
