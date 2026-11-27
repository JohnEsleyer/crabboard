#include "Arduino.h"

const int POT_PIN = A0;
const int LED_PIN = 9;

void setup() {
    Serial.begin(9600);
    pinMode(LED_PIN, OUTPUT);
    Serial.println("Potentiometer PWM Dimmer Started.");
}

void loop_sketch() {
    int sensorVal = analogRead(POT_PIN);
    int brightness = map(sensorVal, 0, 1023, 0, 255);

    analogWrite(LED_PIN, brightness);

    Serial.print("ADC: ");
    Serial.print(sensorVal);
    Serial.print(" | PWM: ");
    Serial.println(brightness);

    delay(100);
}
