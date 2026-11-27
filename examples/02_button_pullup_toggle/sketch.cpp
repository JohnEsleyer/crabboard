#include "Arduino.h"

const int LED_PIN = 13;
const int BTN_PIN = 2;

int lastBtnState = HIGH;
bool ledState = false;

void setup() {
    Serial.begin(9600);
    pinMode(LED_PIN, OUTPUT);
    pinMode(BTN_PIN, INPUT_PULLUP);
    Serial.println("System Ready: Press button to toggle LED.");
}

void loop_sketch() {
    int reading = digitalRead(BTN_PIN);

    // Active-LOW trigger on button press
    if (reading == LOW && lastBtnState == HIGH) {
        ledState = !ledState;
        digitalWrite(LED_PIN, ledState ? HIGH : LOW);
        Serial.print("Toggle Event! LED is now: ");
        Serial.println(ledState ? "ON" : "OFF");
    }

    lastBtnState = reading;
    delay(40);
}
