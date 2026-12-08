static A:    u8  = 1;
static LONG: u64 = 2;

struct Image {
    x:     u32,
    width: u64,
}

union Bits {
    x:    u32,
    long: u64,
}

enum Mode {
    A    = 0,
    Long = 1,
}

enum Payload {
    Data {
        x:    u32,
        long: u64,
    },
}

fn create(
    x:     u32,
    width: u64,
) -> Image {
    let mut descriptor = Image {
        x:     x,
        width: width,
    };
    descriptor.x     = 1;
    descriptor.width = 2;
    match x {
        0 | 1 => descriptor.x = 3,
        _     => descriptor.x = 4,
    };
    descriptor
}

fn update(mut value: u64, shift: u32) -> u64 {
    value   = 1;
    value  += 1;
    value  -= 1;
    value  *= 2;
    value  /= 2;
    value  %= 8;
    value  &= 7;
    value  |= 8;
    value  ^= 3;
    value <<= shift;
    value >>= shift;
    value
}
