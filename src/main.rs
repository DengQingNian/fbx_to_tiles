use crate::split_tiles::{convert_tile_to_folder_split, split_tiles_gen};

mod db;
mod glb;
mod math_tools;
mod split_tiles;

fn main() {
    println!("start parse fbx");
    let scene = ufbx::load_file(
        "C:\\Users\\13040\\Downloads\\lanse.fbx",
        // "F:/data/src/绿科-三维视图-{三维}111.fbx",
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

    // 读取到中间文件
    convert_tile_to_folder_split(&scene.root_node, "./out/lanse");
    split_tiles_gen(1024*1024*20, "./out/lanse");
}
