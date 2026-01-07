use embedded_hal::i2c::I2c as I2cTrait;

const IMU_ADDR: u8 = 0x6A;

const REG_CTRL1_XL: u8  = 0x10;
const REG_OUTX_L_XL: u8 = 0x28;

pub struct Lsm6ds3tr<I> {
    i2c: I,
}

impl<I, E> Lsm6ds3tr< I>
where
    I: I2cTrait<Error = E>,
{
    pub fn new(i2c: I) -> Self {
        Self { i2c }
    }

    pub fn init(&mut self) -> Result<(), E> {       
        self.i2c.write(IMU_ADDR, &[REG_CTRL1_XL, 0x40])?;
    
        Ok(())
    }

    pub fn read_raw(&mut self) -> Result<(i16, i16, i16), E> {
        let mut data = [0u8; 6];

        self.i2c.write_read(IMU_ADDR, &[REG_OUTX_L_XL], &mut data)?;

        let x = (data[0] as i16) | ((data[1] as i16) << 8);
        let y = (data[2] as i16) | ((data[3] as i16) << 8);
        let z = (data[4] as i16) | ((data[5] as i16) << 8);

        Ok((x, y, z))
    }
}