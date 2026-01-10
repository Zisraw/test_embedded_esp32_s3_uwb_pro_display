use micromath::F32Ext; 
use esp_hal::time::Instant;


const TAP_THRESHOLD: f32 = 3000.0; 

const DEBOUNCE_TIME: u64 = 150; // ms

const DOUBLE_TAP_WINDOW: u64 = 500; // ms

const GRAVITY_ALPHA: f32 = 0.95;

#[derive(Clone, Copy, PartialEq)]
pub enum TapEvent {
    None,
    Single,
    Double,
}

pub struct TapDetector {
    avg_magnitude: f32,       
    last_shock_time: Instant, 
    tap_count: u8,           
}

impl TapDetector {
    pub fn new() -> Self {
        Self {
            avg_magnitude: 16384.0,
            last_shock_time: Instant::now(),
            tap_count: 0,
        }
    }

    pub fn update(&mut self, raw_x: i16, raw_y: i16, raw_z: i16) -> TapEvent {
        
        let x = raw_x as f32;
        let y = raw_y as f32;
        let z = raw_z as f32;
        
        let magnitude = (x*x + y*y + z*z).sqrt();
        
        self.avg_magnitude = (GRAVITY_ALPHA * self.avg_magnitude) + ((1.0 - GRAVITY_ALPHA) * magnitude);

        let shock_force = (magnitude - self.avg_magnitude).abs();

        let now = Instant::now();
        let time_since_last = self.last_shock_time.elapsed().as_millis();
        
        if self.tap_count > 0 && time_since_last > DOUBLE_TAP_WINDOW {
            self.tap_count = 0;
        }

        let mut event = TapEvent::None;

        if shock_force > TAP_THRESHOLD {
            if time_since_last > DEBOUNCE_TIME {
                
                self.last_shock_time = now;
                self.tap_count += 1;

                if self.tap_count == 1 {
                } else if self.tap_count == 2 {
                    event = TapEvent::Double;
                    self.tap_count = 0;
                }
            }
        }

        event
    }
}