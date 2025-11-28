use glam::{Vec4, Mat4};

/// Rotation in the XW plane
pub fn rot_xw(angle: f32) -> Mat4 {
    let c = angle.cos();
    let s = angle.sin();
    Mat4::from_cols(
        Vec4::new(c, 0.0, 0.0, -s),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 1.0, 0.0),
        Vec4::new(s, 0.0, 0.0, c),
    )
}

/// Rotation in the YW plane
pub fn rot_yw(angle: f32) -> Mat4 {
    let c = angle.cos();
    let s = angle.sin();
    Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, c, 0.0, -s),
        Vec4::new(0.0, 0.0, 1.0, 0.0),
        Vec4::new(0.0, s, 0.0, c),
    )
}

/// Rotation in the ZW plane
pub fn rot_zw(angle: f32) -> Mat4 {
    let c = angle.cos();
    let s = angle.sin();
    Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::new(0.0, 0.0, c, -s),
        Vec4::new(0.0, 0.0, s, c),
    )
}

/// Rotation in the YZ plane (standard 3D rotation)
pub fn rot_yz(angle: f32) -> Mat4 {
    let c = angle.cos();
    let s = angle.sin();
    Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, c, -s, 0.0),
        Vec4::new(0.0, s, c, 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    )
}

/// Generate the 16 vertices of a 4D tesseract (hypercube)
/// Centered at origin with edge length 2 (from -1 to +1 in each dimension)
pub fn generate_tesseract() -> Vec<Vec4> {
    let mut vertices = Vec::with_capacity(16);
    
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            for z in [-1.0, 1.0] {
                for w in [-1.0, 1.0] {
                    vertices.push(Vec4::new(x, y, z, w));
                }
            }
        }
    }
    
    vertices
}

/// Generate edge pairs for the tesseract wireframe
/// Returns pairs of vertex indices
pub fn generate_tesseract_edges() -> Vec<[u32; 2]> {
    let mut edges = Vec::new();
    
    // For a tesseract, each vertex connects to 4 neighbors (one in each dimension)
    for i in 0u32..16 {
        let x = (i >> 3) & 1;
        let y = (i >> 2) & 1;
        let z = (i >> 1) & 1;
        let w = i & 1;
        
        // Connect to neighbor in each dimension if we're at the "lower" end
        if x == 0 {
            let j = i | 0b1000;
            edges.push([i, j]);
        }
        if y == 0 {
            let j = i | 0b0100;
            edges.push([i, j]);
        }
        if z == 0 {
            let j = i | 0b0010;
            edges.push([i, j]);
        }
        if w == 0 {
            let j = i | 0b0001;
            edges.push([i, j]);
        }
    }
    
    edges
}

/// Update tesseract vertices by applying 4D rotations
pub fn update_tesseract(vertices: &mut [Vec4], dt: f32) {
    // Rotate in multiple 4D planes for rich hyperdimensional motion
    let xw_rotation = rot_xw(dt * 0.5);   // Rotate in XW plane
    let yw_rotation = rot_yw(dt * 0.3);   // Rotate in YW plane
    let zw_rotation = rot_zw(dt * 0.4);   // Rotate in ZW plane
    let yz_rotation = rot_yz(dt * 0.6);   // Rotate in YZ plane (3D rotation)
    
    // Combine all rotations for complex 4D motion
    let combined = xw_rotation * yw_rotation * zw_rotation * yz_rotation;
    
    for vertex in vertices.iter_mut() {
        *vertex = combined * (*vertex);
    }
}

