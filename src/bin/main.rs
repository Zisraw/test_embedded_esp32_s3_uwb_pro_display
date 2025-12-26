#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_println::println;
use esp_hal::{
    clock::CpuClock, 
    gpio::{Input, InputConfig, Level, Pull, Output, OutputConfig}, 
    i2c::master::{Config, I2c}, 
    main, 
    peripherals::{self, Peripherals}, 
    time::{Duration, Instant}
};

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306, mode::BufferedGraphicsMode};


#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    esp_println::println!("PANIC: {:?}", info);
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();


#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 1.1.0

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());

    println!("Initialisation de l'I2C...");

    let peripherals = esp_hal::init(config);

    println!("Tentative de déblocage du bus...");

    let mut scl = Output::new(peripherals.GPIO38, Level::High, OutputConfig::default());

    force_reset_clock(&mut scl);
    
    let i2c_config = Config::default().with_frequency(Config::default().frequency());

    let i2c_sda = peripherals.GPIO39;
    let i2c_scl = unsafe { peripherals::GPIO38::steal() };

    let i2c = I2c::new(peripherals.I2C0, i2c_config).unwrap()
    .with_sda(i2c_sda)
    .with_scl(i2c_scl);

    let interface = I2CDisplayInterface::new(i2c);

    // Initialisation du driver SSD1306 (128x64)
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display.init().unwrap();

    

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_6X10)
        .text_color(BinaryColor::On)
        .build();


    loop {

        println!("ça marche");

        // 1. Effacer l'écran
        display.clear_buffer();

        // 2. Dessiner du texte
        Text::with_baseline("c'est noel", Point::new(0, 0), text_style, Baseline::Top)
            .draw(&mut display)
            .unwrap();

        Text::with_baseline("fhrfeiufre", Point::new(0, 16), text_style, Baseline::Top)
            .draw(&mut display)
            .unwrap();
            
        Text::with_baseline("alooooo", Point::new(0, 32), text_style, Baseline::Top)
            .draw(&mut display)
            .unwrap();

        display.flush().unwrap();

        println!("Affichage mis à jour !");

        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(500) {}
    }


    // let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());

    // let peripherals = esp_hal::init(config);

    // let config = InputConfig::default().with_pull(Pull::Up);

    // let button = Input::new(peripherals.GPIO0, config);

    // let mut was_pressed = false;
    // loop {
    //     button_pressed(&button, &mut was_pressed);
    // }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v~1.0/examples
    
}

pub fn force_reset_clock(scl: &mut Output) {
    for _ in 0..9 {
        scl.set_low();
        let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(10) {}
        scl.set_high();
        let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(10) {}
    }

}


pub fn button_pressed(button: &Input, was_pressed: &mut bool) {
    let is_pressed = button.is_low();
    if is_pressed && !*was_pressed {
        println!("Button pressed!");
    }
    *was_pressed = is_pressed;
    let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(100) {}
} 



