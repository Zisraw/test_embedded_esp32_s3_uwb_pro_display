use esp_hal::{DriverMode, i2c::master::I2c};
use crate::sensors::lsm6ds3tr::Lsm6ds3tr;

pub fn init_gyro<T: DriverMode>(i2c_gyro: I2c<T>) -> Lsm6ds3tr<esp_hal::i2c::master::I2c<T>>{
    let mut gyro = Lsm6ds3tr::new(i2c_gyro);
    gyro.init().expect("Error initializing the gyroscope");
    
    gyro
}
