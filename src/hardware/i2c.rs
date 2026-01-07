use esp_hal::gpio::Output;
use crate::hardware::wait::wait;

pub fn force_reset_clock(scl: &mut Output) {
    for _ in 0..9 {
        scl.set_low();
        wait(10);
        scl.set_high();
        wait(10);
    }
}