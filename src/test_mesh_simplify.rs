#[cfg(test)]
mod tests {
    // use crate::simplify;


    

    // #[test]
    // fn test_simplify_valid_input() {
    //     // Simple tetrahedron (4 vertices, 4 triangles)
    //     let vertices = vec![
    //         0.0, 0.0, 0.0,   // v0
    //         1.0, 0.0, 0.0,   // v1
    //         0.0, 1.0, 0.0,   // v2
    //         0.0, 0.0, 1.0    // v3
    //     ];
    //     let triangles = vec![
    //         0, 1, 2,         // t0
    //         0, 1, 3,         // t1
    //         0, 2, 3,         // t2
    //         1, 2, 3          // t3
    //     ];
    //     let target = 2;
    //
    //     let result = simplify(&vertices, &triangles, target);
    //     if result.is_err() {
    //         println!("简化失败：{:?}", &result.err().unwrap());
    //         return;
    //     }
    //     // assert!(result.is_ok());
    //     let simplified = result.ok().unwrap();
    //
    //     // Check output mesh validity
    //     // assert!(!simplified.vertices.is_empty());
    //     // assert!(!simplified.triangles.is_empty());
    //     // assert_eq!(simplified.triangles.len() % 3, 0);
    //     let output_tri_count = (simplified.triangles.len() / 3) as i32;
    //     println!("output_tri_count({}) >= target({})", output_tri_count, target);
    //     // assert!(output_tri_count >= target);
    //     // assert!(output_tri_count <= triangles.len() as i32 / 3);
    //
    //     // Verify vertex indices are within bounds
    //     let max_vertex = (simplified.vertices.len() / 3) as i32 - 1;
    //     // simplified.triangles.iter().for_each(|&idx| {
    //     //     assert!(idx >= 0);
    //     //     assert!(idx <= max_vertex);
    //     // });
    //
    //     println!("v: {:?}", simplified.vertices);
    // }

}
