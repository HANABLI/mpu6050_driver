## MPU6050 Driver

This project provides a Rust driver for the MPU60xx series (such as MPU6000, MPU6050), a 6-DOF Inertial Measurement Unit (IMU) integrating a 3-axis accelerometer and 3-axis gyroscope.

- The driver allows embedded Rust applications to efficiently interface with the device using I²C.

This repository contains the sensor driver files to be included, or linked directly as a git submodule.

To clone the content of this module, use the command line:

```bash
git clone https://github.com/HANABLI/mpu6050.git
```

Some examples of driver usage can be found [here]()

- Call let mpu6050_sensor = mpu6050::Mpu6050Senor::new(MPU6050_DEVICE_ADDRESS, i2c) to create a mpu6050 sensor instance.
- Then call mpu6050_sensor.init() to wake up the sensor and you can use mpu6050_sensor.read_acceleration_data_raw() to read x, y and z coordinates.
