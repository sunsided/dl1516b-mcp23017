# DL1416 display on an Arduino MKR WiFi 1010

Firmware that scrolls text across a DL1416, a four-character LED display from the 1970s. An MCP23017
I/O expander (Waveshare board) connects it to the MKR through I2C.

## Wiring

| MKR WiFi 1010 | MCP23017 board |
|---------------|----------------|
| VCC (3.3 V)   | VCC            |
| GND           | GND            |
| D11           | SDA            |
| D12           | SCL            |

| DL1416 pin | Signal | Connect to   |
|------------|--------|--------------|
| 1          | D5     | MCP23017 PA6 |
| 2          | D4     | MCP23017 PA5 |
| 3          | D0     | MCP23017 PA1 |
| 4          | D1     | MCP23017 PA2 |
| 5          | D2     | MCP23017 PA3 |
| 6          | D3     | MCP23017 PA4 |
| 7          | /CE    | MCP23017 PB4 |
| 8          | /WR    | MCP23017 PB3 |
| 9          | /CU    | MCP23017 PB5 |
| 10         | A0     | MCP23017 PB1 |
| 11         | A1     | MCP23017 PB2 |
| 12 to 17   | unused |              |
| 18         | V+     | MKR 5V       |
| 19         | V-     | MKR GND      |
| 20         | D6     | MCP23017 PA7 |

With the lenses facing you and the lettering readable, pin 1 is at the bottom left, pin 10 at the
bottom right, pin 11 at the top right and pin 20 at the top left.

- Only the display gets 5 V. Keep the expander at 3.3 V: its I2C pull-ups go to VCC, and the MKR
  pins are not 5 V tolerant.
- The expander has the I2C address `0x27`, the default of the Waveshare board.
- The datasheet recommends a 10 nF capacitor between pins 18 and 19, close to the display.

The datasheets are in [`docs/datasheets`](docs/datasheets).

## Run

Connect a CMSIS-DAP probe to the MKR, set its ID in `.cargo/config.toml`, then run:

```shell
cargo run --release
```

This overwrites the Arduino bootloader. To change the text, edit `TEXT` in
[`src/main.rs`](src/main.rs). The display has only capital letters, digits and punctuation.
