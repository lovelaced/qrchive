#![no_main]
#![no_std]
extern crate alloc;
use alloc::{string::String, vec, vec::Vec};
use ethabi::{encode, decode, Token, ParamType};
use polkavm_derive::polkavm_export;
use simplealloc::SimpleAlloc;
use uapi::{HostFn, HostFnImpl as api, StorageFlags, ReturnFlags};
use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};

#[global_allocator]
static ALLOCATOR: SimpleAlloc<1048576> = SimpleAlloc::new(); // 1MB allocator for SVG generation

// Storage key prefixes
const PREFIX_RECEIPT_COUNT: u8 = 1;
const PREFIX_RECEIPT_FROM: u8 = 2;
const PREFIX_RECEIPT_TO: u8 = 3;
const PREFIX_RECEIPT_VALUE: u8 = 4;
const PREFIX_RECEIPT_TIMESTAMP: u8 = 5;
const PREFIX_RECEIPT_STYLE: u8 = 6;
const PREFIX_RECEIPT_BLOCK: u8 = 7;
const PREFIX_RECEIPT_BALANCE: u8 = 8;

// Function selectors
const SELECTOR_SEND_WITH_RECEIPT: [u8; 4] = [0xac, 0x3c, 0x19, 0x97]; // sendWithReceipt(address,uint8)
const SELECTOR_GET_RECEIPT: [u8; 4] = [0xb6, 0x3e, 0x6a, 0xc3]; // getReceipt(uint256)
const SELECTOR_GET_RECEIPT_COUNT: [u8; 4] = [0x04, 0x08, 0x75, 0xfc]; // getReceiptCount()
const SELECTOR_GET_RECEIPT_DATA: [u8; 4] = [0xa0, 0x39, 0xcd, 0xdf]; // getReceiptData(uint256)
const SELECTOR_TEST_SVG: [u8; 4] = [0x11, 0x22, 0x33, 0x44]; // testSvg() - debug function

// Art style constants
const STYLE_GEOMETRIC: u8 = 0;
const STYLE_MINIMAL: u8 = 1;
const STYLE_ORGANIC: u8 = 2;
const STYLE_CYBERPUNK: u8 = 3;

// Storage key helpers
fn get_receipt_count_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_COUNT;
    key
}

fn get_receipt_from_key(receipt_id: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_FROM;
    key[1..5].copy_from_slice(&receipt_id.to_le_bytes());
    key
}

fn get_receipt_to_key(receipt_id: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_TO;
    key[1..5].copy_from_slice(&receipt_id.to_le_bytes());
    key
}

fn get_receipt_value_key(receipt_id: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_VALUE;
    key[1..5].copy_from_slice(&receipt_id.to_le_bytes());
    key
}

fn get_receipt_timestamp_key(receipt_id: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_TIMESTAMP;
    key[1..5].copy_from_slice(&receipt_id.to_le_bytes());
    key
}

fn get_receipt_style_key(receipt_id: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_STYLE;
    key[1..5].copy_from_slice(&receipt_id.to_le_bytes());
    key
}

fn get_receipt_block_key(receipt_id: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_BLOCK;
    key[1..5].copy_from_slice(&receipt_id.to_le_bytes());
    key
}

fn get_receipt_balance_key(receipt_id: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    key[0] = PREFIX_RECEIPT_BALANCE;
    key[1..5].copy_from_slice(&receipt_id.to_le_bytes());
    key
}

// Storage helpers
fn save_address(key: &[u8; 32], address: &[u8; 20]) {
    api::set_storage(StorageFlags::empty(), key, address);
}

fn get_address(key: &[u8; 32]) -> Option<[u8; 20]> {
    let mut buffer = [0u8; 20];
    match api::get_storage(StorageFlags::empty(), key, &mut &mut buffer[..]) {
        Ok(_) => Some(buffer),
        Err(_) => None,
    }
}

fn save_u8(key: &[u8; 32], value: u8) {
    api::set_storage(StorageFlags::empty(), key, &[value]);
}

fn get_u8(key: &[u8; 32]) -> u8 {
    let mut buffer = [0u8; 1];
    match api::get_storage(StorageFlags::empty(), key, &mut &mut buffer[..]) {
        Ok(_) => buffer[0],
        Err(_) => 0,
    }
}

fn save_u32(key: &[u8; 32], value: u32) {
    api::set_storage(StorageFlags::empty(), key, &value.to_le_bytes());
}

fn get_u32(key: &[u8; 32]) -> u32 {
    let mut buffer = [0u8; 4];
    match api::get_storage(StorageFlags::empty(), key, &mut &mut buffer[..]) {
        Ok(_) => u32::from_le_bytes(buffer),
        Err(_) => 0,
    }
}

fn save_u64(key: &[u8; 32], value: u64) {
    api::set_storage(StorageFlags::empty(), key, &value.to_le_bytes());
}

fn get_u64(key: &[u8; 32]) -> u64 {
    let mut buffer = [0u8; 8];
    match api::get_storage(StorageFlags::empty(), key, &mut &mut buffer[..]) {
        Ok(_) => u64::from_le_bytes(buffer),
        Err(_) => 0,
    }
}

fn save_u128(key: &[u8; 32], value: u128) {
    api::set_storage(StorageFlags::empty(), key, &value.to_le_bytes());
}

fn get_u128(key: &[u8; 32]) -> u128 {
    let mut buffer = [0u8; 16];
    match api::get_storage(StorageFlags::empty(), key, &mut &mut buffer[..]) {
        Ok(_) => u128::from_le_bytes(buffer),
        Err(_) => 0,
    }
}

fn get_origin() -> [u8; 20] {
    let mut origin = [0u8; 20];
    api::caller(&mut origin);
    origin
}

fn get_timestamp() -> u64 {
    let mut timestamp_bytes = [0u8; 32];
    api::now(&mut timestamp_bytes);
    let mut timestamp_u64_bytes = [0u8; 8];
    timestamp_u64_bytes.copy_from_slice(&timestamp_bytes[0..8]);
    u64::from_le_bytes(timestamp_u64_bytes)
}

// String/SVG utilities
fn u128_to_string(mut n: u128) -> String {
    if n == 0 {
        return String::from("0");
    }

    let mut digits = Vec::new();
    while n > 0 {
        digits.push((b'0' + (n % 10) as u8) as char);
        n /= 10;
    }
    digits.iter().rev().collect()
}

// Convert wei to PAS with decimal places
fn wei_to_pas_string(wei: u128) -> String {
    const DECIMALS: u128 = 1_000_000_000_000_000_000; // 10^18

    let whole = wei / DECIMALS;
    let fraction = wei % DECIMALS;

    let mut result = u128_to_string(whole);
    result.push('.');

    // Add 4 decimal places
    let frac_str = u128_to_string(fraction);
    let decimals_to_show = 4;
    let leading_zeros = 18 - frac_str.len();

    for i in 0..decimals_to_show {
        if i < leading_zeros {
            result.push('0');
        } else {
            let idx = i - leading_zeros;
            if idx < frac_str.len() {
                result.push(frac_str.chars().nth(idx).unwrap_or('0'));
            } else {
                result.push('0');
            }
        }
    }

    result.push_str(" PAS");
    result
}

fn address_to_short_hex(addr: &[u8; 20]) -> String {
    let mut result = String::from("0x");
    for i in 0..4 {
        result.push(hex_char(addr[i] >> 4));
        result.push(hex_char(addr[i] & 0x0f));
    }
    result.push_str("...");
    for i in 16..20 {
        result.push(hex_char(addr[i] >> 4));
        result.push(hex_char(addr[i] & 0x0f));
    }
    result
}

fn hex_char(n: u8) -> char {
    match n {
        0..=9 => (b'0' + n) as char,
        10..=15 => (b'a' + n - 10) as char,
        _ => '0',
    }
}

// QR Code Generation - Link to block page on BlockScout
fn generate_qr_svg_for_block(block_number: u64) -> String {
    // BlockScout block page URL
    let mut url = String::with_capacity(80);
    url.push_str("https://blockscout-passet-hub.parity-testnet.parity.io/block/");
    url.push_str(&u128_to_string(block_number as u128));

    // Generate QR code - version 4 should handle ~70 char URL (33x33 modules)
    let version_4_size = Version::new(4).buffer_len();
    let mut temp_buf = vec![0u8; version_4_size];
    let mut out_buf = vec![0u8; version_4_size];

    let qr = match QrCode::encode_text(
        &url,
        &mut temp_buf,
        &mut out_buf,
        QrCodeEcc::Low,
        Version::MIN,
        Version::new(4),
        None,
        true
    ) {
        Ok(qr) => qr,
        Err(_) => {
            return String::new();
        }
    };

    // Render with optimizations
    render_qr_as_svg(&qr)
}

fn render_qr_as_svg(qr: &QrCode) -> String {
    let size = qr.size();
    let border = 2; // Required quiet zone for scanning
    let s = 2; // Scale

    // Pre-calculate capacity
    let module_count = size as usize * size as usize;
    let estimated_capacity = 100 + (module_count * 14 / 2);
    let mut svg = String::with_capacity(estimated_capacity);

    svg.push_str("<g transform='translate(475,25)'>");

    // Background with border
    let bg = (size + border * 2) as u32 * s;
    svg.push_str("<rect width='");
    svg.push_str(&u128_to_string(bg as u128));
    svg.push_str("' height='");
    svg.push_str(&u128_to_string(bg as u128));
    svg.push_str("' fill='#fff'/><path d='");

    // Render modules with border offset
    for y in 0..size {
        for x in 0..size {
            if qr.get_module(x, y) {
                let px = ((x + border) as u32) * s;
                let py = ((y + border) as u32) * s;

                svg.push('M');
                svg.push_str(&u128_to_string(px as u128));
                svg.push(',');
                svg.push_str(&u128_to_string(py as u128));
                svg.push_str("h2v2h-2z");
            }
        }
    }

    svg.push_str("' fill='#000'/></g>");
    svg
}

// Generate seed hash with maximum entropy
fn generate_seed(from: &[u8; 20], to: &[u8; 20], value: u128, timestamp: u64, balance: u128, receipt_id: u32, block_number: u64) -> [u8; 32] {
    let mut data = [0u8; 96]; // Maximum entropy sources
    data[0..20].copy_from_slice(from);
    data[20..40].copy_from_slice(to);
    data[40..56].copy_from_slice(&value.to_le_bytes());
    data[56..64].copy_from_slice(&timestamp.to_le_bytes());
    data[64..80].copy_from_slice(&balance.to_le_bytes());
    data[80..84].copy_from_slice(&receipt_id.to_le_bytes());
    data[84..92].copy_from_slice(&block_number.to_le_bytes());
    data[92..96].copy_from_slice(&[0xde, 0xad, 0xbe, 0xef]); // Salt

    let mut hash = [0u8; 32];
    api::hash_keccak_256(&data, &mut hash);
    hash
}

// Get a larger random number from seed for more variation
fn get_param_u16(seed: &[u8; 32], offset: usize) -> u16 {
    let idx1 = offset % 32;
    let idx2 = (offset + 1) % 32;
    u16::from_le_bytes([seed[idx1], seed[idx2]])
}

// Extract visual parameters from seed hash
fn get_color_from_seed(seed: &[u8; 32], offset: usize) -> (u8, u8, u8) {
    let r = seed[offset % 32];
    let g = seed[(offset + 1) % 32];
    let b = seed[(offset + 2) % 32];
    (r, g, b)
}

fn get_param_u8(seed: &[u8; 32], offset: usize) -> u8 {
    seed[offset % 32]
}

// Helper to build strings without format! macro
fn append_str(s: &mut String, text: &str) {
    s.push_str(text);
}

fn append_u8_as_str(s: &mut String, n: u8) {
    if n >= 100 {
        s.push((b'0' + (n / 100)) as char);
    }
    if n >= 10 {
        s.push((b'0' + ((n / 10) % 10)) as char);
    }
    s.push((b'0' + (n % 10)) as char);
}

fn append_u32_as_str(s: &mut String, n: u32) {
    let s_num = u128_to_string(n as u128);
    s.push_str(&s_num);
}

// SVG Art Generation Functions

// Business receipt with fully integrated text
fn generate_business_receipt(receipt_id: u32, from: &[u8; 20], to: &[u8; 20], value: u128, timestamp: u64, block_number: u64, _seed: &[u8; 32]) -> String {
    let mut svg = String::new();

    // Professional background
    svg.push_str("<rect width='600' height='400' fill='#fafafa'/>");

    // Subtle grid pattern
    svg.push_str("<defs><pattern id='grid' width='20' height='20' patternUnits='userSpaceOnUse'>");
    svg.push_str("<path d='M 20 0 L 0 0 0 20' fill='none' stroke='#e5e5e5' stroke-width='0.5'/>");
    svg.push_str("</pattern></defs>");
    svg.push_str("<rect width='600' height='400' fill='url(#grid)'/>");

    // Border frame
    svg.push_str("<rect x='15' y='15' width='570' height='370' fill='none' stroke='#2563eb' stroke-width='2'/>");
    svg.push_str("<rect x='20' y='20' width='560' height='360' fill='none' stroke='#2563eb' stroke-width='0.5'/>");

    // Header
    svg.push_str("<rect x='20' y='20' width='560' height='60' fill='#2563eb' opacity='0.05'/>");
    svg.push_str("<text x='40' y='52' font-family='sans-serif' font-size='20' font-weight='bold' fill='#2563eb'>PAYMENT RECEIPT</text>");
    svg.push_str("<text x='40' y='68' font-family='monospace' font-size='10' fill='#64748b'>Receipt #");
    svg.push_str(&u128_to_string(receipt_id as u128));
    svg.push_str("</text>");

    // Transaction details section
    svg.push_str("<text x='40' y='110' font-family='sans-serif' font-size='11' font-weight='bold' fill='#1e293b'>TRANSACTION DETAILS</text>");

    // From - full address
    svg.push_str("<text x='40' y='135' font-family='sans-serif' font-size='10' fill='#64748b'>From</text>");
    svg.push_str("<text x='40' y='150' font-family='monospace' font-size='8' fill='#1e293b'>0x");
    for byte in from.iter() {
        svg.push(hex_char(byte >> 4));
        svg.push(hex_char(byte & 0x0f));
    }
    svg.push_str("</text>");

    // To - full address
    svg.push_str("<text x='40' y='175' font-family='sans-serif' font-size='10' fill='#64748b'>To</text>");
    svg.push_str("<text x='40' y='190' font-family='monospace' font-size='8' fill='#1e293b'>0x");
    for byte in to.iter() {
        svg.push(hex_char(byte >> 4));
        svg.push(hex_char(byte & 0x0f));
    }
    svg.push_str("</text>");

    // Amount section (prominent)
    svg.push_str("<rect x='40' y='210' width='240' height='60' fill='#2563eb' opacity='0.05' rx='4'/>");
    svg.push_str("<text x='50' y='230' font-family='sans-serif' font-size='10' fill='#64748b'>AMOUNT</text>");
    svg.push_str("<text x='50' y='255' font-family='monospace' font-size='20' font-weight='bold' fill='#2563eb'>");
    svg.push_str(&wei_to_pas_string(value));
    svg.push_str("</text>");

    // Timestamp and block
    svg.push_str("<text x='40' y='295' font-family='sans-serif' font-size='9' fill='#64748b'>Block: ");
    svg.push_str(&u128_to_string(block_number as u128));
    svg.push_str("</text>");
    svg.push_str("<text x='40' y='310' font-family='sans-serif' font-size='9' fill='#64748b'>Time: ");
    svg.push_str(&u128_to_string(timestamp as u128));
    svg.push_str("</text>");

    // Ornate verification seal (wax seal style) - using pre-defined decorative elements

    // Outer decorative ring with scalloped effect
    svg.push_str("<circle cx='480' cy='170' r='52' fill='#2563eb' opacity='0.05'/>");
    svg.push_str("<circle cx='480' cy='170' r='50' fill='none' stroke='#2563eb' stroke-width='3' stroke-dasharray='8,4' opacity='0.15'/>");

    // Multiple ornate circles
    svg.push_str("<circle cx='480' cy='170' r='46' fill='none' stroke='#2563eb' stroke-width='1.5' opacity='0.2'/>");
    svg.push_str("<circle cx='480' cy='170' r='42' fill='none' stroke='#2563eb' stroke-width='0.8' opacity='0.25'/>");
    svg.push_str("<circle cx='480' cy='170' r='38' fill='none' stroke='#2563eb' stroke-width='2.5' opacity='0.3'/>");

    // Decorative cross/star pattern (4-pointed)
    svg.push_str("<path d='M 480 132 L 484 160 L 480 168 L 476 160 Z' fill='#2563eb' opacity='0.2'/>");
    svg.push_str("<path d='M 480 208 L 484 180 L 480 172 L 476 180 Z' fill='#2563eb' opacity='0.2'/>");
    svg.push_str("<path d='M 442 170 L 470 174 L 478 170 L 470 166 Z' fill='#2563eb' opacity='0.2'/>");
    svg.push_str("<path d='M 518 170 L 490 174 L 482 170 L 490 166 Z' fill='#2563eb' opacity='0.2'/>");

    // Inner decorative elements (fleur-de-lis style points)
    svg.push_str("<path d='M 480 155 L 483 163 L 480 170 L 477 163 Z' fill='#2563eb' opacity='0.25'/>");
    svg.push_str("<path d='M 480 185 L 483 177 L 480 170 L 477 177 Z' fill='#2563eb' opacity='0.25'/>");

    // Ornate dotted ring
    svg.push_str("<circle cx='480' cy='170' r='34' fill='none' stroke='#2563eb' stroke-width='0.5' stroke-dasharray='2,3' opacity='0.3'/>");

    // Central badge with double border
    svg.push_str("<rect x='465' y='160' width='30' height='20' fill='none' stroke='#2563eb' stroke-width='1.5' opacity='0.3' rx='2'/>");
    svg.push_str("<rect x='467' y='162' width='26' height='16' fill='none' stroke='#2563eb' stroke-width='0.5' opacity='0.4' rx='1'/>");

    // Text with serif font (classical)
    svg.push_str("<text x='480' y='168' font-family='serif' font-size='8' font-weight='bold' fill='#2563eb' text-anchor='middle'>VERIFIED</text>");
    svg.push_str("<text x='480' y='176' font-family='serif' font-size='5' fill='#2563eb' text-anchor='middle' opacity='0.8'>BLOCKCHAIN</text>");

    // Corner flourishes (decorative)
    svg.push_str("<path d='M 465 155 Q 462 152 465 149' fill='none' stroke='#2563eb' stroke-width='0.8' opacity='0.2'/>");
    svg.push_str("<path d='M 495 155 Q 498 152 495 149' fill='none' stroke='#2563eb' stroke-width='0.8' opacity='0.2'/>");

    // Footer note
    svg.push_str("<text x='40' y='360' font-family='sans-serif' font-size='8' fill='#94a3b8'>This receipt is cryptographically secured and permanently stored on the Polkadot blockchain.</text>");

    svg
}

fn generate_geometric_art(_seed: &[u8; 32], _value: u128) -> String {
    // Placeholder - business style handles its own layout
    String::new()
}

fn generate_minimal_art(seed: &[u8; 32], _value: u128) -> String {
    let mut svg = String::new();

    // Scandinavian/Apple minimal style - generous whitespace, single accent color
    svg.push_str("<rect width='600' height='400' fill='#f0efef'/>");

    // Subtle top accent bar - width varies dramatically
    let bar_width = (get_param_u16(seed, 0) % 400) + 100;
    svg.push_str("<rect x='0' y='0' width='");
    svg.push_str(&u128_to_string(bar_width as u128));
    svg.push_str("' height='4' fill='#2563eb'/>");

    // Multiple vertical lines with varying positions
    let line_count = (get_param_u8(seed, 2) % 3) + 1;
    for i in 0..line_count {
        let x_pos = (get_param_u16(seed, 3 + i as usize * 2) % 540) + 30;
        svg.push_str("<rect x='");
        svg.push_str(&u128_to_string(x_pos as u128));
        svg.push_str("' y='30' width='2' height='340' fill='#2563eb' opacity='0.15'/>");
    }

    // Circles - positions and sizes vary widely
    let circle_count = (get_param_u8(seed, 10) % 3) + 1;
    for i in 0..circle_count {
        let cx = (get_param_u16(seed, 11 + i as usize * 4) % 500) + 50;
        let cy = (get_param_u16(seed, 12 + i as usize * 4) % 300) + 50;
        let r = (get_param_u16(seed, 13 + i as usize * 4) % 40) + 30;

        svg.push_str("<circle cx='");
        svg.push_str(&u128_to_string(cx as u128));
        svg.push_str("' cy='");
        svg.push_str(&u128_to_string(cy as u128));
        svg.push_str("' r='");
        svg.push_str(&u128_to_string(r as u128));
        svg.push_str("' fill='none' stroke='#2563eb' stroke-width='1' opacity='0.1'/>");
    }

    // Corner marks in random corners
    let corner_bits = get_param_u8(seed, 20);
    if corner_bits & 0x01 != 0 {
        svg.push_str("<path d='M 570 30 L 570 50 M 550 30 L 570 30' stroke='#2563eb' stroke-width='1.5' opacity='0.2'/>");
    }
    if corner_bits & 0x02 != 0 {
        svg.push_str("<path d='M 30 30 L 30 50 M 30 30 L 50 30' stroke='#2563eb' stroke-width='1.5' opacity='0.2'/>");
    }
    if corner_bits & 0x04 != 0 {
        svg.push_str("<path d='M 570 370 L 570 350 M 550 370 L 570 370' stroke='#2563eb' stroke-width='1.5' opacity='0.2'/>");
    }
    if corner_bits & 0x08 != 0 {
        svg.push_str("<path d='M 30 370 L 30 350 M 30 370 L 50 370' stroke='#2563eb' stroke-width='1.5' opacity='0.2'/>");
    }

    svg
}

fn generate_organic_art(seed: &[u8; 32], _value: u128) -> String {
    let mut svg = String::new();

    // Eco-friendly/natural style - earth tones, organic shapes
    svg.push_str("<rect width='600' height='400' fill='#E7E4D2'/>");

    // Subtle texture (recycled paper effect)
    svg.push_str("<rect width='600' height='400' fill='url(#paper)' opacity='0.3'/>");
    svg.push_str("<defs><pattern id='paper' width='4' height='4' patternUnits='userSpaceOnUse'>");
    svg.push_str("<circle cx='2' cy='2' r='0.5' fill='#d4c5a9' opacity='0.2'/>");
    svg.push_str("</pattern></defs>");

    // Multiple organic flowing curves - dramatically different positions
    let curve_count = (get_param_u8(seed, 0) % 3) + 2;
    for i in 0..curve_count {
        let y = (get_param_u16(seed, 1 + i as usize * 2) % 250) as u32 + 50;
        let height_var = (get_param_u16(seed, 2 + i as usize * 2) % 60) as u32 + 20;

        svg.push_str("<path d='M 50 ");
        svg.push_str(&u128_to_string(y as u128));
        svg.push_str(" Q 200 ");
        svg.push_str(&u128_to_string((y as i32 - height_var as i32).max(30) as u128));
        svg.push_str(" 350 ");
        svg.push_str(&u128_to_string((y + height_var) as u128));
        svg.push_str(" T 550 ");
        svg.push_str(&u128_to_string(y as u128));
        svg.push_str("' stroke='#697C5E' stroke-width='");
        svg.push_str(&u128_to_string((2 + i) as u128));
        svg.push_str("' fill='none' opacity='0.2'/>");
    }

    // Leaf-inspired elements - many leaves, varying positions and sizes
    let leaf_count = (get_param_u8(seed, 10) % 5) + 4;
    for i in 0..leaf_count {
        let lx = (get_param_u16(seed, 11 + i as usize * 5) % 500) + 50;
        let ly = (get_param_u16(seed, 12 + i as usize * 5) % 300) + 50;
        let rx = (get_param_u16(seed, 13 + i as usize * 5) % 35) + 15;
        let ry = (get_param_u16(seed, 14 + i as usize * 5) % 25) + 8;
        let rotation = (get_param_u16(seed, 15 + i as usize * 5) % 360);

        let color = if i % 2 == 0 { "#99AA76" } else { "#697C5E" };
        let opacity = if i % 2 == 0 { "0.1" } else { "0.12" };

        svg.push_str("<ellipse cx='");
        svg.push_str(&u128_to_string(lx as u128));
        svg.push_str("' cy='");
        svg.push_str(&u128_to_string(ly as u128));
        svg.push_str("' rx='");
        svg.push_str(&u128_to_string(rx as u128));
        svg.push_str("' ry='");
        svg.push_str(&u128_to_string(ry as u128));
        svg.push_str("' fill='");
        svg.push_str(color);
        svg.push_str("' opacity='");
        svg.push_str(opacity);
        svg.push_str("' transform='rotate(");
        svg.push_str(&u128_to_string(rotation as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string(lx as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string(ly as u128));
        svg.push_str(")'/>");
    }

    svg
}

fn generate_cyberpunk_art(seed: &[u8; 32], _value: u128) -> String {
    let mut svg = String::new();

    // Technical/Digital fintech style - dark with neon accents, professional
    svg.push_str("<rect width='600' height='400' fill='#0f0f1e'/>");

    // Glassmorphism panel (frosted glass effect)
    svg.push_str("<rect x='40' y='40' width='520' height='320' fill='#1a1a2e' opacity='0.6' rx='8'/>");

    // Choose neon color based on seed
    let neon_color = match get_param_u8(seed, 0) % 3 {
        0 => "#00D9FF", // Cyan
        1 => "#8338EC", // Purple
        _ => "#FF006E", // Pink
    };

    svg.push_str("<rect x='40' y='40' width='520' height='320' fill='none' stroke='");
    svg.push_str(neon_color);
    svg.push_str("' stroke-width='1' opacity='0.3' rx='8'/>");

    // Geometric grid pattern (circuit board inspired)
    svg.push_str("<defs><pattern id='circuit' width='40' height='40' patternUnits='userSpaceOnUse'>");
    svg.push_str("<path d='M 0 20 L 20 20 M 20 0 L 20 40' stroke='#00D9FF' stroke-width='0.5' opacity='0.1'/>");
    svg.push_str("</pattern></defs>");
    svg.push_str("<rect width='600' height='400' fill='url(#circuit)'/>");

    // Multiple neon accent lines - positions and lengths vary dramatically
    let line_count = (get_param_u8(seed, 1) % 4) + 3;
    for i in 0..line_count {
        let x = (get_param_u16(seed, 2 + i as usize * 3) % 500) + 60;
        let y = (get_param_u16(seed, 3 + i as usize * 3) % 250) + 60;
        let len = (get_param_u16(seed, 4 + i as usize * 3) % 300) + 100;

        let line_color = match i % 3 {
            0 => "#00D9FF",
            1 => "#8338EC",
            _ => "#FF006E",
        };

        svg.push_str("<line x1='");
        svg.push_str(&u128_to_string(x as u128));
        svg.push_str("' y1='");
        svg.push_str(&u128_to_string(y as u128));
        svg.push_str("' x2='");
        svg.push_str(&u128_to_string((x + len) as u128));
        svg.push_str("' y2='");
        svg.push_str(&u128_to_string(y as u128));
        svg.push_str("' stroke='");
        svg.push_str(line_color);
        svg.push_str("' stroke-width='");
        svg.push_str(&u128_to_string((i % 2 + 1) as u128));
        svg.push_str("' opacity='0.5'/>");
    }

    // Digital corner brackets (HUD style)
    svg.push_str("<path d='M 40 60 L 40 40 L 60 40' stroke='#00D9FF' stroke-width='2' opacity='0.5' fill='none'/>");
    svg.push_str("<path d='M 560 60 L 560 40 L 540 40' stroke='#00D9FF' stroke-width='2' opacity='0.5' fill='none'/>");
    svg.push_str("<path d='M 40 340 L 40 360 L 60 360' stroke='#00D9FF' stroke-width='2' opacity='0.5' fill='none'/>");
    svg.push_str("<path d='M 560 340 L 560 360 L 540 360' stroke='#00D9FF' stroke-width='2' opacity='0.5' fill='none'/>");

    // Multiple blockchain hexagons - positions vary widely
    let hex_count = (get_param_u8(seed, 20) % 3) + 2;
    for i in 0..hex_count {
        let hex_x = (get_param_u16(seed, 21 + i as usize * 3) % 450) + 100;
        let hex_y = (get_param_u16(seed, 22 + i as usize * 3) % 250) + 70;
        let s = (get_param_u16(seed, 23 + i as usize * 3) % 15) + 12;

        svg.push_str("<path d='M ");
        svg.push_str(&u128_to_string(hex_x as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string(hex_y as u128));
        svg.push_str(" L ");
        svg.push_str(&u128_to_string((hex_x + s) as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string((hex_y + s/2) as u128));
        svg.push_str(" L ");
        svg.push_str(&u128_to_string((hex_x + s) as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string((hex_y + s*2) as u128));
        svg.push_str(" L ");
        svg.push_str(&u128_to_string(hex_x as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string((hex_y + s*2 + s/2) as u128));
        svg.push_str(" L ");
        let safe_x = if hex_x > s { hex_x - s } else { 50 };
        svg.push_str(&u128_to_string(safe_x as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string((hex_y + s*2) as u128));
        svg.push_str(" L ");
        let safe_x = if hex_x > s { hex_x - s } else { 50 };
        svg.push_str(&u128_to_string(safe_x as u128));
        svg.push_str(" ");
        svg.push_str(&u128_to_string((hex_y + s/2) as u128));
        svg.push_str(" Z' fill='none' stroke='#FF006E' stroke-width='1.5' opacity='0.4'/>");
    }

    svg
}

fn generate_receipt_svg(receipt_id: u32, from: &[u8; 20], to: &[u8; 20], value: u128, timestamp: u64, style: u8, block_number: u64, balance: u128) -> String {
    let seed = generate_seed(from, to, value, timestamp, balance, receipt_id, block_number);

    // Pre-allocate large capacity to avoid reallocations
    let mut svg = String::with_capacity(20000);
    svg.push_str("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 600 400'>");

    // For business style, integrate text into the receipt design
    if style == 0 {
        // Business style with integrated text
        svg.push_str(&generate_business_receipt(receipt_id, from, to, value, timestamp, block_number, &seed));
    } else {
        // Other styles - generate art background
        let art = match style {
            STYLE_MINIMAL => generate_minimal_art(&seed, value),
            STYLE_ORGANIC => generate_organic_art(&seed, value),
            STYLE_CYBERPUNK => generate_cyberpunk_art(&seed, value),
            _ => generate_minimal_art(&seed, value),
        };
        svg.push_str(&art);
    }

    // Add QR code linking to block
    let qr_svg = generate_qr_svg_for_block(block_number);
    if !qr_svg.is_empty() {
        svg.push_str(&qr_svg);
    } else {
        // Fallback: show that QR generation failed
        svg.push_str("<rect x='470' y='20' width='100' height='100' fill='red'/>");
        svg.push_str("<text x='520' y='75' font-size='12' fill='white' text-anchor='middle'>QR Failed</text>");
    }

    // Add receipt info footer ONLY for non-business styles (business has integrated text)
    if style != 0 {
        let bg_color = if style == STYLE_CYBERPUNK { "rgba(15,15,30,0.95)" } else { "rgba(255,255,255,0.95)" };
        let text_color = if style == STYLE_CYBERPUNK { "#00D9FF" } else { "rgb(40,40,40)" };

    svg.push_str("<rect x='0' y='320' width='600' height='80' fill='");
    svg.push_str(bg_color);
    svg.push_str("'/>");

    // Receipt ID
    svg.push_str("<text x='20' y='335' font-family='monospace' font-size='10' fill='");
    svg.push_str(text_color);
    svg.push_str("'>Receipt #");
    svg.push_str(&u128_to_string(receipt_id as u128));
    svg.push_str("</text>");

    // From address - full
    svg.push_str("<text x='20' y='350' font-family='monospace' font-size='7' fill='");
    svg.push_str(text_color);
    svg.push_str("'>From: 0x");
    for byte in from.iter() {
        svg.push(hex_char(byte >> 4));
        svg.push(hex_char(byte & 0x0f));
    }
    svg.push_str("</text>");

    // To address - full
    svg.push_str("<text x='20' y='365' font-family='monospace' font-size='7' fill='");
    svg.push_str(text_color);
    svg.push_str("'>To: 0x");
    for byte in to.iter() {
        svg.push(hex_char(byte >> 4));
        svg.push(hex_char(byte & 0x0f));
    }
    svg.push_str("</text>");

    // Value (convert from wei to PAS)
    svg.push_str("<text x='320' y='365' font-family='monospace' font-size='14' font-weight='bold' fill='");
    svg.push_str(text_color);
    svg.push_str("'>");
    svg.push_str(&wei_to_pas_string(value));
    svg.push_str("</text>");

    // Timestamp
    svg.push_str("<text x='320' y='382' font-family='monospace' font-size='10' fill='");
    svg.push_str(text_color);
    svg.push_str("'>Time: ");
    svg.push_str(&u128_to_string(timestamp as u128));
    svg.push_str("</text>");
    } // End of non-business style footer

    svg.push_str("</svg>");
    svg
}

// Main contract functions

fn send_with_receipt(recipient: [u8; 20], style: u8) -> u32 {
    let from = get_origin();

    // Get value being sent (32 bytes per docs)
    let mut value_bytes = [0u8; 32];
    api::value_transferred(&mut value_bytes);
    // Take first 16 bytes as u128
    let mut value_u128_bytes = [0u8; 16];
    value_u128_bytes.copy_from_slice(&value_bytes[0..16]);
    let value = u128::from_le_bytes(value_u128_bytes);

    assert!(value > 0, "NO_VALUE_SENT");

    // Forward the value to the recipient
    // Use call with empty data to transfer value
    use uapi::CallFlags;

    // Reserve some gas for the rest of the function
    let gas_to_forward = if api::ref_time_left() > 200_000 {
        api::ref_time_left() - 100_000
    } else {
        api::ref_time_left() / 2
    };

    let result = api::call(
        CallFlags::empty(),
        &recipient,
        gas_to_forward,     // Reserve gas for storage operations
        u64::MAX,           // proof_size
        &[u8::MAX; 32],    // deposit limit (no limit)
        &value_bytes,      // Value to transfer
        &[],               // No call data (simple transfer)
        None,              // Don't capture output
    );

    // If transfer fails, revert with specific error
    if result.is_err() {
        api::return_value(ReturnFlags::REVERT, b"TRANSFER_TO_RECIPIENT_FAILED");
    }

    // Store receipt
    let receipt_id = get_u32(&get_receipt_count_key());

    save_address(&get_receipt_from_key(receipt_id), &from);
    save_address(&get_receipt_to_key(receipt_id), &recipient);
    save_u128(&get_receipt_value_key(receipt_id), value);
    save_u64(&get_receipt_timestamp_key(receipt_id), get_timestamp());
    save_u8(&get_receipt_style_key(receipt_id), style);

    // Store block number
    let mut block_number_bytes = [0u8; 32];
    api::block_number(&mut block_number_bytes);
    let mut block_number_u64_bytes = [0u8; 8];
    block_number_u64_bytes.copy_from_slice(&block_number_bytes[0..8]);
    let block_number = u64::from_le_bytes(block_number_u64_bytes);
    save_u64(&get_receipt_block_key(receipt_id), block_number);

    // Store sender's balance (post-transfer) for seed generation
    let mut balance_bytes = [0u8; 32];
    api::balance(&mut balance_bytes);
    let mut balance_u128_bytes = [0u8; 16];
    balance_u128_bytes.copy_from_slice(&balance_bytes[0..16]);
    let sender_balance = u128::from_le_bytes(balance_u128_bytes);
    save_u128(&get_receipt_balance_key(receipt_id), sender_balance);

    save_u32(&get_receipt_count_key(), receipt_id + 1);

    // Emit event for UI tracking
    let mut event_data = [0u8; 32];
    event_data[0..4].copy_from_slice(&receipt_id.to_le_bytes());
    event_data[4..24].copy_from_slice(&from);
    let topics = [[0x01; 32]]; // ReceiptCreated event topic
    api::deposit_event(&topics, &event_data);

    receipt_id
}

fn get_receipt(receipt_id: u32) -> String {
    // Validate receipt exists
    let from = match get_address(&get_receipt_from_key(receipt_id)) {
        Some(addr) => addr,
        None => return String::from("ERROR: RECEIPT_NOT_FOUND"),
    };
    let to = match get_address(&get_receipt_to_key(receipt_id)) {
        Some(addr) => addr,
        None => return String::from("ERROR: RECEIPT_DATA_CORRUPTED"),
    };
    let value = get_u128(&get_receipt_value_key(receipt_id));
    let timestamp = get_u64(&get_receipt_timestamp_key(receipt_id));
    let style = get_u8(&get_receipt_style_key(receipt_id));
    let block_number = get_u64(&get_receipt_block_key(receipt_id));
    let balance = get_u128(&get_receipt_balance_key(receipt_id));

    generate_receipt_svg(receipt_id, &from, &to, value, timestamp, style, block_number, balance)
}

fn get_receipt_count() -> u32 {
    get_u32(&get_receipt_count_key())
}

fn get_receipt_data(receipt_id: u32) -> (bool, [u8; 20], [u8; 20], u128, u64, u8, u64) {
    let from_opt = get_address(&get_receipt_from_key(receipt_id));
    if from_opt.is_none() {
        return (false, [0u8; 20], [0u8; 20], 0, 0, 0, 0);
    }

    let from = from_opt.unwrap();
    let to = get_address(&get_receipt_to_key(receipt_id)).unwrap();
    let value = get_u128(&get_receipt_value_key(receipt_id));
    let timestamp = get_u64(&get_receipt_timestamp_key(receipt_id));
    let style = get_u8(&get_receipt_style_key(receipt_id));
    let block_number = get_u64(&get_receipt_block_key(receipt_id));

    (true, from, to, value, timestamp, style, block_number)
}

// Dispatch function
fn dispatch(selector: [u8; 4], data: &[u8]) {
    match selector {
        SELECTOR_SEND_WITH_RECEIPT => {
            let decoded = decode(&[ParamType::Address, ParamType::Uint(8)], data)
                .expect("Failed to decode params");
            let mut recipient = [0u8; 20];
            if let Token::Address(addr) = &decoded[0] {
                recipient.copy_from_slice(&addr.0);
            }
            let style = if let Token::Uint(s) = &decoded[1] {
                s.as_u32() as u8
            } else {
                0
            };

            let receipt_id = send_with_receipt(recipient, style);
            api::return_value(ReturnFlags::empty(), &encode(&[Token::Uint(receipt_id.into())]));
        },
        SELECTOR_GET_RECEIPT => {
            let decoded = decode(&[ParamType::Uint(256)], data)
                .expect("Failed to decode params");
            let receipt_id = if let Token::Uint(id) = &decoded[0] {
                id.as_u32()
            } else {
                0
            };

            // Check if receipt exists first
            let from_opt = get_address(&get_receipt_from_key(receipt_id));
            if from_opt.is_none() {
                api::return_value(ReturnFlags::REVERT, b"RECEIPT_NOT_FOUND");
                return;
            }

            let svg = get_receipt(receipt_id);

            // If SVG is empty, something failed during generation
            if svg.is_empty() {
                api::return_value(ReturnFlags::REVERT, b"SVG_GENERATION_FAILED");
                return;
            }

            api::return_value(ReturnFlags::empty(), &encode(&[Token::String(svg)]));
        },
        SELECTOR_GET_RECEIPT_COUNT => {
            let count = get_receipt_count();
            api::return_value(ReturnFlags::empty(), &encode(&[Token::Uint(count.into())]));
        },
        SELECTOR_GET_RECEIPT_DATA => {
            let decoded = decode(&[ParamType::Uint(256)], data)
                .expect("Failed to decode params");
            let receipt_id = if let Token::Uint(id) = &decoded[0] {
                id.as_u32()
            } else {
                0
            };

            let (exists, from, to, value, timestamp, style, block_number) = get_receipt_data(receipt_id);

            if !exists {
                api::return_value(ReturnFlags::REVERT, b"RECEIPT_NOT_FOUND");
            }

            api::return_value(ReturnFlags::empty(), &encode(&[Token::Tuple(vec![
                Token::Address(from.into()),
                Token::Address(to.into()),
                Token::Uint(value.into()),
                Token::Uint(timestamp.into()),
                Token::Uint(style.into()),
                Token::Uint(block_number.into())
            ])]));
        },
        _ => {
            // Accept as fallback (for plain value transfers)
            api::return_value(ReturnFlags::empty(), &[]);
        }
    }
}

#[no_mangle]
#[polkavm_export]
pub extern "C" fn deploy() {
    // Initialize receipt count to 0
    save_u32(&get_receipt_count_key(), 0);
}

#[no_mangle]
#[polkavm_export]
pub extern "C" fn call() {
    let length = api::call_data_size() as usize;
    if length < 4 {
        api::return_value(ReturnFlags::REVERT, b"Invalid input");
    }

    let mut selector = [0u8; 4];
    api::call_data_copy(&mut selector, 0);

    let data_len = length.saturating_sub(4).min(10240);
    let mut data = vec![0u8; data_len];
    if data_len > 0 {
        api::call_data_copy(&mut data, 4);
    }

    dispatch(selector, &data);
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    unsafe {
        core::arch::asm!("unimp");
        core::hint::unreachable_unchecked();
    }
}
