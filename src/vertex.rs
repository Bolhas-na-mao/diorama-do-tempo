use bytemuck::{Pod, Zeroable};

/// Um vértice, com os campos na mesma ordem em que a GPU vai ler.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    position: [f32; 2],
    color: [f32; 3],
}

impl Vertex {
    /// Explica à GPU como separar os bytes do buffer em vértices.
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3],
    };
}

/// Rosa do Bolhas, amarelo do Sol e um roxo escuro, em valores lineares.
pub const TRIANGLE: [Vertex; 3] = [
    Vertex {
        position: [0.0, 0.6],
        color: [0.879, 0.386, 0.991],
    },
    Vertex {
        position: [-0.6, -0.5],
        color: [1.0, 0.630, 0.188],
    },
    Vertex {
        position: [0.6, -0.5],
        color: [0.033, 0.025, 0.034],
    },
];
