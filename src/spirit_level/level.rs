// --- GRAPHIC CONFIGURATION  ---
const SCREEN_WIDTH: i32 = 128;
const SCREEN_HEIGHT: i32 = 64;
const CENTER_X: i32 = SCREEN_WIDTH / 2;
const CENTER_Y: i32 = SCREEN_HEIGHT / 2;

// Smoothing coefficient (0.1 = very smooth, 0.5 = medium, 1.0 = no smoothing)
const ALPHA: f32 = 0.3;

// Value to switch from table mode to wall mode
const VERTICAL_TRESHOLD: f32 = 14000.0;

const BUBBLE_RADIUS: u32 = 6; 

const CROSSHAIR_RADIUS: u32 = 28; 

// Sensitivity factor of the bubble (higher = slower, lower = faster)
const SENSITIVITY: i16 = 250;

///////////////////////////////////////////////////////////
///////////////////////////////////////////////////////////

use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
    primitives::{Circle, Line, PrimitiveStyleBuilder},
};
use esp_hal::{
    DriverMode, 
    i2c::master::I2c,
};
use ssd1306::{prelude::*, Ssd1306, mode::BufferedGraphicsMode};
use core::fmt::Write;

pub struct SpiritLevel {
    filtered_x: f32,
    filtered_y: f32,
    filtered_z: f32,
}

impl SpiritLevel {

    pub fn new() -> Self {
        Self {
            filtered_x: 0.0,
            filtered_y: 0.0,
            filtered_z: 0.0,
        }
    }

    /// Apply smooth filters
    fn apply_filter(&mut self, raw_x: i16, raw_y: i16, raw_z: i16) {
        self.filtered_x = (ALPHA * raw_x as f32) + ((1.0 - ALPHA) * self.filtered_x);
        self.filtered_y = (ALPHA * raw_y as f32) + ((1.0 - ALPHA) * self.filtered_y);
        self.filtered_z = (ALPHA * raw_z as f32) + ((1.0 - ALPHA) * self.filtered_z);
    }

    fn calculate_offsets(&self) -> (i32, i32, bool) {
        let (offset_x, offset_y, mode_vertical);

        if self.filtered_y.abs() > VERTICAL_TRESHOLD {
            mode_vertical = true;
            // --- VERTICAL MODE ---
            offset_x = (self.filtered_x / SENSITIVITY as f32) as i32;
            offset_y = -(self.filtered_z / SENSITIVITY as f32) as i32;
        } else {
            mode_vertical = false;
            // --- HORIZONTAL MODE ---
            offset_x = (self.filtered_x / SENSITIVITY as f32) as i32;
            offset_y = -(self.filtered_y / SENSITIVITY as f32) as i32;
        }

        (offset_x, offset_y, mode_vertical)
    }

    fn calculate_bubble_position(&mut self) -> (i32, i32) {
        let (mut offset_x, mut offset_y, _mode_vertical) = self.calculate_offsets();

        // make sure bubble doesn't go out of screen
        offset_x = offset_x.clamp(-(CENTER_X - 10), CENTER_X - 10);
        offset_y = offset_y.clamp(-(CENTER_Y - 10), CENTER_Y - 10);

        let bubble_pos_x = CENTER_X + offset_x;
        let bubble_pos_y = CENTER_Y + offset_y;

        (bubble_pos_x, bubble_pos_y)
    }

    fn calculate_angles(&self) -> (i32, i32, i32) {
        // 1g (90°) = ~16384 units
        // 1 rad = ~57.3°
        // 16384 / 57.3 ≈ 286.0
        let deg_x = (self.filtered_x / 286.0) as i32;
        let deg_y = (self.filtered_y / 286.0) as i32;
        let deg_z = (self.filtered_z / 286.0) as i32;

        
        (deg_x, deg_y, deg_z)
    }

    fn is_level(&self) -> bool {
        let (deg_x, deg_y, deg_z) = self.calculate_angles();
    
        if self.is_vertical_mode() {
            deg_x.abs() < 2 && deg_z.abs() < 2
        } else {
            deg_x.abs() < 2 && deg_y.abs() < 2
        }
    }

    fn is_vertical_mode(&self) -> bool {
        self.filtered_y.abs() > VERTICAL_TRESHOLD
    }

    fn draw_crosshair<T: DriverMode>(&self, display: &mut Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>) {
        let line_style = PrimitiveStyleBuilder::new()
            .stroke_color(BinaryColor::On)
            .stroke_width(1)
            .build();
        
        // Crosshair Circle
        Circle::new(Point::new(CENTER_X - CROSSHAIR_RADIUS as i32, CENTER_Y - CROSSHAIR_RADIUS as i32), CROSSHAIR_RADIUS * 2)
            .into_styled(line_style)
            .draw(display).ok();
            
        // Crosshair Horizontal
        Line::new(Point::new(CENTER_X - (CROSSHAIR_RADIUS as i32 + 5), CENTER_Y), Point::new(CENTER_X + (CROSSHAIR_RADIUS as i32 + 5), CENTER_Y))
            .into_styled(line_style)
            .draw(display).ok();
            
        // Crosshair Vertical
        Line::new(Point::new(CENTER_X, CENTER_Y - (CROSSHAIR_RADIUS as i32 + 5)), Point::new(CENTER_X, CENTER_Y + (CROSSHAIR_RADIUS as i32 + 5)))
            .into_styled(line_style)
            .draw(display).ok();
    }

    fn draw_bubble<T: DriverMode>(
        &self,
        display: &mut Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>,
        bubble_pos_x: i32,
        bubble_pos_y: i32
    ) {
        let bubble_style = PrimitiveStyleBuilder::new()
            .fill_color(BinaryColor::On)
            .build();

        Circle::new(
            Point::new(bubble_pos_x - BUBBLE_RADIUS as i32, bubble_pos_y - BUBBLE_RADIUS as i32),
            BUBBLE_RADIUS * 2
        )
        .into_styled(bubble_style)
        .draw(display).ok();
    }

    fn draw_angles<T: DriverMode>(
        &self,
        display: &mut Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>,
        deg_x: i32,
        deg_y: i32,
        deg_z: i32,
        mode_vertical: bool,
        is_level: bool
    ) {
        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(BinaryColor::On)
            .build();

        let mut text_buffer = heapless::String::<32>::new();

        text_buffer.clear();
        write!(text_buffer, "X:{} deg", deg_x).ok();
        Text::with_baseline(&text_buffer, Point::new(0, 0), text_style, Baseline::Top)
            .draw(display).ok();

        text_buffer.clear();
        if mode_vertical {
            write!(text_buffer, "Z:{} deg", deg_z).ok();
        } else {
            write!(text_buffer, "Y:{} deg", deg_y).ok();
        }
        Text::with_baseline(&text_buffer, Point::new(80, 0), text_style, Baseline::Top)
            .draw(display).ok();

        if is_level {
            Text::with_baseline("OK", Point::new(58, 54), text_style, Baseline::Top)
                .draw(display).ok();
        }
    }

    pub fn render<T: DriverMode>(
        &mut self, 
        display: &mut Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>,
        raw_x: i16, 
        raw_y: i16, 
        raw_z: i16
    ) {
        self.apply_filter(raw_x, raw_y, raw_z);

        let (bubble_pos_x, bubble_pos_y) = self.calculate_bubble_position();

        let (deg_x, deg_y, deg_z) = self.calculate_angles();
        let mode_vertical = self.is_vertical_mode();
        let is_level = self.is_level();

        self.draw_crosshair(display);
        self.draw_bubble(display, bubble_pos_x, bubble_pos_y);
        self.draw_angles(display, deg_x, deg_y, deg_z, mode_vertical, is_level);
    }
}
