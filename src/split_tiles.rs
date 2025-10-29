use crate::db::{read_vertices_batched, VertexWriter};
use crate::glb::{create_glb, GLbVertex};
use crate::math_tools::{compute_bbox, compute_geo_error, transform_point, ufbx_transform_to_matrix, compute_max_bv, Vertex, BBoxAndGeoError};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use fbx_to_tiles::{edge_collapse_rust, simplify};
use ufbx::{Node, Ref, Vec4};

// 读取顶点数据到中间文件
pub fn convert_tile_to_folder_split(root: &Ref<Node>, parent_dir: &str) {

    let vertex_path = Path::new(parent_dir).join("vertex-raw.db");
    if vertex_path.exists() {
        return;
    }

    // 创建缓冲区大小为4096字节的顶点写入器
    let vertex_writer = &mut VertexWriter::new(Path::new(format!("{}/vertex-raw.db", parent_dir).as_str()), 4096).unwrap();

    // 顶点列表
    // let mut vertices: Vec<Vertex> = Vec::new();
    each_node(
        vertex_writer,
        // &mut vertices,
        // &db,
        &root,
        parent_dir,
        1,
    );


    vertex_writer.flush().unwrap();  

    // 写入所有顶点
    // todo)) 考虑改成流式写入，顶点数组不要堆积，减少内存使用
    // if let Ok(()) = write_vertices_raw(&vertices, format!("{}/vertex-raw.db", parent_dir).as_str()) {
    //     println!("中间数据已生成，{}", format!("{}/vertex-raw.db", parent_dir));
    // } else {
    //     println!("中间数据生成报错，{}", format!("{}/vertex-raw.db", parent_dir));
    // }
}

pub fn split_tiles_gen(split_size: usize, data_dir: &str, simplifition: bool, keep_size: usize) {
    let path = format!("{}/vertex-raw.db", data_dir);
    let mut batches = read_vertices_batched(path.as_str(), split_size).unwrap(); // 1MB batches
    let mut count = 1;

    let mut children_name: Vec<String> = vec![];
    let mut children_bbx: Vec<BBoxAndGeoError> = vec![];

    while let Some(batch) = batches.next() {
        if let Ok(vertices) = batch {
            println!("- Vertex count: [{}]{}", count, vertices.len());
            // 初始化包围盒
            let mut min_b = [f64::INFINITY; 3];
            let mut max_b = [f64::NEG_INFINITY; 3];
            // 计算所有顶点的包围盒
            for v in &vertices {
                // min
                min_b[0] = min_b[0].min(v.x);
                min_b[1] = min_b[1].min(v.y);
                min_b[2] = min_b[2].min(v.z);
                // max
                max_b[0] = max_b[0].max(v.x);
                max_b[1] = max_b[1].max(v.y);
                max_b[2] = max_b[2].max(v.z);
            }

            let bbox = compute_bbox(min_b, max_b);
            let ge = compute_geo_error(bbox);
            // 返回glb的包围盒
            children_bbx.push(BBoxAndGeoError::new(bbox, ge));
            // 生成glb要用的顶点数据
            let triangle_vertices: Vec<GLbVertex> = vertices
                .iter()
                .map(|v| GLbVertex {
                    position: [
                        v.x as f32,
                        v.z as f32,
                        -v.y as f32, // 交换Y和Z，Z轴取反
                    ],
                    // todo)) from fbx material 暂定颜色
                    color: v.base_color.map(|bc| [bc[0] as f32, bc[1] as f32, bc[2] as f32]).unwrap(),
                })
                .collect();

            let simplified = if simplifition {
               
                // 提取原始顶点数据为f64数组 (假设vertices是包含x,y,z的结构体数组)
                // let raw_vertices: Vec<f64> = vertices.iter()
                //     .flat_map(|v| [v.x, v.y, v.z])
                //     .collect();
                edge_collapse_rust(vertices.iter()
                    .map(|v| [v.x as f32, v.y as f32, v.z as f32])
                    .collect(), keep_size)
                    .iter().map(|chunk| GLbVertex {
                        position: [chunk[0], chunk[2], -chunk[1]], // 同样交换Y和Z，Z轴取反
                        color: [0.8, 0.8, 0.8],
                    }).collect()
                
                // let triangles: Vec<i32> = (0..vertices.len() as i32).step_by(3)
                // .flat_map(|i| [i, i + 1, i + 2])
                // .collect();

                // // 计算目标三角形数量为原始数量的75%
                // let original_triangle_count = triangles.len() as i32 / 3; // 假设triangles是每个三角形3个索引
                // let target_triangles = (original_triangle_count as f64 * 0.75).max(1.0) as i32; // 确保至少保留1个三角形
                // println!("[{}]计划化简{}-->{}", vertices.len(), original_triangle_count, target_triangles);
                // // 调用简化函数
                // let simplified_mesh = simplify(&raw_vertices, &triangles, target_triangles).unwrap();
                // let actual_triangle_count = simplified_mesh.triangles.len() / 3; // 用三角形索引数组长度计算
                // println!("[{}]实际化简{}-->{}", vertices.len(), original_triangle_count, actual_triangle_count);
                // // 将简化后的顶点转换为GLbVertex类型
                // simplified_mesh.vertices.chunks(3)
                //     .map(|chunk| GLbVertex {
                //         position: [chunk[0] as f32, chunk[2] as f32, -chunk[1] as f32], // 同样交换Y和Z，Z轴取反
                //         color: [0.8, 0.8, 0.8],
                //     })
                //     .collect()
            } else {
                triangle_vertices
            };



            let glb = create_glb(min_b, max_b, &simplified);
            let writer = std::fs::File::create(format!("{}/{}.glb", data_dir, count)).expect("I/O error");

            let name = format!("{}.glb", count);
            children_name.push(name);

            count = count + 1;
            glb.to_writer(writer).expect("glTF binary output error");
        }
    }

    let parent_ge = children_bbx.iter().map(|bbx| { bbx.geo_error })
        .max_by(|a, b| { a.partial_cmp(b).unwrap() }).unwrap_or(1000.0);
    let max_bv = compute_max_bv(&children_bbx);

    let mut child_content = vec![];
    for i in 0..children_name.len() {
        let name = children_name[i].as_str();
        let bb = children_bbx[i].bbox;
        child_content.push({
            serde_json::json!({
                "boundingVolume": {
                "box": bb
            },
            "content": {
                "uri": name
            },
            "geometricError": 0.0,
            "refine": "REPLACE"
            })
        })
    }

    let m = [
        1.0,0.0,0.0,0.0,
        0.0,1.0,0.0,0.0,
        0.0,0.0,1.0,0.0,
        -2177654.3087887135,
        4388753.000599514,
        4070091.3391014845,
        1.0
    ];

    let tileset_json = serde_json::json!({
            "asset": {
                "generatetool": "fbx_to_tiles@guinsoft.com/dengqn",
                "version": "1.0"
            },
            "geometricError": parent_ge,
            "refine": "ADD",
            "root": {
                "boundingVolume": {
                    "box": max_bv
                },
                "geometricError": parent_ge,
                "refine": "ADD",
                "children": child_content,
                "transform": m
            },
            "extensionsUsed": [
                "3DTILES_content_gltf"
            ],
            "extensionsRequired": [
                "3DTILES_content_gltf"
            ]
        });
    // 当前目录下创建tileset.json
    let tileset_json_file = Path::new(data_dir).join("tileset.json");
    let mut file = File::create(tileset_json_file).unwrap();
    file.write_all(
        serde_json::to_string_pretty(&tileset_json)
            .unwrap()
            .as_bytes(),
    )
        .unwrap();
}

// 遍历节点
fn each_node(
    vertex_writer: &mut VertexWriter,
    // vertices: &mut Vec<Vertex>,
    node: &Ref<Node>,parent_dir: &str,depth: i32) {
    if let Some(m) = &node.mesh {
        println!("vertexs: {}", m.vertex_indices.len());

        // 获取fbx自带的世界变换矩阵
        let to_transform = ufbx::matrix_to_transform(&node.geometry_to_world);
        // 转成自己的格式
        let matrix = ufbx_transform_to_matrix(to_transform);
        // 生成glb要用的顶点数据
        let triangle_vertices: Vec<Vertex> = m
            .vertex_indices
            .iter()
            .filter_map(|&idx| {
                let pbr_base_color = m.materials.first().map(|mat| mat.pbr.base_color.value_vec4)
                    .map(|vec4: Vec4| [vec4.x, vec4.y, vec4.z]);
                // let pbr_spec_color = m.materials.first().map(|mat| mat.pbr.specular_color.value_vec4)
                //     .map(|vec4: Vec4| [vec4.x, vec4.y, vec4.z, vec4.w]);
                //
                // println!("pbr_base_color: {:?}", pbr_base_color);
                // println!("pbr_base_color: {:?}", pbr_spec_color);

                m.vertices
                    // 索引转顶点，todo)) 考虑优化中间文件格式
                    .get(idx as usize)
                    .map(|v| transform_point(&matrix, [v.x, v.y, v.z]))
                    .map(|v| {
                        Vertex {
                            mesh_id: m.element.element_id,
                            x: v[0],
                            y: v[1],
                            z: v[2],
                            base_color: pbr_base_color,
                            // spec_color: pbr_spec_color
                        }
                    })
            })
            .collect();
        // 转换好的顶点缓存到数组
        for v in &triangle_vertices {
            let result = vertex_writer.write_vertex(v);
            if let Err(e) = result {
                println!("Failed to write vertex: {}", e);
            }
        }
    }

    // 遍历子节点
    for child in node.children.iter() {
        println!("[{}]{}", child.element.element_id, child.element.name);
        each_node(
            vertex_writer,
            &child,
            format!("{}/{}", parent_dir, child.element.element_id).as_str(),
            depth + 1,
        );
    }
}

