use embedded_hal::i2c::I2c as I2cTrait;
use crate::sensors::lis3mdl::Lis3mdl;

pub fn init_magneto<I, E>(i2c_magneto: I) -> Lis3mdl<I>
where
    I: I2cTrait<Error = E>,
    E: core::fmt::Debug,
{
    let mut magneto = Lis3mdl::new(i2c_magneto);
    magneto.init().expect("Error initializing the magnetometer");
    
    magneto
}