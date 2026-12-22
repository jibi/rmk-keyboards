use std::error::Error;
use std::time::Duration;

use clap::Parser;
use hidapi::{BusType, HidApi};

// VIA raw HID application collection (usage page 0xFF60, usage 0x61).
const RAW_HID_USAGE_PAGE: u16 = 0xff60;
const RAW_HID_USAGE: u16 = 0x61;
const BOOTLOADER_JUMP: u8 = 0x0b;

// RP2040 ROM USB descriptors.
const VID: u16 = 0x2e8a;
const PID: u16 = 0x0003;
const INTERFACE: u8 = 1;
const OUT_ENDPOINT: u8 = 0x03;
const IN_ENDPOINT: u8 = 0x84;
const TIMEOUT: Duration = Duration::from_secs(3);

// https://github.com/raspberrypi/pico-sdk/blob/master/src/common/boot_picoboot_headers/include/boot/picoboot.h
const PICOBOOT_MAGIC: u32 = 0x431fd10b;
const COMMAND_TOKEN: u32 = 1;
const PC_REBOOT: u32 = 0x02;
const REBOOT_ARG_SIZE: u32 = 12;
const REBOOT_DELAY_MS: u32 = 500;

#[derive(Parser)]
#[command(version, about)]
enum Reboot {
    Bootsel {
        #[arg(value_name = "VID:PID", value_parser = parse_usb_id)]
        id: (u16, u16),
    },
    Normal,
}

fn parse_usb_id(id: &str) -> Result<(u16, u16), Box<dyn Error + Send + Sync>> {
    let (vid, pid) = id
        .split_once(':')
        .ok_or("expected VID:PID in hexadecimal")?;

    let vid = u16::from_str_radix(vid, 16)?;
    let pid = u16::from_str_radix(pid, 16)?;

    Ok((vid, pid))
}

fn reboot_bootsel(vid: u16, pid: u16) -> Result<(), Box<dyn Error>> {
    let api = HidApi::new()?;

    let devices: Vec<_> = api
        .device_list()
        .filter(|device| {
            device.vendor_id() == vid
                && device.product_id() == pid
                && matches!(device.bus_type(), BusType::Usb)
                && device.usage_page() == RAW_HID_USAGE_PAGE
                && device.usage() == RAW_HID_USAGE
        })
        .collect();

    let keyboard = match devices.as_slice() {
        [device] => device.open_device(&api)?,
        [] => return Err(format!("no matching raw HID interface for {vid:04x}:{pid:04x}").into()),
        _ => return Err(format!("multiple keyboards match {vid:04x}:{pid:04x}").into()),
    };

    // hidapi expects a report ID byte (zero for unnumbered reports),
    // followed by the 32-byte VIA request.
    let mut report = [0u8; 33];
    report[1] = BOOTLOADER_JUMP;
    if keyboard.write(&report)? != report.len() {
        return Err("incomplete HID report write".into());
    }

    println!("Bootloader command sent to {vid:04x}:{pid:04x}");

    Ok(())
}

fn reboot_normal() -> Result<(), Box<dyn Error>> {
    let devices: Vec<_> = rusb::devices()?
        .iter()
        .filter(|device| {
            device.device_descriptor().is_ok_and(|descriptor| {
                descriptor.vendor_id() == VID && descriptor.product_id() == PID
            })
        })
        .collect();

    let device = match devices.as_slice() {
        [device] => device.open()?,
        [] => return Err("no RP2040 in BOOTSEL mode found".into()),
        _ => return Err("multiple RP2040 devices in BOOTSEL mode".into()),
    };

    // Dropping the handle releases the interface claim, even if the device disconnects.
    device.claim_interface(INTERFACE)?;

    // PC_REBOOT: no data phase, zero PC/SP for normal boot, 500 ms delay.
    let words = [
        PICOBOOT_MAGIC,
        COMMAND_TOKEN,
        PC_REBOOT | (REBOOT_ARG_SIZE << 8), // Command ID and argument size
        0,                                  // Transfer length
        0,                                  // PC
        0,                                  // SP
        REBOOT_DELAY_MS,
        0,
    ]
    .map(u32::to_le_bytes);

    let command = words.as_flattened();
    if device.write_bulk(OUT_ENDPOINT, command, TIMEOUT)? != command.len() {
        return Err("incomplete PICOBOOT command write".into());
    }

    if device.read_bulk(IN_ENDPOINT, &mut [0u8; 1], TIMEOUT)? != 0 {
        return Err("unexpected PICOBOOT acknowledgement".into());
    }

    println!("Reboot command sent to RP2040");

    Ok(())
}

fn run(command: Reboot) -> Result<(), Box<dyn Error>> {
    match command {
        Reboot::Bootsel { id: (vid, pid) } => reboot_bootsel(vid, pid),
        Reboot::Normal => reboot_normal(),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    run(Reboot::parse())
}
