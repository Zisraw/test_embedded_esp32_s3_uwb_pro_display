const SCREEN_WIDTH: i32 = 128;
const SCREEN_HEIGHT: i32 = 64;
const CENTER_X: i32 = SCREEN_WIDTH / 2;
const CENTER_Y: i32 = SCREEN_HEIGHT / 2;

const MAG_ALPHA: f32 = 0.15;

const COMPASS_RADIUS: u32 = 22;
const NEEDLE_LENGTH: f32 = 18.0;


const MAG_MIN_X: f32 = 1328.0;
const MAG_MAX_X: f32 = 7565.0;

const MAG_MIN_Y: f32 = -2919.0;
const MAG_MAX_Y: f32 = 3220.0;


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
use micromath::F32Ext;

pub struct Compass {
    filtered_x: f32,
    filtered_y: f32,
}

impl Compass {

    pub fn new() -> Self {
        Self {
            filtered_x: 0.0,
            filtered_y: 0.0,
        }
    }

    fn apply_filter(&mut self, raw_x: i16, raw_y: i16) {
        let x_f = raw_x as f32;
        let y_f = raw_y as f32;

        let offset_x = (MAG_MIN_X + MAG_MAX_X) / 2.0;
        let offset_y = (MAG_MIN_Y + MAG_MAX_Y) / 2.0;

        let calibrated_x = x_f - offset_x;
        let calibrated_y = y_f - offset_y;

        self.filtered_x = (MAG_ALPHA * calibrated_x) + ((1.0 - MAG_ALPHA) * self.filtered_x);
        self.filtered_y = (MAG_ALPHA * calibrated_y) + ((1.0 - MAG_ALPHA) * self.filtered_y);
    }

    fn calculate_heading(&self) -> f32 {
        let angle_rad = -self.filtered_y.atan2(self.filtered_x);

        let mut angle_deg = angle_rad * 57.29578;

        angle_deg -= 80.0;

        if angle_deg < 0.0 {
            angle_deg += 360.0;
        }

        angle_deg
    }

    fn draw_compass_face<T: DriverMode>(&self, display: &mut Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>) {
        let line_style = PrimitiveStyleBuilder::new()
            .stroke_color(BinaryColor::On)
            .stroke_width(1)
            .build();
        
        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(BinaryColor::On)
            .build();

        Circle::new(Point::new(CENTER_X - COMPASS_RADIUS as i32, CENTER_Y - COMPASS_RADIUS as i32), COMPASS_RADIUS * 2)
            .into_styled(line_style)
            .draw(display).ok();

        Text::with_baseline("N", Point::new(CENTER_X - 3, CENTER_Y - (COMPASS_RADIUS as i32 + 2)), text_style, Baseline::Bottom)
            .draw(display).ok();
    }

    fn draw_needle<T: DriverMode>(
        &self,
        display: &mut Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>,
        heading: f32
    ) {
        let needle_style = PrimitiveStyleBuilder::new()
            .stroke_color(BinaryColor::On)
            .stroke_width(1)
            .build();

        let angle_rad = heading.to_radians();
        
        let tip_x = CENTER_X + (angle_rad.sin() * NEEDLE_LENGTH) as i32;
        let tip_y = CENTER_Y - (angle_rad.cos() * NEEDLE_LENGTH) as i32;

        let tail_len = 5.0;
        let tail_x = CENTER_X - (angle_rad.sin() * tail_len) as i32;
        let tail_y = CENTER_Y + (angle_rad.cos() * tail_len) as i32;

        Line::new(Point::new(tail_x, tail_y), Point::new(tip_x, tip_y))
            .into_styled(needle_style)
            .draw(display).ok();

        let tip_marker_radius = 2;
        let bubble_style = PrimitiveStyleBuilder::new().fill_color(BinaryColor::On).build();
        
        Circle::new(Point::new(tip_x - tip_marker_radius, tip_y - tip_marker_radius), (tip_marker_radius * 2) as u32)
            .into_styled(bubble_style)
            .draw(display).ok();
    }

    pub fn render<T: DriverMode>(
        &mut self, 
        display: &mut Ssd1306<I2CInterface<I2c<T>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>,
        raw_x: i16, 
        raw_y: i16, 
        _raw_z: i16
    ) {
        self.apply_filter(raw_x, raw_y);
        let heading = self.calculate_heading();

        self.draw_compass_face(display);

        self.draw_needle(display, heading);

        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(BinaryColor::On)
            .build();
        
        let mut text_buffer = heapless::String::<16>::new();
        write!(text_buffer, "{:.0} deg", heading).ok();
        
        Text::with_baseline(&text_buffer, Point::new(0, 0), text_style, Baseline::Top)
            .draw(display).ok();
    }
}