use esp_hal::{
    DriverMode, 
    i2c::master::I2c,
};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306, mode::BufferedGraphicsMode};

pub fn init_screen<T: DriverMode>(i2c_screen: I2c<T>) -> Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>> {
    let interface = I2CDisplayInterface::new(i2c_screen);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode(); 
    display.init().expect("Error initializing the display");

    display 
}