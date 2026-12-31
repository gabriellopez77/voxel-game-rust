pub trait ShaderTypeAlignment {
    const ALIGNMENT: usize;
}

impl ShaderTypeAlignment for i64 { const ALIGNMENT: usize = 8; }
impl ShaderTypeAlignment for u64 { const ALIGNMENT: usize = 8; }

impl ShaderTypeAlignment for i32 { const ALIGNMENT: usize = 4; }
impl ShaderTypeAlignment for u32 { const ALIGNMENT: usize = 4; }

impl ShaderTypeAlignment for f32 { const ALIGNMENT: usize = 4; }
