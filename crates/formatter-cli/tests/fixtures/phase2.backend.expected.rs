static A:    u8  = 1;
static LONG: u64 = 2;

struct S {
    a:      u8,
    longer: u8,
}

enum E {
    A      = 0,
    Longer = 1,
}

fn f() {
    a       = 1;
    longer += 2;
    bits  <<= 3;
}

fn inspect(x: u32) -> u32 {
    match x {
        0   => 10,
        100 => 20,
        _   => 30,
    }
}
