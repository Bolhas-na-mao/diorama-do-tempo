/// Converte uma cor hexadecimal, como 0xF1A7FE, para os valores lineares da GPU.
pub fn rgb(hex: u32) -> [f32; 3] {
    let channel = |shift: u32| {
        let value = (hex >> shift) & 0xFF;
        (value as f32 / 255.0).powf(2.2)
    };
    [channel(16), channel(8), channel(0)]
}
