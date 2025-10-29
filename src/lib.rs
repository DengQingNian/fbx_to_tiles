mod test_mesh_simplify;

use std::os::raw::{c_double, c_int};

unsafe extern "C" {
    fn simplify_mesh(
        vertices: *const c_double,
        num_vertices: c_int,
        triangles: *const c_int,
        num_triangles: c_int,
        target_triangles: c_int,
        out_vertices: *mut *mut c_double,
        out_num_vertices: *mut c_int,
        out_triangles: *mut *mut c_int,
        out_num_triangles: *mut c_int,
    );
    fn free_mesh_data(vertices: *mut c_double, triangles: *mut c_int);
}

pub struct SimplifiedMesh {
    pub vertices: Vec<f64>,
    pub triangles: Vec<i32>,
}


pub fn simplify(
    vertices: &[f64],
    triangles: &[i32],
    target_triangles: i32,
) -> Result<SimplifiedMesh, &'static str> {
    if vertices.len() % 3 != 0 {
        return Err("Vertices must be a multiple of 3");
    }
    if triangles.len() % 3 != 0 {
        return Err("Triangles must be a multiple of 3");
    }

    let mut out_vertices_ptr: *mut c_double = std::ptr::null_mut();
    let mut out_num_vertices = 0;
    let mut out_triangles_ptr: *mut c_int = std::ptr::null_mut();
    let mut out_num_triangles = 0;

    unsafe {
        simplify_mesh(
            vertices.as_ptr(),
            vertices.len() as c_int / 3,
            triangles.as_ptr(),
            triangles.len() as c_int / 3,
            target_triangles,
            &mut out_vertices_ptr,
            &mut out_num_vertices,
            &mut out_triangles_ptr,
            &mut out_num_triangles,
        );
    }

    println!("out_num_vertices: {}, out_num_triangles: {}", out_num_vertices, out_num_triangles);

    if out_vertices_ptr.is_null() || out_triangles_ptr.is_null() {
        return Err("Simplification failed");
    }

    Ok(SimplifiedMesh {
        vertices: unsafe {
            std::slice::from_raw_parts(out_vertices_ptr, (out_num_vertices * 3) as usize).to_vec()
        },
        triangles: unsafe {
            std::slice::from_raw_parts(out_triangles_ptr, (out_num_triangles * 3) as usize).to_vec()
        },
    })
}


pub fn edge_collapse_rust(vertices: Vec<[f32; 3]>, ratio: f32) -> Vec<[f32; 3]> {
    eprintln!("Input vertices count: {}", vertices.len());
    eprintln!("Target reduction ratio: {}", ratio);
    if vertices.len() % 3 != 0 {
        eprintln!("Vertex count not divisible by 3, returning original");
        return vertices;
    }
    let target_count = (vertices.len() as f32 * ratio).max(3.0).round() as usize;
    let target_count = target_count - (target_count % 3);
    eprintln!("Calculated target vertex count: {}", target_count);
    if target_count >= vertices.len() || target_count < 3 {
        eprintln!("Target count invalid (≥ input or <3), returning original");
        return vertices;
    }
    let mut current_vertices = vertices.clone();
    while current_vertices.len() > target_count {
        eprintln!("\nCurrent vertices: {}, Target: {}", current_vertices.len(), target_count);
        let mut min_cost = f32::MAX;
        let mut min_edge = None;
        let n = current_vertices.len();
        // Early exit if too few vertices to form edge
        if n < 2 {
            break;
        }
        // Iterate only through adjacent vertices in triangle groups
        for tri in 0..(n / 3) {
            let i = tri * 3;
            let j = i + 1;
            let k = i + 2;
            let edges = [(i, j), (j, k), (k, i)];
            
            for &(a, b) in &edges {
                let dx = current_vertices[a][0] - current_vertices[b][0];
                let dy = current_vertices[a][1] - current_vertices[b][1];
                let dz = current_vertices[a][2] - current_vertices[b][2];
                let cost = dx * dx + dy * dy + dz * dz;
                
                if cost < min_cost {
                    min_cost = cost;
                    min_edge = Some((a, b));
                    // eprintln!("Found new min edge: ({}, {}), cost: {}", a, b, min_cost);
                }
            }
        }
        let Some((i, j)) = min_edge else {
            eprintln!("No edges found, breaking loop");
            break;
        };
        let (i, j) = if i < j { (i, j) } else { (j, i) };
        eprintln!("Collapsing edge: ({}, {})", i, j);
        
        let new_vertex = [
            (current_vertices[i][0] + current_vertices[j][0]) * 0.5,
            (current_vertices[i][1] + current_vertices[j][1]) * 0.5,
            (current_vertices[i][2] + current_vertices[j][2]) * 0.5,
        ];
        eprintln!("New vertex: [{:.2}, {:.2}, {:.2}]", new_vertex[0], new_vertex[1], new_vertex[2]);
        current_vertices.remove(j);
        current_vertices.remove(i);
        current_vertices.insert(i, new_vertex);
        eprintln!("After collapse: {} vertices remaining", current_vertices.len());
    }
    eprintln!("\nFinal vertex count: {}", current_vertices.len());
    current_vertices
}
