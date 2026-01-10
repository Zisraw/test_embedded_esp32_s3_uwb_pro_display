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
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull}, 
    i2c::master::{Config, I2c}, 
    main, 
    peripherals::{self},
};

use embedded_hal_bus::i2c::RefCellDevice;
use core::cell::RefCell;

use test_embedded::{
    hardware::wait::wait,
    hardware::button::button_pressed,
    sensors::{gyro::init_gyro, magneto::init_magneto}, 
    tools::{level::SpiritLevel, compass::Compass},
    hardware::i2c::force_reset_clock,
    display::screen::init_screen,
    cube_3d::cube::Cube3D,
};

#[derive(PartialEq)]
enum DisplayMode {
    SpiritLevel,
    Cube3D,
    Compass,
}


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

    let i2c_bus = RefCell::new(i2c_gyro);

    let i2c_gyro_device = RefCellDevice::new(&i2c_bus);
    let i2c_mag_device = RefCellDevice::new(&i2c_bus);


    let mut display = init_screen(i2c_screen);
    let mut gyro = init_gyro(i2c_gyro_device);
    let mut magneto = init_magneto(i2c_mag_device);

    let button_config = InputConfig::default().with_pull(Pull::Up);
    let button = Input::new(peripherals.GPIO0, button_config);
    let mut button_was_pressed = false;
    
    let mut spirit_level = SpiritLevel::new();
    let mut cube = Cube3D::new();
    let mut compass = Compass::new();
    
    let mut current_mode = DisplayMode::SpiritLevel;

    println!("Press the button to switch mode");

    loop {
        if button_pressed(&button, &mut button_was_pressed) {
            current_mode = match current_mode {
                DisplayMode::SpiritLevel => {
                    println!("Mode: Cube 3D");
                    DisplayMode::Cube3D
                },
                DisplayMode::Cube3D => {
                    println!("Mode: Compass");
                    DisplayMode::Compass
                },
                DisplayMode::Compass => {
                    println!("Mode: Spirit level");
                    DisplayMode::SpiritLevel
                },
            };
            wait(200);
        }
        
        display.clear_buffer();

        match current_mode {
            DisplayMode::SpiritLevel | DisplayMode::Cube3D => {
                match gyro.read_raw() {
                    Ok((raw_x, raw_y, raw_z)) => {
                        match current_mode {
                            DisplayMode::SpiritLevel => {
                                spirit_level.render(&mut display, raw_x, raw_y, raw_z);
                            },
                            DisplayMode::Cube3D => {
                                cube.render(&mut display, raw_x, raw_y);
                            },
                            _ => {}
                        }
                    },
                    Err(_) => {
                        println!("Error reading gyro");
                    }
                }
            },
            DisplayMode::Compass => {
                match magneto.read_raw() {
                    Ok((mag_x, mag_y, mag_z)) => {
                        compass.render(&mut display, mag_x, mag_y, mag_z);
                    },
                    Err(_) => {
                        println!("Error reading magnetometer");
                    }
                }
            }
        }
    
        display.flush().unwrap();
        
        wait(5);
    }
}
