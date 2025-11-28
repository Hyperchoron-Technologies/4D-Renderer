# 4D Tesseract Renderer

A real-time 4D to 3D holographic renderer built with Rust, demonstrating true 4-dimensional mathematics by projecting a rotating tesseract (8-cube hypercube) into 3D space.

## Features

- **True 4D Math**: Implements genuine 4D rotations in XW, YW, ZW, and YZ planes
- **Perspective Projection**: Projects 4D vertices to 3D using perspective division
- **Real-time Rendering**: Hardware-accelerated wireframe rendering using wgpu
- **Interactive Camera**: Fly around the hologram with WASD movement and mouse look
- **Hologram Display**: Shows the tesseract inside a bounding cube for reference

## Requirements

- Rust 1.70 or later
- A GPU with Vulkan, Metal, or DirectX 12 support

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run --release
```

## Controls

- **Mouse**: Click and drag to look around (click to lock cursor)
- **W/S**: Move forward/backward
- **A/D**: Strafe left/right
- **Space**: Move up
- **Left Shift**: Move down
- **Escape**: Unlock cursor

## How It Works

### 4D Mathematics (`math4d.rs`)

The tesseract exists in true 4D space with 16 vertices (2^4), where each vertex has coordinates (x, y, z, w). The rotation matrices operate in 4D:

- **XW Rotation**: Rotates in the plane formed by X and W axes
- **YW Rotation**: Rotates in the plane formed by Y and W axes
- **ZW Rotation**: Rotates in the plane formed by Z and W axes
- **YZ Rotation**: Standard 3D rotation for additional visual interest

### 4D → 3D Projection (`project4d.rs`)

Uses perspective projection from 4D to 3D:

```
(x, y, z, w) → (x/(r-w), y/(r-w), z/(r-w))
```

Where `r = 4.0` is the distance from the 4D viewpoint to the projection hyperplane. This is analogous to how we project 3D to 2D on a screen.

### 3D Rendering (`render3d.rs`)

- **wgpu**: Modern graphics API abstraction supporting Vulkan/Metal/DX12
- **Wireframe**: Line-based rendering for clear visualization
- **Camera**: First-person 3D camera with perspective projection
- **Dynamic Geometry**: Vertex buffer updated each frame with projected vertices

## Project Structure

```
src/
 ├─ main.rs         - Event loop, window management, and coordination
 ├─ math4d.rs       - 4D vectors, rotations, and tesseract generation
 ├─ project4d.rs    - 4D to 3D projection mathematics
 └─ render3d.rs     - wgpu renderer, camera, and shaders
```

## Technical Details

- **Language**: Rust 2021 Edition
- **Graphics**: wgpu 0.18 (WebGPU API)
- **Windowing**: winit 0.29
- **Math**: glam 0.24 (high-performance vector math)
- **Shaders**: WGSL (WebGPU Shading Language)

## Extending

The modular design makes it easy to:

- Add more 4D shapes (simplex, cross-polytope, etc.)
- Implement different projection methods (orthographic, stereographic)
- Add color based on W-depth
- Implement 4D slicing (show 3D cross-sections)
- Add lighting and shading

## License

This is a demonstration project for educational purposes.

