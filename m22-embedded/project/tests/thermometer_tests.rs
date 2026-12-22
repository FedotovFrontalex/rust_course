//! Тесты термометра: гистерезис и строка UART.

use sensor_driver::{RelayState, Thermometer};

#[test]
fn hysteresis_switches_relay() {
    let mut thermometer = Thermometer::new(20.0, 25.0);
    assert_eq!(thermometer.update(22.0), RelayState::Off);
    assert_eq!(thermometer.update(25.0), RelayState::On);
    assert_eq!(thermometer.update(22.5), RelayState::On);
    assert_eq!(thermometer.update(20.0), RelayState::Off);
}

#[test]
fn uart_line_describes_state() {
    let mut thermometer = Thermometer::new(20.0, 25.0);
    thermometer.update(25.0);
    assert_eq!(thermometer.uart_line(25.3), "25.3 C, реле вкл\r\n");
}

#[test]
fn print_writes_bytes_to_uart() {
    use embedded_io::Write;

    struct CapturingUart {
        written: Vec<u8>,
    }

    impl CapturingUart {
        fn new() -> Self {
            CapturingUart {
                written: Vec::new(),
            }
        }
    }

    impl Write for CapturingUart {
        type Error = core::convert::Infallible;

        fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> Result<(), Self::Error> {
            Ok(())
        }
    }

    let mut uart = CapturingUart::new();
    let mut thermometer = Thermometer::new(20.0, 25.0);
    thermometer.update(21.0);
    thermometer.print(&mut uart, 21.0).expect("запись");
    assert_eq!(
        String::from_utf8(uart.written).expect("UTF-8"),
        "21.0 C, реле выкл\r\n"
    );
}
