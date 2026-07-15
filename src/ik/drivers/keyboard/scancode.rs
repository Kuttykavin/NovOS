//! PS/2 Scancode Set 1 → ASCII translation

pub struct ScancodeSet;

/// Translate a PS/2 scancode (set 1) to an ASCII character
/// Returns None for non-printable keys (shift, ctrl, etc.)
pub fn translate(scancode: u8, shift: bool) -> Option<u8> {
    const MAP: [u8; 85] = [
        0, 0x1B, b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'0', b'-', b'=', 0x08, b'\t',
        b'q', b'w', b'e', b'r', b't', b'y', b'u', b'i', b'o', b'p', b'[', b']', b'\n', 0, b'a', b's',
        b'd', b'f', b'g', b'h', b'j', b'k', b'l', b';', b'\'', b'`', 0, b'\\', b'z', b'x', b'c', b'v',
        b'b', b'n', b'm', b',', b'.', b'/', 0, b'*', 0, b' ', 0, 0, // 59 = F1
        0x82, // 60 = 0x3C = F2
        0, 0, 0, 0, 0, 0, 0, 0, 0, // F3-F10
        0, 0, // NumLock, ScrollLock
        0, // 71 = Home
        0x83, // 72 = Up
        0, // 73 = PgUp
        0, // 74 = -
        0x85, // 75 = Left
        0, // 76 = Center
        0x86, // 77 = Right
        0, // 78 = +
        0, // 79 = End
        0x84, // 80 = Down
        0, // 81 = PgDn
        0, // 82 = Insert
        0x7F, // 83 = Delete
    ];

    const SHIFT_MAP: [u8; 85] = [
        0, 0x1B, b'!', b'@', b'#', b'$', b'%', b'^', b'&', b'*', b'(', b')', b'_', b'+', 0x08, b'\t',
        b'Q', b'W', b'E', b'R', b'T', b'Y', b'U', b'I', b'O', b'P', b'{', b'}', b'\n', 0, b'A', b'S',
        b'D', b'F', b'G', b'H', b'J', b'K', b'L', b':', b'"', b'~', 0, b'|', b'Z', b'X', b'C', b'V',
        b'B', b'N', b'M', b'<', b'>', b'?', 0, b'*', 0, b' ', 0, 0,
        0x82, // F2
        0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
        0, 0x83, 0, 0, 0x85, 0, 0x86, 0, 0, 0x84, 0, 0, 0x7F
    ];

    let map = if shift { &SHIFT_MAP } else { &MAP };
    if (scancode as usize) < map.len() {
        let c = map[scancode as usize];
        if c != 0 { Some(c) } else { None }
    } else {
        None
    }
}
