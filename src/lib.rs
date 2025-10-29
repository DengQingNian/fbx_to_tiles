mod test_mesh_simplify;

use std::{cmp::Ordering, collections::{BinaryHeap, HashMap, HashSet}, os::raw::{c_double, c_int}};


#[derive(Debug, Clone, Copy)]
struct Edge {
    cost: f32,
    a: usize,
    b: usize,
}
impl Ord for Edge {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.partial_cmp(&self.cost).unwrap_or(Ordering::Equal)
    }
}
impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost && self.a == other.a && self.b == other.b
    }
}
impl Eq for Edge {}



// unsafe extern "C" {
//     fn simplify_mesh(
//         vertices: *const c_double,
//         num_vertices: c_int,
//         triangles: *const c_int,
//         num_triangles: c_int,
//         target_triangles: c_int,
//         out_vertices: *mut *mut c_double,
//         out_num_vertices: *mut c_int,
//         out_triangles: *mut *mut c_int,
//         out_num_triangles: *mut c_int,
//     );
// }

pub struct SimplifiedMesh {
    pub vertices: Vec<f64>,
    pub triangles: Vec<i32>,
}


// pub fn simplify(
//     vertices: &[f64],
//     triangles: &[i32],
//     target_triangles: i32,
// ) -> Result<SimplifiedMesh, &'static str> {
//     if vertices.len() % 3 != 0 {
//         return Err("Vertices must be a multiple of 3");
//     }
//     if triangles.len() % 3 != 0 {
//         return Err("Triangles must be a multiple of 3");
//     }
//
//     let mut out_vertices_ptr: *mut c_double = std::ptr::null_mut();
//     let mut out_num_vertices = 0;
//     let mut out_triangles_ptr: *mut c_int = std::ptr::null_mut();
//     let mut out_num_triangles = 0;
//
//     unsafe {
//         simplify_mesh(
//             vertices.as_ptr(),
//             vertices.len() as c_int / 3,
//             triangles.as_ptr(),
//             triangles.len() as c_int / 3,
//             target_triangles,
//             &mut out_vertices_ptr,
//             &mut out_num_vertices,
//             &mut out_triangles_ptr,
//             &mut out_num_triangles,
//         );
//     }
//
//     println!("out_num_vertices: {}, out_num_triangles: {}", out_num_vertices, out_num_triangles);
//
//     if out_vertices_ptr.is_null() || out_triangles_ptr.is_null() {
//         return Err("Simplification failed");
//     }
//
//     Ok(SimplifiedMesh {
//         vertices: unsafe {
//             std::slice::from_raw_parts(out_vertices_ptr, (out_num_vertices * 3) as usize).to_vec()
//         },
//         triangles: unsafe {
//             std::slice::from_raw_parts(out_triangles_ptr, (out_num_triangles * 3) as usize).to_vec()
//         },
//     })
// }






pub fn edge_collapse_rust(vertices: Vec<[f32; 3]>, keep_size: usize) -> Vec<[f32; 3]> {
    #[cfg(debug_assertions)]
    {
        eprintln!("Input vertices count: {}", vertices.len());
        // eprintln!("Target reduction ratio: {}", ratio);
    }
    if vertices.len() % 3 != 0 {
        #[cfg(debug_assertions)]
        eprintln!("Vertex count not divisible by 3, returning original");
        return vertices;
    }
    // let target_count = (vertices.len() as f32 * ratio).max(3.0).round() as usize;
    // let target_count = target_count - (target_count % 3);
    let target_count = keep_size;
    
    #[cfg(debug_assertions)]
    eprintln!("Calculated target vertex count: {}", target_count);
    if target_count >= vertices.len() || target_count < 3 {
        #[cfg(debug_assertions)]
        eprintln!("Target count invalid (≥ input or <3), returning original");
        return vertices;
    }
    let mut current_vertices = vertices.clone();
    let n = current_vertices.len();
    let mut adj: Vec<HashSet<usize>> = vec![HashSet::new(); n];
    let mut heap = BinaryHeap::new();
    let mut edge_valid: HashMap<(usize, usize), bool> = HashMap::new();
    // 预处理所有边（含跨三角形边）
    for tri in 0..(n / 3) {
        let i = tri * 3;
        let j = i + 1;
        let k = i + 2;
        // 三角形内部边
        let edges = [(i, j), (j, k), (k, i)];
        for &(a, b) in &edges {
            let (a_sorted, b_sorted) = if a < b { (a, b) } else { (b, a) };
            let cost = squared_distance(&current_vertices[a], &current_vertices[b]);
            
            adj[a].insert(b);
            adj[b].insert(a);
            heap.push(Edge { cost, a, b });
            edge_valid.insert((a_sorted, b_sorted), true);
        }
        // 跨三角形边（当前三角形最后顶点与下一个三角形起始顶点）
        if tri < (n / 3) - 1 {
            let next_tri = (tri + 1) * 3;
            let (a, b) = (k, next_tri);
            let (a_sorted, b_sorted) = if a < b { (a, b) } else { (b, a) };
            let cost = squared_distance(&current_vertices[a], &current_vertices[b]);
            
            adj[a].insert(b);
            adj[b].insert(a);
            heap.push(Edge { cost, a, b });
            edge_valid.insert((a_sorted, b_sorted), true);
        }
    }
    let mut active = vec![true; n];
    let mut active_count = n;
    while active_count > target_count {
        let Some(edge) = heap.pop() else { break; };
        let (a, b) = (edge.a, edge.b);
        let (a_sorted, b_sorted) = if a < b { (a, b) } else { (b, a) };
        // 跳过无效边/顶点
        if !active[a] || !active[b] || !edge_valid.get(&(a_sorted, b_sorted)).copied().unwrap_or(false) {
            continue;
        }
        #[cfg(debug_assertions)]
        // eprintln!("Collapsing edge: ({}, {})", a, b);
        // 计算新顶点（中点）
        let new_v = [
            (current_vertices[a][0] + current_vertices[b][0]) * 0.5,
            (current_vertices[a][1] + current_vertices[b][1]) * 0.5,
            (current_vertices[a][2] + current_vertices[b][2]) * 0.5,
        ];
        current_vertices[a] = new_v;
        // 标记b为无效
        active[b] = false;
        active_count -= 1;
        // 标记所有涉及a/b的边为无效
        for &neighbor in adj[a].union(&adj[b]) {
            let (x1, y1) = if neighbor < a { (neighbor, a) } else { (a, neighbor) };
            let (x2, y2) = if neighbor < b { (neighbor, b) } else { (b, neighbor) };
            edge_valid.insert((x1, y1), false);
            edge_valid.insert((x2, y2), false);
        }
        // 合并邻接表：将b的邻居合并到a
        let b_neighbors = adj[b].clone();
        for &neighbor in &b_neighbors {
            if active[neighbor] && neighbor != a {
                adj[a].insert(neighbor);
                adj[neighbor].insert(a);
                adj[neighbor].remove(&b);
                // 新增边到堆
                let cost = squared_distance(&current_vertices[a], &current_vertices[neighbor]);
                let (x, y) = if a < neighbor { (a, neighbor) } else { (neighbor, a) };
                heap.push(Edge { cost, a, b: neighbor });
                edge_valid.insert((x, y), true);
            }
        }
        adj[b].clear();
    }
    // 过滤有效顶点
    let result: Vec<[f32; 3]> = current_vertices
        .into_iter()
        .enumerate()
        .filter(|(idx, _)| active[*idx])
        .map(|(_, v)| v)
        .collect();
    #[cfg(debug_assertions)]
    eprintln!("Final vertex count: {}", result.len());
    result
}
/// 计算两点间的平方距离（避免开根号，提升性能）
#[inline]
fn squared_distance(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx*dx + dy*dy + dz*dz
}