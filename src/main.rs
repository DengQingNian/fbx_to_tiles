use crate::db::read_vertices;
use crate::split_tiles::{convert_tile_to_folder_split, split_tiles_gen};

mod db;
mod glb;
mod math_tools;
mod split_tiles;
mod tiles;

fn main() {
    println!("start parse fbx");
    let scene = ufbx::load_file(
        "F:\\data\\src\\绿科-三维视图-{三维}111.fbx",
        // "./out/绿科-三维视图-{三维}111.fbx",
        ufbx::LoadOpts::default(),
    )
    .expect("Failed to load FBX file");

    // 打印场景信息
    println!("Loaded FBX scene:");
    println!("- Meshes: {}", scene.meshes.len());
    println!("- Materials: {}", scene.materials.len());
    println!("- Lights: {}", scene.lights.len());
    println!("- Cameras: {}", scene.cameras.len());

    // 小场景分割
    // convert_tile_to_folder_split(&scene.root_node, "./out");
    // convert_tile_to_folder_split(&scene.root_node, "./out");

    split_tiles_gen(1024*1024*20, "./out");


    // 直接按结构层级转换（结果很卡）
    // tiles::create_tile_folders(&scene.root_node, "./out/tiles")
    // for node_index  in 0..scene.nodes.len() {
    //     let node = scene.nodes.get(node_index).unwrap();
    //     println!("node[{}]{}, pid:{}", node.element.element_id, node.element.name,
    //         match node.parent.as_ref() {
    //             None => 0,
    //             Some(p) => p.element.element_id
    //         }
    //     );
    // }
    // 遍历所有网格
    // for mesh in &scene.meshes {
    //     println!(
    //         "Mesh'[{},{}]{}' has {} vertices, {} indices",
    //         mesh.element.element_id,
    //         ""
    //         mesh.element.name,
    //         mesh.vertices.len(),
    //         mesh.vertex_indices.len()
    //     );
    //     // if mesh.vertex_indices.len() > 100 {
    //     //     return;
    //     // }
    //     // print!("[");
    //     // for i in 0..mesh.vertex_indices.len() {
    //     //     let idx = mesh.vertex_indices.get(i).unwrap();
    //     //     let v = mesh.vertices.get(*idx as usize).unwrap();
    //     //     print!("{}({}),", idx, v);
    //     // }
    //     // print!("]");
    //     // 打印材质信息
    //     for material in &scene.materials {
    //         println!(
    //             "Material {} of mesh {}",
    //             material.element.name, mesh.element.name
    //         );
    //     }
    // }
}
