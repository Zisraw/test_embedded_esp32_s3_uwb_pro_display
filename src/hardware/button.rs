use esp_hal::gpio::Input;
use esp_println::println;

use crate::hardware::wait::wait;

pub fn button_pressed(button: &Input, was_pressed: &mut bool) {
    let is_pressed = button.is_low();
    if is_pressed && !*was_pressed {
        println!("Button pressed!");
    }
    *was_pressed = is_pressed;
    wait(100);
} 