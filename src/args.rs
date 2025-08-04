use clap::Parser;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Vendor ID of the HID device (hexadecimal)
    #[arg(short = 'v', long, value_parser = parse_hex)]
    pub vid: u16,

    /// Product ID of the HID device (hexadecimal)
    #[arg(short = 'p', long, value_parser = parse_hex)]
    pub pid: u16,

    /// Product Vender Page (ex: 0xff<Vendor Byte>)
    #[arg(short = 'i', long, value_parser = parse_hex)]
    pub interface: Option<u16>,

    /// Product Vender Page (ex: 0xff<Vendor Byte>)
    #[arg(short = 'u', long, value_parser = parse_hex)]
    pub usagepage: Option<u16>,

    /// Product Vender Page (ex: 0xff<Vendor Byte>)
    #[arg(short = 'a', long, value_parser = parse_hex)]
    pub page: Option<u16>,
}

fn parse_hex(s: &str) -> Result<u16, String> {
    let s = s.trim_start_matches("0x");
    u16::from_str_radix(s, 16).map_err(|e| e.to_string())
}