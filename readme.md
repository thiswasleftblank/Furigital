# Furigital
(C) Copyright 2026, thiswasleftblank.

## What is Furigital?
Furigital is free & open-source fursuit software!
It is the software behind my protogen fursuit head project.
</br>You can learn more about this project [here](youtube.com/@thiswasleftblank-yt).

### Backstory
Furitigtal was inspired by the Apple Vison Pro and AR glasses in a few ways. Protogens are all about technology and being futuristic, and I wanted to take that to the extreme.
</br>I wanted a protogen head that could do a lot more than just look like a protogen. I wanted fancy things like a Heads-Up Display (HUD) and fancy temprature management. I wanted to see how extreme things could go before there was nothing else more.
</br>So, I present to you, Furigital!

### Roadmap
> **NOTICE:**
> </br>This roadmap can change at any point, and the project can be adandoned before points in the roadmap are reached.
> </br>Please keep in mind, this project is done for fun, and is not professional software developed by a full team.
> </br> I am a single developer, not a million-dollar company.

- 2027:
    - (Jan 1) **Version 1.0 "Avalanche" Base Release**:
        - Passthrough mode
        - Built-In HUD

    - (Apr 1) **Version 2.0 "Blizzard" Standard Release**: 
        - HUD API for custom HUD widgets
        - Animations
        - Custom controllers for device input
        - Hardware Requirements Change *(Displays: 240p -> 1440p, RAM: 1GB -> 4GB)*

    - (Jun 20) **Version 3.0 "Derecho" MAJOR Release**:
        - Happy 17th birthday, [thiswasleftblank](github.com/thiswasleftblank)!
        - Android Sync
        - Notification API
        - Desktop Window API (floating windows)
        - System Apps 1.0 (Settings, Messages, etc)
        - System HUD Settings

    - (Sep 1) **Version 4.0 "Eclipse" MAJOR Release**:
        - Wayland Desktop Window support

## Furigital Requirements
> **NOTICE:**
> </br>Furigital is **not** compatible with the Raspberry Pi 4 or lower. It requires RP1 for SPI output to displays and camera input.
> </br>It has not been tested on the Raspberry Pi 4, and is not promised to work.

|Requirements||||
-|-|-|-
1x  | Raspberry Pi 5            | 1GB+ RAM, 32GB microSD    | The computer powering everything.
2x  | GC9A01-based SPI display  | 240x240                   | The displays used inside the head.
1x  | OV5647-based Pi Camera    | 720P @ 60FPS              | The camera used for passthrough.
1x  | BNO055                    |                           | The IMU telling where everything is.

## Attaching the hardware
Before we can start working on anything software, we need to set up our hardware.
We are going to be using `/dev/spidev0.0` and `/dev/spidev0.1` to talk to the displays, and V4L2 (RP1 CFE) over MIPI CSI-2 for the camera.


## Setting up Alpine Linux
If you aren't using the pre-made Raspberry Pi 5 image of Furigital, you can set up Alpine Linux yourself using the following commands.
</br>[**I highly recommend you just use the pre-made image.**](NotImplemented)

### Enabling `/dev/spidev0.0`
On a fresh install of alpine, if you run `ls -l /dev/spidev*`, you will only see `/dev/spidev10.0`.
We have to enable `/dev/spidev0.0` by modifying `/boot/config.txt`.

</br>**Write enable to config.txt.**
```shell
echo "dtparam=spi=on" >> /boot/config.txt
```
*Update the config file to enable `spidev0.0`*

</br>**Reboot to enable.**
```shell
reboot
```
*reboot the system*

</br>**Now verify it's enabled.**
```shell
ls -l /dev/spidev*
```

### Enabling `/dev/i2c`

```shell
echo "dtparam=i2c_arm=on" >> /boot/config.txt
```

```shell
echo i2c-dev > /etc/modules-load.d/i2c.conf
```

### The `spidev` buffer
So, by default, the `spidev` buffer is only 4096 bytes. We are going to set it to 128 KiB.

</br>**Run this here command:**
```shell
sed -i 's/$/ spidev.bufsiz=131072/' /boot/cmdline.txt
```
*set the buffer size to 128 KiB*

</br>**Now reboot.**
```shell
reboot
```
*reboot the system*

</br>**Once done, verify the buffer size changed.**
```shell
cat /sys/module/spidev/parameters/bufsiz
```
*read the spidev buffer size*

### Enabling the camera
To use the cameras on Alpine Linux, we again need to edit boot.txt.
This is going to get very annoying very quickly, I promise.

</br>**Enable camera auto-detection.**
```shell
echo "camera_auto_detect=1" >> /boot/config.txt"
```
*Enable auto-detection of cameras in boot configuration*

</br>**Get required services to talk to the camera.**
```shell
apk add v4l-utils
```
*Install v4l-utils*