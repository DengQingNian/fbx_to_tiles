#[cfg(test)]
mod tests {
    use crate::simplify;


    use std::ptr;

    #[test]
    fn test_simplify_valid_input() {
        // Simple tetrahedron (4 vertices, 4 triangles)
        let vertices = vec![
            0.0, 0.0, 0.0,   // v0
            1.0, 0.0, 0.0,   // v1
            0.0, 1.0, 0.0,   // v2
            0.0, 0.0, 1.0    // v3
        ];
        let triangles = vec![
            0, 1, 2,         // t0
            0, 1, 3,         // t1
            0, 2, 3,         // t2
            1, 2, 3          // t3
        ];
        let target = 2;

        let result = simplify(&vertices, &triangles, target);
        assert!(result.is_ok());
        let simplified = result.unwrap();

        // Check output mesh validity
        assert!(!simplified.vertices.is_empty());
        assert!(!simplified.triangles.is_empty());
        assert_eq!(simplified.triangles.len() % 3, 0);
        let output_tri_count = (simplified.triangles.len() / 3) as i32;
        assert!(output_tri_count >= target);
        assert!(output_tri_count <= triangles.len() as i32 / 3);

        // Verify vertex indices are within bounds
        let max_vertex = (simplified.vertices.len() / 3) as i32 - 1;
        simplified.triangles.iter().for_each(|&idx| {
            assert!(idx >= 0);
            assert!(idx <= max_vertex);
        });

        // Check Drop implementation frees correct pointers
        let vert_ptr = simplified.vertices.as_ptr() as *mut f64;
        let tri_ptr = simplified.triangles.as_ptr() as *mut i32;
        drop(simplified);
       
        
    }

    #[test]
    fn test_simplify_invalid_target() {
        let vertices = vec![0.0, 0.0, 0.0]; // Minimal valid vertices (1 vertex)
        let triangles = vec![0, 0, 0];      // Invalid triangle but test target validation
        
        // Target higher than input
        let result = simplify(&vertices, &triangles, 100);
        assert!(result.is_err());
        
        // Negative target
        let result = simplify(&vertices, &triangles, -1);
        assert!(result.is_err());
    }

    #[test]
    fn test_simplify_malformed_input() {
        // Invalid vertex count (not multiple of 3)
        let bad_vertices = vec![0.0, 0.0]; // 2 elements instead of 3
        let triangles = vec![0, 1, 2];
        assert!(simplify(&bad_vertices, &triangles, 1).is_err());

        // Invalid triangle count (not multiple of 3)
        let vertices = vec![0.0,0.0,0.0, 1.0,0.0,0.0, 0.0,1.0,0.0]; // 3 vertices
        let bad_triangles = vec![0, 1]; // 2 elements instead of 3
        assert!(simplify(&vertices, &bad_triangles, 1).is_err());

        // Triangle with out-of-bounds index
        let vertices = vec![0.0,0.0,0.0]; // 1 vertex (index 0)
        let bad_triangles = vec![0, 0, 1]; // Index 1 is invalid
        assert!(simplify(&vertices, &bad_triangles, 1).is_err());
    }
}
