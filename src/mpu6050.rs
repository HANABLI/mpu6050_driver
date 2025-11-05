use core::result::{Result, Result::*};

//import the trait or interface
use crate::register;
use embedded_hal::i2c::I2c;

pub struct Mpu6050<T> {
    i2c_interface: T,
    device_address: u8,
}

impl<T: I2c> Mpu6050<T> {
    pub fn new(i2c_interface: T, device_address: u8) -> Self {
        Self {
            device_address,
            i2c_interface,
        }
    }

    pub fn init(&mut self) -> Result<(), T::Error> {
        self.write_byte(register::MPU6050_REG_PWR_MGMT_1, 0x00)
    }

    fn write_byte(&mut self, reg_addr: u8, reg_value: u8) -> Result<(), T::Error> {
        let buffer: [u8; 2] = [reg_addr, reg_value];
        self.i2c_interface.write(self.device_address, &buffer)
    }

    fn read_byte(&mut self, reg_addr: u8) -> Result<u8, T::Error> {
        let mut read_buffer = [0u8];
        self.i2c_interface
            .write_read(self.device_address, &[reg_addr], &mut read_buffer)?;
        Ok(read_buffer[0])
    }

    fn read_n_byte(&mut self, reg_addr: u8, read_buf: &mut [u8]) -> Result<(), T::Error> {
        self.i2c_interface
            .write_read(self.device_address, &[reg_addr], read_buf)
    }

    pub fn read_acceleration_data_raw(&mut self) -> Result<[i16; 3], T::Error> {
        let mut read_buffer = [0; 6];
        self.read_n_byte(register::MPU6050_REG_ACCEL_READ, &mut read_buffer)?;
        let x = i16::from_be_bytes([read_buffer[0], read_buffer[1]]);
        let y = i16::from_be_bytes([read_buffer[2], read_buffer[3]]);
        let z = i16::from_be_bytes([read_buffer[4], read_buffer[5]]);
        Ok([x, y, z])
    }

    pub fn set_low_pass_filter(&mut self, dlpf_cfg: u8) -> Result<(), T::Error> {
        self.write_byte(register::MPU6050_REG_DLPF, dlpf_cfg)
    }
}
