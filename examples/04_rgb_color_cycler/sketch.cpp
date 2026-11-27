#include "Arduino.h"

const int RED_PIN = 9;
const int GREEN_PIN = 10;
const int BLUE_PIN = 11;

void setup() {
    Serial.begin(9600);
    pinMode(RED_PIN, OUTPUT);
    pinMode(GREEN_PIN, OUTPUT);
    pinMode(BLUE_PIN, OUTPUT);
    Serial.println("RGB Color Mixer Active.");
}

void loop_sketch() {
    for (int r = 0; r <= 255; r += 85) {
        for (int g = 0; g <= 255; g += 85) {
            for (int b = 0; b <= 255; b += 85) {
                analogWrite(RED_PIN, r);
                analogWrite(GREEN_PIN, g);
                analogWrite(BLUE_PIN, b);
                delay(120);
            }
        }
    }
}
