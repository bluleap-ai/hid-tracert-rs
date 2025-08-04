use hidapi::{HidApi, HidDevice};
use std::env;
use std::ffi::{CString, CStr};

pub mod args;
use clap::Parser;

const HID_REPORT_SIZE: usize = 64;

#[derive(Clone)]
struct MyHidReportIn {
    interface: i32,
    usage_page: u16,
    page: u16,
    path: CString
}

async fn hid_interface_read(hidpath: &MyHidReportIn) {
    if let Ok(_hid_api) = HidApi::new() {
        loop {
            if let Ok(_device) = _hid_api.open_path(&hidpath.path) {
                println!("Started Listening on {} {} {} {:?}", hidpath.interface, hidpath.usage_page, hidpath.page, hidpath.path);
    
                loop {
                    let mut buf = [0u8; HID_REPORT_SIZE];
                    match _device.read(&mut buf) {
                        Ok(_size) => {
                            // Trim trailing zeroes
                            let trimmed = buf
                            .iter()
                            .rev()
                            .skip_while(|&&b| b == 0)
                            .collect::<Vec<_>>();
                            let bragi_protocol_out_buf = trimmed.iter().rev().map(|&&b| b).collect::<Vec<u8>>();
                            println!("{} {:x} {:x} {:4x}<- {:x?}", chrono::Utc::now().to_rfc3339(), hidpath.interface, hidpath.page, hidpath.usage_page, bragi_protocol_out_buf);
                        }
                        Err(_e) => {
                            eprintln!("Can't read data from {:?} due to {}, try open again", hidpath.path, _e);
                            break;
                        }
                    }
                }
            } else {
                eprintln!("Can't open device on path {:?}", hidpath.path);
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            }
        }

    } else {
        eprintln!("Can't create new HidApi");
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = args::Args::parse();

    let vid = args.vid;
    let pid = args.pid;
    let interface = args.interface;
    let usagepage = args.usagepage;
    let page = args.page;
    
    let api = HidApi::new()?;

    let mut found = false;
    let mut found_hid_input_interfaces: Vec<MyHidReportIn> = Vec::new();

    for device in api.device_list() {
        if device.vendor_id() == vid && device.product_id() == pid {
            found = true;
            println!("--------------------------------------");
            println!("Device found:");
            println!("VID:           {:04x}", device.vendor_id());
            println!("PID:           {:04x}", device.product_id());
            println!("Manufacturer:  {:?}", device.manufacturer_string());
            println!("Product:       {:?}", device.product_string());
            println!("Serial Number: {:?}", device.serial_number());
            println!("Path:          {:?}", device.path());
            println!("Release:       {:?}", device.release_number());
            println!("Usage Page:    {:?}", device.usage_page());
            println!("Usage:         {:?}", device.usage());
            println!("Interface:     {:?}", device.interface_number());
            found_hid_input_interfaces.push(
                MyHidReportIn {
                    interface: device.interface_number(),
                    usage_page: device.usage_page(),
                    page: device.usage(),
                    path: device.path().into()
                }
            );
        }
    }


    if !found {
        println!("No device found with VID=0x{:04x}, PID=0x{:04x}", vid, pid);
    } else {
        for _hid_in_interface in found_hid_input_interfaces {
            if let (Some(interface), Some(usagepage), Some(page)) = (args.interface, args.usagepage, args.page) {
                // All values are defined, and you can use interface, usagepage, and page here
                println!("interface: {}, usagepage: {}, page: {}", interface, usagepage, page);
                if _hid_in_interface.interface == interface as i32 && _hid_in_interface.usage_page == usagepage && _hid_in_interface.page == page {
                    tokio::task::spawn(async move {
                        hid_interface_read(&_hid_in_interface).await;
        
                    });
                    break;
                }
            } else {
                tokio::task::spawn(async move {
                    hid_interface_read(&_hid_in_interface).await;
    
                });
            }
        }
    }

    loop {
        // println!("Main");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await
    }
}
