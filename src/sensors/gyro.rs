use embedded_hal::i2c::I2c as I2cTrait;
use crate::sensors::lsm6ds3tr::Lsm6ds3tr;

pub fn init_gyro<I, E>(i2c_gyro: I) -> Lsm6ds3tr<I>
where
    I: I2cTrait<Error = E>,
    E: core::fmt::Debug,
{
    let mut gyro = Lsm6ds3tr::new(i2c_gyro);
    gyro.init().expect("Error initializing the gyroscope");
    
    gyro
}