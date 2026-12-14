use bytemuck::{Pod, Zeroable};

/// Uma estrela do catálogo, do jeito que a GPU lê. Ângulos em graus.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Star {
    /// A "longitude" do céu: de 0 a 360, contada a partir de onde o Sol está em março.
    right_ascension: f32,
    /// A "latitude" do céu: de -90 (polo sul) a 90 (polo norte).
    declination: f32,
    /// O brilho, ao contrário: quanto menor, mais brilhante. Sirius tem -1,46.
    magnitude: f32,
    /// O índice de cor B-V: negativo é azulado, perto de 0,6 é como o Sol, acima de 1 é alaranjado.
    color: f32,
}

impl Star {
    /// `const fn` pode ser chamada na hora de compilar, para montar a tabela de estrelas.
    pub const fn new(right_ascension: f32, declination: f32, magnitude: f32, color: f32) -> Self {
        Self {
            right_ascension,
            declination,
            magnitude,
            color,
        }
    }

    /// Explica à GPU como ler as estrelas: os quatro números juntos, uma estrela por quadrado.
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Star>() as u64,
        // Avança uma estrela a cada instância, e não a cada vértice.
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x4],
    };
}
