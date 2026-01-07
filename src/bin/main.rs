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
    gpio::{Level, Output, OutputConfig}, 
    i2c::master::{Config, I2c}, 
    main, 
    peripherals::{self},
};

use test_embedded::{
    hardware::wait::wait,
    sensors::gyro::init_gyro, 
    spirit_level::level::{SpiritLevel, draw_angles, draw_bubble, draw_crosshair},
    hardware::i2c::force_reset_clock,
    display::screen::init_screen,
};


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

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());

    let peripherals = esp_hal::init(config);

    let mut scl = Output::new(peripherals.GPIO38, Level::High, OutputConfig::default());
    force_reset_clock(&mut scl);
    
    let i2c_config = Config::default().with_frequency(Config::default().frequency());

    let i2c_sda = peripherals.GPIO39;
    let i2c_scl = unsafe { peripherals::GPIO38::steal() };

    let i2c_screen = I2c::new(peripherals.I2C0, i2c_config).unwrap()
    .with_sda(i2c_sda)
    .with_scl(i2c_scl);

    let i2c_gyro = I2c::new(peripherals.I2C1, i2c_config).unwrap()
    .with_sda(peripherals.GPIO6)
    .with_scl(peripherals.GPIO5);

    let mut display = init_screen(i2c_screen);
    let mut gyro = init_gyro(i2c_gyro);
    
    let mut spirit_level = SpiritLevel::new();

    loop {
        display.clear_buffer();
    
        draw_crosshair(&mut display);
    
        match gyro.read_raw() {
            Ok((raw_x, raw_y, raw_z)) => {
                let (bubble_pos_x, bubble_pos_y) = spirit_level.calculate_bubble_position(raw_x, raw_y, raw_z);
        
                draw_bubble(&mut display, bubble_pos_x, bubble_pos_y);
        
                let (deg_x, deg_y, deg_z) = spirit_level.calculate_angles();
                let mode_vertical = spirit_level.is_vertical_mode();
                let is_level = spirit_level.is_level();
                draw_angles(&mut display, deg_x, deg_y, deg_z, mode_vertical, is_level);
            },
            Err(_) => {
                println!("Error reading gyro");
            }
        }
    
        display.flush().unwrap();
        
        wait(5);
    }
}
