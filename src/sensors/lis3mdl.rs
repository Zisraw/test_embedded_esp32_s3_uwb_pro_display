use embedded_hal::i2c::I2c as I2cTrait;

const MAG_ADDR: u8 = 0x1C;

const MAG_CTRL_REG1: u8 = 0x20;
const MAG_CTRL_REG3: u8 = 0x22;
const MAG_OUTX_L: u8 = 0x28;    

pub struct Lis3mdl<I> {
    i2c: I,
}

impl<I, E> Lis3mdl< I>
where
    I: I2cTrait<Error = E>,
{
    pub fn new(i2c: I) -> Self {
        Self { i2c }
    }

    pub fn init(&mut self) -> Result<(), E> {       
        self.i2c.write(MAG_ADDR, &[MAG_CTRL_REG1, 0x70])?;

        self.i2c.write(MAG_ADDR, &[MAG_CTRL_REG3, 0x00])?;

        Ok(())
    }

    pub fn read_raw(&mut self) -> Result<(i16, i16, i16), E> {
        let mut data = [0u8; 6];

        self.i2c.write_read(MAG_ADDR, &[MAG_OUTX_L], &mut data)?;

        let x = (data[0] as i16) | ((data[1] as i16) << 8);
        let y = (data[2] as i16) | ((data[3] as i16) << 8);
        let z = (data[4] as i16) | ((data[5] as i16) << 8);

        Ok((x, y, z))
    }
}