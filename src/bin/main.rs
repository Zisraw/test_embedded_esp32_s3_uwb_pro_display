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

use core::cell::RefCell;
use embedded_hal_bus::i2c::RefCellDevice;
use embedded_hal::i2c::I2c as I2cTrait;

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
    primitives::{Circle, Line, PrimitiveStyle, PrimitiveStyleBuilder},
};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306, mode::BufferedGraphicsMode};



///////////////////////////////////////////////////////
/// ///////////////////////////////////////////////////
/// ///////////////////////////////////////////////////

const IMU_ADDR: u8 = 0x6A;

const REG_WHO_AM_I: u8  = 0x0F;
const REG_CTRL1_XL: u8  = 0x10;
const REG_OUTX_L_XL: u8 = 0x28;

struct MonPiloteIMU<'a, I> {
    i2c: I,
    phantom: core::marker::PhantomData<&'a ()>,
}

impl<'a, I, E> MonPiloteIMU<'a, I>
where
    I: I2cTrait<Error = E>,
    E: core::fmt::Debug, // Nécessaire pour afficher l'erreur exacte
{
    pub fn new(i2c: I) -> Self {
        Self { i2c, phantom: core::marker::PhantomData }
    }

    pub fn init(&mut self) -> Result<(), E> {
        println!("--- Début INIT IMU ---");
        
        let mut buffer = [0u8; 1];
        
        // 1. Essai de lecture du registre WHO_AM_I (0x0F)
        match self.i2c.write_read(IMU_ADDR, &[REG_WHO_AM_I], &mut buffer) {
            Ok(_) => println!("Lecture ID OK. Valeur reçue: 0x{:02X}", buffer[0]),
            Err(e) => {
                println!("ERREUR de lecture ID: {:?}", e);
                return Err(e);
            }
        }

        // Le LSM6DS3 retourne souvent 0x69 même si son adresse I2C est 0x6A.
        // On accepte 0x69, 0x6A et 0x6C (LSM6DSO) pour être large.
        if buffer[0] == 0x69 || buffer[0] == 0x6A || buffer[0] == 0x6C {
            println!("Puce reconnue compatible !");
        } else {
            println!("ATTENTION: ID inattendu (0x{:02X}), mais on continue...", buffer[0]);
        }

        println!("Tentative de configuration du CTRL1_XL...");

        // 2. Configuration : ODR 104 Hz, Scale +/- 2g
        match self.i2c.write(IMU_ADDR, &[REG_CTRL1_XL, 0x40]) {
            Ok(_) => println!("Écriture config OK !"),
            Err(e) => {
                println!("ERREUR d'écriture config: {:?}", e);
                return Err(e);
            }
        }
        
        println!("--- Fin INIT IMU ---");
        Ok(())
    }

    pub fn lire_raw(&mut self) -> Result<(i16, i16, i16), E> {
        let mut data = [0u8; 6];
        // Si cette ligne échoue, c'est souvent un problème de câblage (Pull-up)
        self.i2c.write_read(IMU_ADDR, &[REG_OUTX_L_XL], &mut data)?;

        let x = (data[0] as i16) | ((data[1] as i16) << 8);
        let y = (data[2] as i16) | ((data[3] as i16) << 8);
        let z = (data[4] as i16) | ((data[5] as i16) << 8);

        Ok((x, y, z))
    }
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

    let mut i2c_screen = I2c::new(peripherals.I2C0, i2c_config).unwrap()
    .with_sda(i2c_sda)
    .with_scl(i2c_scl);

    let mut i2c_gyro = I2c::new(peripherals.I2C1, i2c_config).unwrap()
    .with_sda(peripherals.GPIO6)
    .with_scl(peripherals.GPIO5);

    let i2c_bus_screen = RefCell::new(i2c_screen);
    let i2c_display = RefCellDevice::new(&i2c_bus_screen);

    let interface = I2CDisplayInterface::new(i2c_display);

    // Initialisation du driver SSD1306 (128x64)
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display.init().unwrap();

    let i2c_bus_gyro = RefCell::new(i2c_gyro);

    let i2c_sensor = RefCellDevice::new(&i2c_bus_gyro);
    let mut mon_imu = MonPiloteIMU::new(i2c_sensor);

    if let Err(_) = mon_imu.init() {
        println!("ERREUR: Impossible de configurer le capteur IMU");
    }

    use core::fmt::Write;
    let mut buffer_str = heapless::String::<32>::new();
    

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_6X10)
        .text_color(BinaryColor::On)
        .build();


        println!("Démarrage du niveau à bulle graphique !");

        let mut filtered_x: f32 = 0.0;
        let mut filtered_y: f32 = 0.0;
    
        // Coefficient de lissage (0.1 = très lissé, 0.5 = moyen, 1.0 = pas de lissage)
        // Essayez 0.1 pour commencer, c'est très satisfaisant.
        const ALPHA: f32 = 0.3;

        // --- CONFIGURATION GRAPHIQUE ---
        const SCREEN_WIDTH: i32 = 128;
        const SCREEN_HEIGHT: i32 = 64;
        const CENTER_X: i32 = SCREEN_WIDTH / 2;
        const CENTER_Y: i32 = SCREEN_HEIGHT / 2;
        
        // Rayon de la "bulle" mobile
        const BUBBLE_RADIUS: u32 = 6; 
        // Rayon du cercle extérieur fixe
        const OUTER_RADIUS: u32 = 28; 
    
        // Facteur de sensibilité.
        // Plus ce chiffre est grand, moins la bulle bouge vite.
        // 250 est un bon point de départ pour les valeurs brutes du LSM6DS3.
        const SENSITIVITY: i16 = 250;
    
        // Style 1 : Ligne fine blanche (pour le repère fixe)
        let outline_style = PrimitiveStyleBuilder::new()
            .stroke_color(BinaryColor::On)
            .stroke_width(1)
            .build();
    
        // Style 2 : Cercle plein blanc (pour la bulle mobile)
        let bubble_style = PrimitiveStyleBuilder::new()
            .fill_color(BinaryColor::On)
            .build();

            loop {
                display.clear_buffer();
        
                // 1. Dessiner le repère fixe (Croix et cercle extérieur)
                // Le cercle est défini par son coin haut-gauche, il faut donc décaler du rayon.
                Circle::new(Point::new(CENTER_X - OUTER_RADIUS as i32, CENTER_Y - OUTER_RADIUS as i32), OUTER_RADIUS * 2)
                    .into_styled(outline_style)
                    .draw(&mut display).ok();
        
                // Ligne horizontale
                Line::new(Point::new(CENTER_X - (OUTER_RADIUS as i32 + 5), CENTER_Y), Point::new(CENTER_X + (OUTER_RADIUS as i32 + 5), CENTER_Y))
                    .into_styled(outline_style)
                    .draw(&mut display).ok();
        
                // Ligne verticale
                Line::new(Point::new(CENTER_X, CENTER_Y - (OUTER_RADIUS as i32 + 5)), Point::new(CENTER_X, CENTER_Y + (OUTER_RADIUS as i32 + 5)))
                    .into_styled(outline_style)
                    .draw(&mut display).ok();
        
        
                // 2. Lecture du capteur et calcul de la position de la bulle
                match mon_imu.lire_raw() {
                    Ok((raw_x, raw_y, _raw_z)) => {
                        // --- CALCUL DE POSITION ---
                        // C'est ici qu'on ajuste selon l'orientation physique du capteur.
                        //
                        // Physique de la bulle d'air :
                        // Si on penche à droite (+X capteur), la bulle part à gauche (-X écran).
                        // Si on penche en avant (+Y capteur), la bulle part en haut (-Y écran).
                        
                        // ESSAI 1 (Orientation standard paysage) :
                        // On mappe l'axe Y du capteur sur l'axe X de l'écran
                        // On mappe l'axe X du capteur sur l'axe Y de l'écran
                        // On divise par SENSITIVITY pour réduire l'amplitude du mouvement.

                        filtered_x = (ALPHA * raw_x as f32) + ((1.0 - ALPHA) * filtered_x);
                        filtered_y = (ALPHA * raw_y as f32) + ((1.0 - ALPHA) * filtered_y);

                        let mut offset_x = (filtered_x / SENSITIVITY as f32) as i32;
                        let mut offset_y = -(filtered_y / SENSITIVITY as f32) as i32;
        
                        // IMPORTANT : On limite la position pour que la bulle ne sorte pas de l'écran
                        offset_x = offset_x.clamp(-(CENTER_X - 10), CENTER_X - 10);
                        offset_y = offset_y.clamp(-(CENTER_Y - 10), CENTER_Y - 10);
        
                        let bubble_pos_x = CENTER_X + offset_x;
                        let bubble_pos_y = CENTER_Y + offset_y;
        
                        // 3. Dessiner la bulle mobile
                        // On utilise BUBBLE_RADIUS pour centrer le dessin sur le point calculé
                        Circle::new(
                            Point::new(bubble_pos_x - BUBBLE_RADIUS as i32, bubble_pos_y - BUBBLE_RADIUS as i32),
                            BUBBLE_RADIUS * 2
                        )
                        .into_styled(bubble_style)
                        .draw(&mut display).ok();
                    },
                    Err(_) => {
                        // En cas d'erreur, on ne dessine pas la bulle
                         println!("Erreur de lecture capteur !");
                    }
                }
        
                display.flush().unwrap();
                
                // Un délai court pour une animation fluide (environ 30 FPS)
                let delay_start = Instant::now();
                while delay_start.elapsed() < Duration::from_millis(33) {}
            }
    // loop {

    //     println!("ça marche");

    //     // 1. Effacer l'écran
    //     display.clear_buffer();

    //     match mon_imu.lire_raw() {
    //         Ok((x, y, z)) => {
    //             display.clear_buffer();
        
    //             // Conversion en G (f32)
    //             // On multiplie par 0.061 pour avoir des milli-g, puis /1000 pour des G
    //             let x_g = (x as f32 * 0.061) / 1000.0;
    //             let y_g = (y as f32 * 0.061) / 1000.0;
    //             let z_g = (z as f32 * 0.061) / 1000.0;
        
    //             // Affichage X (avec 2 décimales)
    //             buffer_str.clear(); 
    //             write!(buffer_str, "X: {:.2} g", x_g).ok();
    //             Text::with_baseline(&buffer_str, Point::new(0, 10), text_style, Baseline::Top)
    //                 .draw(&mut display).ok();
        
    //             // Affichage Y
    //             buffer_str.clear(); 
    //             write!(buffer_str, "Y: {:.2} g", y_g).ok();
    //             Text::with_baseline(&buffer_str, Point::new(0, 25), text_style, Baseline::Top)
    //                 .draw(&mut display).ok();
        
    //             // Affichage Z
    //             buffer_str.clear(); 
    //             write!(buffer_str, "Z: {:.2} g", z_g).ok();
    //             Text::with_baseline(&buffer_str, Point::new(0, 40), text_style, Baseline::Top)
    //                 .draw(&mut display).ok();
        
    //             display.flush().unwrap();
    //         },
    //         Err(_) => { /* ... */ }
    //     }

    //     // // 2. Dessiner du texte
    //     // Text::with_baseline("c'est noel", Point::new(0, 0), text_style, Baseline::Top)
    //     //     .draw(&mut display)
    //     //     .unwrap();

    //     // Text::with_baseline("fhrfeiufre", Point::new(0, 16), text_style, Baseline::Top)
    //     //     .draw(&mut display)
    //     //     .unwrap();
            
    //     // Text::with_baseline("alooooo", Point::new(0, 32), text_style, Baseline::Top)
    //     //     .draw(&mut display)
    //     //     .unwrap();

    //     display.flush().unwrap();

    //     println!("Affichage mis à jour !");

    //     let delay_start = Instant::now();
    //     while delay_start.elapsed() < Duration::from_millis(500) {}
    // }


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



