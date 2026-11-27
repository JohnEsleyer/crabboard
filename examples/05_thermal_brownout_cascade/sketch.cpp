#include "Arduino.h"

void setup() {
    Serial.begin(9600);
    Serial.println("Initiating high-current cascade test...");
    for (int p = 3; p <= 9; p++) {
        pinMode(p, OUTPUT);
    }
}

void loop_sketch() {
    for (int p = 3; p <= 9; p++) {
        Serial.print("Energizing Pin ");
        Serial.println(p);
        digitalWrite(p, HIGH);
        delay(400);
    }
    delay(1000);
}
