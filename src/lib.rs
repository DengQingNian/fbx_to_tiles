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

impl Drop for SimplifiedMesh {
    fn drop(&mut self) {
        unsafe {
            free_mesh_data(
                self.vertices.as_mut_ptr(),
                self.triangles.as_mut_ptr(),
            );
        }
    }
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
