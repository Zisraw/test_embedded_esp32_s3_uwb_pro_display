use esp_hal::gpio::Input;


pub fn button_pressed(button: &Input, was_pressed: &mut bool) -> bool {
    let is_pressed = button.is_low();
    let just_pressed = is_pressed && !*was_pressed;
    *was_pressed = is_pressed;
    just_pressed
} 