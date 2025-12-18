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

use mousefood::{EmbeddedBackend, EmbeddedBackendConfig};
use ratatui::layout::{Constraint, Flex, Layout};
use ratatui::widgets::{Block, Paragraph, Wrap};
use ratatui::{Frame, Terminal, style::*};

extern crate alloc;



#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    esp_println::println!("PANIC: {:?}", info);
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

macro_rules! render_ratatui {
    ($display:expr, $draw_fn:expr) => {
        {
            // On crée le backend et le terminal temporairement
            let backend = EmbeddedBackend::new($display, EmbeddedBackendConfig::default());
            let mut terminal = Terminal::new(backend).unwrap();
            
            // On dessine
            terminal.draw($draw_fn).unwrap();
        } // <--- terminal est détruit ici, libérant l'écran
        
        // On envoie le buffer à l'écran SSD1306
        $display.flush().unwrap();
    };
}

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


    esp_alloc::heap_allocator!(size: 64 * 1024); 

    println!("Tentative de déblocage du bus...");

    let mut scl = Output::new(peripherals.GPIO38, Level::High, OutputConfig::default());
    let mut sda = Output::new(peripherals.GPIO39, Level::High, OutputConfig::default());

    for _ in 0..9 {
        scl.set_low();
        let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(10) {}
        scl.set_high();
        let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(10) {}
    }


    
    let i2c_config = Config::default().with_frequency(Config::default().frequency());

    let i2c_sda = unsafe { peripherals::GPIO39::steal() };
    let i2c_scl = unsafe { peripherals::GPIO38::steal() };

    let i2c = I2c::new(peripherals.I2C0, i2c_config).unwrap()
    .with_sda(i2c_sda)
    .with_scl(i2c_scl);

    let interface = I2CDisplayInterface::new(i2c);

    // Initialisation du driver SSD1306 (128x64)
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display.init().unwrap();

    // let backend = EmbeddedBackend::new(&mut display, EmbeddedBackendConfig::default());
    // let mut terminal = Terminal::new(backend).unwrap();

    

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_6X10)
        .text_color(BinaryColor::On)
        .build();


    loop {

        render_ratatui!(&mut display, draw);


        println!("ça marche");

        // // 1. Effacer l'écran
        // display.clear_buffer();

        // // 2. Dessiner du texte
        // Text::with_baseline("eheheh", Point::new(0, 0), text_style, Baseline::Top)
        //     .draw(&mut display)
        //     .unwrap();

        // Text::with_baseline("fhrfeiufre", Point::new(0, 16), text_style, Baseline::Top)
        //     .draw(&mut display)
        //     .unwrap();
            
        // Text::with_baseline("alooooo", Point::new(0, 32), text_style, Baseline::Top)
        //     .draw(&mut display)
        //     .unwrap();

        // display.flush().unwrap();

        // println!("Affichage mis à jour !");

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



pub fn button_pressed(button: &Input, was_pressed: &mut bool) {
    let is_pressed = button.is_low();
    if is_pressed && !*was_pressed {
        println!("Button pressed!");
    }
    *was_pressed = is_pressed;
    let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(100) {}
} 

fn draw(frame: &mut Frame) {

    let outer_block = Block::bordered()
        .border_style(Style::new().white())
        .title(" ESP32 Dashboard ");
    frame.render_widget(outer_block, frame.area());

    let vertical_layout = Layout::vertical([Constraint::Length(3)])
        .flex(Flex::Center)
        .split(frame.area());

    let horizontal_layout = Layout::horizontal([Constraint::Length(25)])
        .flex(Flex::Center)
        .split(vertical_layout[0]);

    let text = "zaza";
    let paragraph = Paragraph::new(text.white())
        .wrap(Wrap { trim: true })
        .centered();

    let bordered_block = Block::bordered()
        .border_style(Style::new().yellow())
        .title(" impl Zaza ");

    frame.render_widget(paragraph.block(bordered_block), horizontal_layout[0]);
}


