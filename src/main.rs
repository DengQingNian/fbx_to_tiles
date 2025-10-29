use crate::split_tiles::{convert_tile_to_folder_split, split_tiles_gen};
use std::{env, fs};

mod db;
mod glb;
mod math_tools;
mod split_tiles;


fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("Usage: {} <input.fbx> <output_dir> <keep_size>", args[0]);
        std::process::exit(1);
    }
    let input_path = &args[1];
    let output_dir = &args[2];
    let keep_size = &args[3];

    // 创建输出目录（含父目录）
    fs::create_dir_all(output_dir).expect("Failed to create output directory");

    println!("start parse fbx");
    let scene = ufbx::load_file(
        input_path,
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
    convert_tile_to_folder_split(&scene.root_node, output_dir);


    // 没用到就关了
    drop(scene);
    let keep_size = keep_size.parse::<usize>().expect("Failed to parse keep size");
    split_tiles_gen(1024*1024*20, output_dir, true, keep_size);
}
