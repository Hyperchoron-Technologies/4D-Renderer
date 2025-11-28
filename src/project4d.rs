use glam::{Vec3, Vec4};

/// Distance from 4D viewpoint to projection hyperplane
const PROJECTION_DISTANCE: f32 = 4.0;

/// Project a 4D point to 3D using perspective projection
/// Maps (x, y, z, w) → (x', y', z') where each component is divided by (r - w)
pub fn project_point(v: Vec4) -> Vec3 {
    let distance = PROJECTION_DISTANCE - v.w;
    
    // Avoid division by zero or negative distances
    let distance = if distance.abs() < 0.1 { 0.1 } else { distance };
    
    Vec3::new(
        v.x / distance,
        v.y / distance,
        v.z / distance,
    )
}

/// Project a slice of 4D vertices to 3D
pub fn project_vertices(vs: &[Vec4]) -> Vec<Vec3> {
    vs.iter().map(|&v| project_point(v)).collect()
}

