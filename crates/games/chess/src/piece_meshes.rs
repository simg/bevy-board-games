// Procedural mesh generation for chess pieces
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use crate::pieces::PieceType;

/// Create detailed mesh for a chess piece based on its type
pub fn create_chess_piece_mesh(meshes: &mut ResMut<Assets<Mesh>>, piece_type: PieceType) -> Handle<Mesh> {
    match piece_type {
        PieceType::Pawn => meshes.add(create_pawn_mesh()),
        PieceType::Knight => meshes.add(create_knight_mesh()),
        PieceType::Bishop => meshes.add(create_bishop_mesh()),
        PieceType::Rook => meshes.add(create_rook_mesh()),
        PieceType::Queen => meshes.add(create_queen_mesh()),
        PieceType::King => meshes.add(create_king_mesh()),
    }
}

/// Create a pawn mesh - small sphere on top of a cylindrical base
fn create_pawn_mesh() -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::default());
    
    let segments = 16;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    
    // Base cylinder (wider)
    let base_height = 0.15;
    let base_radius = 0.25;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices, 
                 base_radius, base_height, 0.0, segments);
    
    // Middle cylinder (narrower)
    let middle_height = 0.25;
    let middle_radius = 0.18;
    let middle_y = base_height;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 middle_radius, middle_height, middle_y, segments);
    
    // Top sphere
    let sphere_radius = 0.2;
    let sphere_y = base_height + middle_height;
    add_sphere(&mut positions, &mut normals, &mut uvs, &mut indices,
               sphere_radius, sphere_y, segments, segments / 2);
    
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    
    mesh
}

/// Create a rook mesh - castle tower with crenellations
fn create_rook_mesh() -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::default());
    
    let segments = 16;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    
    // Base
    let base_height = 0.15;
    let base_radius = 0.3;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 base_radius, base_height, 0.0, segments);
    
    // Main tower body
    let tower_height = 0.4;
    let tower_radius = 0.25;
    let tower_y = base_height;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 tower_radius, tower_height, tower_y, segments);
    
    // Top rim (slightly wider)
    let rim_height = 0.08;
    let rim_radius = 0.28;
    let rim_y = base_height + tower_height;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 rim_radius, rim_height, rim_y, segments);
    
    // Add crenellations (battlements) using boxes
    let crenel_count = 8;
    let crenel_height = 0.12;
    let crenel_width = 0.08;
    let top_y = base_height + tower_height + rim_height;
    
    for i in 0..crenel_count {
        if i % 2 == 0 {  // Every other position
            let angle = (i as f32 / crenel_count as f32) * std::f32::consts::TAU;
            let x = rim_radius * angle.cos();
            let z = rim_radius * angle.sin();
            add_box(&mut positions, &mut normals, &mut uvs, &mut indices,
                   x, top_y + crenel_height / 2.0, z,
                   crenel_width, crenel_height, crenel_width);
        }
    }
    
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    
    mesh
}

/// Create a knight mesh - more stylized with head-like protrusion
fn create_knight_mesh() -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::default());
    
    let segments = 16;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    
    // Base
    let base_height = 0.15;
    let base_radius = 0.28;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 base_radius, base_height, 0.0, segments);
    
    // Body (tapered cylinder)
    let body_height = 0.35;
    let body_y = base_height;
    add_tapered_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                        0.22, 0.18, body_height, body_y, segments);
    
    // "Head" - elongated sphere offset forward
    let head_size = 0.22;
    let head_y = base_height + body_height - 0.05;
    let head_offset = 0.12;  // Offset forward
    add_ellipsoid(&mut positions, &mut normals, &mut uvs, &mut indices,
                 head_offset, head_y, 0.0, head_size * 0.8, head_size, head_size * 0.8,
                 segments, segments / 2);
    
    // "Mane" - small protrusion on top
    add_box(&mut positions, &mut normals, &mut uvs, &mut indices,
           head_offset, head_y + head_size * 0.6, 0.0,
           0.12, 0.18, 0.08);
    
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    
    mesh
}

/// Create a bishop mesh - tall cone with decorative top
fn create_bishop_mesh() -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::default());
    
    let segments = 16;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    
    // Base
    let base_height = 0.15;
    let base_radius = 0.28;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 base_radius, base_height, 0.0, segments);
    
    // Middle sphere (decorative bulge)
    let middle_radius = 0.20;
    let middle_y = base_height + 0.05;
    add_sphere(&mut positions, &mut normals, &mut uvs, &mut indices,
              middle_radius, middle_y, segments, segments / 2);
    
    // Main body (tapered cone)
    let body_height = 0.45;
    let body_y = base_height + 0.15;
    add_tapered_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                        0.18, 0.12, body_height, body_y, segments);
    
    // Top sphere (bishop's hat)
    let top_sphere_radius = 0.14;
    let top_y = body_y + body_height;
    add_sphere(&mut positions, &mut normals, &mut uvs, &mut indices,
              top_sphere_radius, top_y, segments, segments / 2);
    
    // Cross on top (diagonal slit appearance)
    let cross_size = 0.06;
    let cross_y = top_y + top_sphere_radius * 0.6;
    add_box(&mut positions, &mut normals, &mut uvs, &mut indices,
           0.0, cross_y, 0.0,
           cross_size, cross_size * 2.0, cross_size * 0.3);
    
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    
    mesh
}

/// Create a queen mesh - elaborate with multiple tiers and crown
fn create_queen_mesh() -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::default());
    
    let segments = 16;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    
    // Base
    let base_height = 0.15;
    let base_radius = 0.3;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 base_radius, base_height, 0.0, segments);
    
    // Lower body sphere
    let lower_radius = 0.22;
    let lower_y = base_height + 0.05;
    add_sphere(&mut positions, &mut normals, &mut uvs, &mut indices,
              lower_radius, lower_y, segments, segments / 2);
    
    // Middle tapered section
    let middle_height = 0.35;
    let middle_y = base_height + 0.18;
    add_tapered_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                        0.19, 0.14, middle_height, middle_y, segments);
    
    // Upper decorative ring
    let ring_height = 0.08;
    let ring_radius = 0.18;
    let ring_y = middle_y + middle_height;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                ring_radius, ring_height, ring_y, segments);
    
    // Crown points
    let crown_count = 8;
    let crown_height = 0.15;
    let crown_radius = 0.15;
    let crown_y = ring_y + ring_height;
    
    for i in 0..crown_count {
        let angle = (i as f32 / crown_count as f32) * std::f32::consts::TAU;
        let x = crown_radius * angle.cos();
        let z = crown_radius * angle.sin();
        
        // Pointed pyramids for crown
        add_pyramid(&mut positions, &mut normals, &mut uvs, &mut indices,
                   x, crown_y, z, 0.08, crown_height);
    }
    
    // Center crown sphere
    let top_sphere_radius = 0.08;
    let top_y = crown_y + crown_height * 0.7;
    add_sphere(&mut positions, &mut normals, &mut uvs, &mut indices,
              top_sphere_radius, top_y, segments / 2, segments / 4);
    
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    
    mesh
}

/// Create a king mesh - tallest piece with cross on top
fn create_king_mesh() -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::render::render_asset::RenderAssetUsages::default());
    
    let segments = 16;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    
    // Base
    let base_height = 0.15;
    let base_radius = 0.32;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                 base_radius, base_height, 0.0, segments);
    
    // Lower body sphere
    let lower_radius = 0.24;
    let lower_y = base_height + 0.06;
    add_sphere(&mut positions, &mut normals, &mut uvs, &mut indices,
              lower_radius, lower_y, segments, segments / 2);
    
    // Middle tapered section (taller than queen)
    let middle_height = 0.45;
    let middle_y = base_height + 0.22;
    add_tapered_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                        0.20, 0.14, middle_height, middle_y, segments);
    
    // Crown base ring
    let crown_base_height = 0.1;
    let crown_base_radius = 0.18;
    let crown_base_y = middle_y + middle_height;
    add_cylinder(&mut positions, &mut normals, &mut uvs, &mut indices,
                crown_base_radius, crown_base_height, crown_base_y, segments);
    
    // Crown points (fewer and more prominent than queen)
    let crown_count = 4;
    let crown_height = 0.12;
    let crown_radius = 0.16;
    let crown_y = crown_base_y + crown_base_height;
    
    for i in 0..crown_count {
        let angle = (i as f32 / crown_count as f32) * std::f32::consts::TAU;
        let x = crown_radius * angle.cos();
        let z = crown_radius * angle.sin();
        
        add_pyramid(&mut positions, &mut normals, &mut uvs, &mut indices,
                   x, crown_y, z, 0.10, crown_height);
    }
    
    // Cross on top (two intersecting boxes)
    let cross_height = 0.2;
    let cross_thickness = 0.04;
    let cross_width = 0.12;
    let cross_y = crown_y + crown_height * 0.6;
    
    // Vertical bar
    add_box(&mut positions, &mut normals, &mut uvs, &mut indices,
           0.0, cross_y, 0.0,
           cross_thickness, cross_height, cross_thickness);
    
    // Horizontal bar
    add_box(&mut positions, &mut normals, &mut uvs, &mut indices,
           0.0, cross_y + cross_height * 0.35, 0.0,
           cross_width, cross_thickness, cross_thickness);
    
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    
    mesh
}

// === Helper functions for building mesh primitives ===

fn add_cylinder(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    radius: f32,
    height: f32,
    base_y: f32,
    segments: usize,
) {
    let base_idx = positions.len() as u32;
    
    // Side vertices
    for i in 0..=segments {
        let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
        let x = radius * angle.cos();
        let z = radius * angle.sin();
        let u = i as f32 / segments as f32;
        
        // Bottom
        positions.push([x, base_y, z]);
        normals.push([angle.cos(), 0.0, angle.sin()]);
        uvs.push([u, 0.0]);
        
        // Top
        positions.push([x, base_y + height, z]);
        normals.push([angle.cos(), 0.0, angle.sin()]);
        uvs.push([u, 1.0]);
    }
    
    // Side faces
    for i in 0..segments {
        let i0 = base_idx + (i * 2) as u32;
        let i1 = i0 + 1;
        let i2 = i0 + 2;
        let i3 = i0 + 3;
        
        indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
    }
    
    // Caps
    let bottom_center = positions.len() as u32;
    positions.push([0.0, base_y, 0.0]);
    normals.push([0.0, -1.0, 0.0]);
    uvs.push([0.5, 0.5]);
    
    let top_center = positions.len() as u32;
    positions.push([0.0, base_y + height, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    uvs.push([0.5, 0.5]);
    
    for i in 0..segments {
        let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
        let x = radius * angle.cos();
        let z = radius * angle.sin();
        
        // Bottom cap vertex
        let b = positions.len() as u32;
        positions.push([x, base_y, z]);
        normals.push([0.0, -1.0, 0.0]);
        uvs.push([0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin()]);
        
        // Top cap vertex
        let t = positions.len() as u32;
        positions.push([x, base_y + height, z]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin()]);
        
        let next_angle = ((i + 1) as f32 / segments as f32) * std::f32::consts::TAU;
        let next_x = radius * next_angle.cos();
        let next_z = radius * next_angle.sin();
        
        let b_next = positions.len() as u32;
        positions.push([next_x, base_y, next_z]);
        normals.push([0.0, -1.0, 0.0]);
        uvs.push([0.5 + 0.5 * next_angle.cos(), 0.5 + 0.5 * next_angle.sin()]);
        
        let t_next = positions.len() as u32;
        positions.push([next_x, base_y + height, next_z]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([0.5 + 0.5 * next_angle.cos(), 0.5 + 0.5 * next_angle.sin()]);
        
        // Bottom cap triangle
        indices.extend_from_slice(&[bottom_center, b_next, b]);
        
        // Top cap triangle
        indices.extend_from_slice(&[top_center, t, t_next]);
    }
}

fn add_tapered_cylinder(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    bottom_radius: f32,
    top_radius: f32,
    height: f32,
    base_y: f32,
    segments: usize,
) {
    let base_idx = positions.len() as u32;
    
    for i in 0..=segments {
        let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        let u = i as f32 / segments as f32;
        
        // Normal calculation for tapered surface
        let slope = (bottom_radius - top_radius) / height;
        let normal_len = (1.0 + slope * slope).sqrt();
        let nx = cos_a / normal_len;
        let ny = slope / normal_len;
        let nz = sin_a / normal_len;
        
        // Bottom
        positions.push([bottom_radius * cos_a, base_y, bottom_radius * sin_a]);
        normals.push([nx, ny, nz]);
        uvs.push([u, 0.0]);
        
        // Top
        positions.push([top_radius * cos_a, base_y + height, top_radius * sin_a]);
        normals.push([nx, ny, nz]);
        uvs.push([u, 1.0]);
    }
    
    // Side faces
    for i in 0..segments {
        let i0 = base_idx + (i * 2) as u32;
        let i1 = i0 + 1;
        let i2 = i0 + 2;
        let i3 = i0 + 3;
        
        indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
    }
}

fn add_sphere(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    radius: f32,
    center_y: f32,
    lon_segments: usize,
    lat_segments: usize,
) {
    add_ellipsoid(positions, normals, uvs, indices, 
                 0.0, center_y, 0.0, radius, radius, radius,
                 lon_segments, lat_segments);
}

fn add_ellipsoid(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    center_x: f32,
    center_y: f32,
    center_z: f32,
    radius_x: f32,
    radius_y: f32,
    radius_z: f32,
    lon_segments: usize,
    lat_segments: usize,
) {
    let base_idx = positions.len() as u32;
    
    for lat in 0..=lat_segments {
        let theta = (lat as f32 / lat_segments as f32) * std::f32::consts::PI;
        let sin_theta = theta.sin();
        let cos_theta = theta.cos();
        
        for lon in 0..=lon_segments {
            let phi = (lon as f32 / lon_segments as f32) * std::f32::consts::TAU;
            let sin_phi = phi.sin();
            let cos_phi = phi.cos();
            
            let x = center_x + radius_x * sin_theta * cos_phi;
            let y = center_y + radius_y * cos_theta;
            let z = center_z + radius_z * sin_theta * sin_phi;
            
            let nx = sin_theta * cos_phi;
            let ny = cos_theta;
            let nz = sin_theta * sin_phi;
            
            let u = lon as f32 / lon_segments as f32;
            let v = lat as f32 / lat_segments as f32;
            
            positions.push([x, y, z]);
            normals.push([nx, ny, nz]);
            uvs.push([u, v]);
        }
    }
    
    // Generate indices
    for lat in 0..lat_segments {
        for lon in 0..lon_segments {
            let first = base_idx + (lat * (lon_segments + 1) + lon) as u32;
            let second = first + (lon_segments + 1) as u32;
            
            indices.extend_from_slice(&[
                first, second, first + 1,
                second, second + 1, first + 1,
            ]);
        }
    }
}

fn add_box(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    center_x: f32,
    center_y: f32,
    center_z: f32,
    width: f32,
    height: f32,
    depth: f32,
) {
    let base_idx = positions.len() as u32;
    
    let hx = width / 2.0;
    let hy = height / 2.0;
    let hz = depth / 2.0;
    
    // Vertices for each face
    let vertices = [
        // Front face (+Z)
        ([center_x - hx, center_y - hy, center_z + hz], [0.0, 0.0, 1.0], [0.0, 0.0]),
        ([center_x + hx, center_y - hy, center_z + hz], [0.0, 0.0, 1.0], [1.0, 0.0]),
        ([center_x + hx, center_y + hy, center_z + hz], [0.0, 0.0, 1.0], [1.0, 1.0]),
        ([center_x - hx, center_y + hy, center_z + hz], [0.0, 0.0, 1.0], [0.0, 1.0]),
        
        // Back face (-Z)
        ([center_x + hx, center_y - hy, center_z - hz], [0.0, 0.0, -1.0], [0.0, 0.0]),
        ([center_x - hx, center_y - hy, center_z - hz], [0.0, 0.0, -1.0], [1.0, 0.0]),
        ([center_x - hx, center_y + hy, center_z - hz], [0.0, 0.0, -1.0], [1.0, 1.0]),
        ([center_x + hx, center_y + hy, center_z - hz], [0.0, 0.0, -1.0], [0.0, 1.0]),
        
        // Right face (+X)
        ([center_x + hx, center_y - hy, center_z + hz], [1.0, 0.0, 0.0], [0.0, 0.0]),
        ([center_x + hx, center_y - hy, center_z - hz], [1.0, 0.0, 0.0], [1.0, 0.0]),
        ([center_x + hx, center_y + hy, center_z - hz], [1.0, 0.0, 0.0], [1.0, 1.0]),
        ([center_x + hx, center_y + hy, center_z + hz], [1.0, 0.0, 0.0], [0.0, 1.0]),
        
        // Left face (-X)
        ([center_x - hx, center_y - hy, center_z - hz], [-1.0, 0.0, 0.0], [0.0, 0.0]),
        ([center_x - hx, center_y - hy, center_z + hz], [-1.0, 0.0, 0.0], [1.0, 0.0]),
        ([center_x - hx, center_y + hy, center_z + hz], [-1.0, 0.0, 0.0], [1.0, 1.0]),
        ([center_x - hx, center_y + hy, center_z - hz], [-1.0, 0.0, 0.0], [0.0, 1.0]),
        
        // Top face (+Y)
        ([center_x - hx, center_y + hy, center_z + hz], [0.0, 1.0, 0.0], [0.0, 0.0]),
        ([center_x + hx, center_y + hy, center_z + hz], [0.0, 1.0, 0.0], [1.0, 0.0]),
        ([center_x + hx, center_y + hy, center_z - hz], [0.0, 1.0, 0.0], [1.0, 1.0]),
        ([center_x - hx, center_y + hy, center_z - hz], [0.0, 1.0, 0.0], [0.0, 1.0]),
        
        // Bottom face (-Y)
        ([center_x - hx, center_y - hy, center_z - hz], [0.0, -1.0, 0.0], [0.0, 0.0]),
        ([center_x + hx, center_y - hy, center_z - hz], [0.0, -1.0, 0.0], [1.0, 0.0]),
        ([center_x + hx, center_y - hy, center_z + hz], [0.0, -1.0, 0.0], [1.0, 1.0]),
        ([center_x - hx, center_y - hy, center_z + hz], [0.0, -1.0, 0.0], [0.0, 1.0]),
    ];
    
    for (pos, norm, uv) in &vertices {
        positions.push(*pos);
        normals.push(*norm);
        uvs.push(*uv);
    }
    
    // Indices for 6 faces (2 triangles each)
    for face in 0..6 {
        let offset = base_idx + (face * 4) as u32;
        indices.extend_from_slice(&[
            offset, offset + 1, offset + 2,
            offset, offset + 2, offset + 3,
        ]);
    }
}

fn add_pyramid(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    center_x: f32,
    base_y: f32,
    center_z: f32,
    base_size: f32,
    height: f32,
) {
    let base_idx = positions.len() as u32;
    
    let hs = base_size / 2.0;
    
    // Apex
    let apex = [center_x, base_y + height, center_z];
    
    // Base corners
    let corners = [
        [center_x - hs, base_y, center_z - hs],
        [center_x + hs, base_y, center_z - hs],
        [center_x + hs, base_y, center_z + hs],
        [center_x - hs, base_y, center_z + hs],
    ];
    
    // Add faces
    for i in 0..4 {
        let next = (i + 1) % 4;
        let c1 = corners[i];
        let c2 = corners[next];
        
        // Calculate face normal
        let v1 = [apex[0] - c1[0], apex[1] - c1[1], apex[2] - c1[2]];
        let v2 = [c2[0] - c1[0], c2[1] - c1[1], c2[2] - c1[2]];
        let normal = [
            v1[1] * v2[2] - v1[2] * v2[1],
            v1[2] * v2[0] - v1[0] * v2[2],
            v1[0] * v2[1] - v1[1] * v2[0],
        ];
        let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        let normal = [normal[0] / len, normal[1] / len, normal[2] / len];
        
        positions.push(c1);
        normals.push(normal);
        uvs.push([0.0, 0.0]);
        
        positions.push(c2);
        normals.push(normal);
        uvs.push([1.0, 0.0]);
        
        positions.push(apex);
        normals.push(normal);
        uvs.push([0.5, 1.0]);
        
        let idx = base_idx + (i * 3) as u32;
        indices.extend_from_slice(&[idx, idx + 1, idx + 2]);
    }
    
    // Add base (facing down)
    let base_center_idx = positions.len() as u32;
    positions.push([center_x, base_y, center_z]);
    normals.push([0.0, -1.0, 0.0]);
    uvs.push([0.5, 0.5]);
    
    for i in 0..4 {
        positions.push(corners[i]);
        normals.push([0.0, -1.0, 0.0]);
        uvs.push([0.5 + 0.5 * (i as f32 / 4.0).cos(), 0.5 + 0.5 * (i as f32 / 4.0).sin()]);
    }
    
    for i in 0..4 {
        let next = (i + 1) % 4;
        indices.extend_from_slice(&[
            base_center_idx,
            base_center_idx + 1 + next as u32,
            base_center_idx + 1 + i as u32,
        ]);
    }
}
