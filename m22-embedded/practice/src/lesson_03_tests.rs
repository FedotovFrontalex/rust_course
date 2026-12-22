//! Тесты к задачам урока 22.3. «Первый запуск».

use super::*;

#[test]
fn blink_pattern_starts_with_on() {
    assert_eq!(blink_pattern(3), vec!["on", "off", "on"]);
    assert_eq!(blink_pattern(0), Vec::<&str>::new());
}

#[test]
fn flash_target_maps_chips() {
    assert_eq!(flash_target("rp2040"), "thumbv6m-none-eabi");
    assert_eq!(flash_target("stm32f4"), "thumbv7em-none-eabihf");
    assert_eq!(flash_target("nrf52840"), "thumbv7em-none-eabihf");
    assert_eq!(flash_target("esp32"), "неизвестный чип");
}

#[test]
fn flash_command_names_chip() {
    assert_eq!(
        flash_command("RP2040"),
        "cargo flash --chip RP2040 --release"
    );
}

#[test]
fn defmt_vs_std_explains_formats() {
    assert_eq!(
        defmt_vs_std("defmt"),
        "компактный: битовые форматы, меньше flash"
    );
    assert_eq!(defmt_vs_std("log"), "формат не описан");
}

#[test]
fn duty_percent_guards_zero_period() {
    assert_eq!(duty_percent(25, 100), 25);
    assert_eq!(duty_percent(7, 0), 0);
    assert_eq!(duty_percent(50, 200), 25);
}
