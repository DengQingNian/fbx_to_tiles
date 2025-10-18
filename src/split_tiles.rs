use std::cmp::Ordering;
use crate::db::{
    Vertex, init_db, insert_vertex, insert_vertices_batch, read_vertices_batched,
    write_vertices_raw,
};
use crate::glb::{create_glb, GLbVertex};
use crate::math_tools::{Transform, multiply_transform, transform_point, unit_matrix, BBoxAndGeoError, compute_bbox, compute_geo_error};
use rusqlite::Connection;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use ufbx::{Node, Ref, SceneRoot};
use crate::tiles::compute_max_bv;
// structs

pub fn convert_tile_to_folder_split(root: &Ref<Node>, parent_dir: &str) {
    // let connection = Connection::open(Path::new(format!("{}/vertex.db", parent_dir).as_str()));
    // if connection.is_err() {
    //     panic!(
    //         "Could not open database connection: {}",
    //         format!("{}/vertex.db", parent_dir).as_str()
    //     );
    // }
    // let mut db = connection.unwrap();
    // let _ = match init_db(&db) {
    //     ok @ Ok(_) => ok,
    //     Err(e) => {
    //         panic!("Could not initialize database: {}", e);
    //     }
    // };

    let mut vertices: Vec<Vertex> = Vec::new();
    each_node(
        &mut vertices,
        // &db,
        &root,
        format!("{}/tiles", parent_dir).as_str(),
        unit_matrix(),
        1,
    );

    write_vertices_raw(&vertices, format!("{}/vertex-raw.db", parent_dir).as_str());
    // insert_vertices_batch(&mut db, &vertices);
}

pub fn split_tiles_gen(split_size: usize, data_dir: &str) {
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
            children_bbx.push(BBoxAndGeoError::new(bbox, ge, None));

            // 生成glb要用的顶点数据
            let triangle_vertices: Vec<GLbVertex> = vertices
                .iter()
                .map(|v| GLbVertex {
                    position: [
                        v.x as f32,
                        v.z as f32,
                        -v.y as f32, // 交换Y和Z，Z轴取反
                    ],
                    // 暂定颜色
                    color: [0.8, 0.8, 0.8],
                })
                .collect();
            let glb = create_glb(min_b, max_b, &triangle_vertices);
            let writer = std::fs::File::create(format!("{}/tiles/{}.glb", data_dir, count)).expect("I/O error");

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
        -0.8957882895391599,
        -0.4444809785857055,
        0.0,
        0.0,
        0.2851553596877945,
        -0.5746901312187406,
        0.7670838767182581,
        0.0,
        -0.34095419218104794,
        0.687144753858516,
        0.6415468229824606,
        0.0,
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
    let tileset_json_file = Path::new(data_dir).join("tiles").join("tileset.json");
    let mut file = File::create(tileset_json_file).unwrap();
    file.write_all(
        serde_json::to_string_pretty(&tileset_json)
            .unwrap()
            .as_bytes(),
    )
        .unwrap();
}

// for each node
// transform
fn each_node(
    vertices: &mut Vec<Vertex>,
    // db: &Connection,
    node: &Ref<Node>,
    parent_dir: &str,
    transform: Transform,
    depth: i32,
) {
    if let Some(m) = &node.mesh {
        println!("vertexs: {}", m.vertex_indices.len());
        // 生成glb要用的顶点数据
        let triangle_vertices: Vec<[f64; 3]> = m
            .vertex_indices
            .iter()
            .filter_map(|&idx| {
                m.vertices
                    .get(idx as usize)
                    .map(|v| transform_point(&transform, [v.x, v.z, -v.y]))
            })
            .collect();
        for v in triangle_vertices {
            vertices.push(Vertex {
                id: 0,
                mesh_id: m.element.element_id,
                x: v[0],
                y: v[1],
                z: v[2],
            })

            // let r = insert_vertex(
            //     db,
            //     m.element.element_id,
            //     v[0],
            //     v[1],
            //     v[2],
            // );
            // if r.is_err() {
            //     println!("Failed to insert vertex: {}", r.unwrap_err());
            // }
        }
    }

    for child in node.children.iter() {
        // print info
        for serde_json in 0..depth {
            print!(" ____ ");
        }
        println!("[{}]{}", child.element.element_id, child.element.name);
        // 计算一下变换
        let next_parent_transform =
            multiply_transform(&transform, &to_matrix(child.local_transform));
        each_node(
            vertices,
            // db,
            &child,
            format!("{}/{}", parent_dir, child.element.element_id).as_str(),
            next_parent_transform,
            depth + 1,
        );
    }
}

pub fn to_matrix(fbx_transform: ufbx::Transform) -> Transform {
    // 缩放矩阵
    let sx = fbx_transform.scale.x;
    let sy = fbx_transform.scale.y;
    let sz = fbx_transform.scale.z;
    // 四元数转旋转矩阵 (x,y,z,w)
    let x = fbx_transform.rotation.x;
    let y = fbx_transform.rotation.y;
    let z = fbx_transform.rotation.z;
    let w = fbx_transform.rotation.w;
    let x2 = x * 2.0;
    let y2 = y * 2.0;
    let z2 = z * 2.0;
    let xx = x * x2;
    let xy = x * y2;
    let xz = x * z2;
    let yy = y * y2;
    let yz = y * z2;
    let zz = z * z2;
    let wx = w * x2;
    let wy = w * y2;
    let wz = w * z2;
    // 旋转矩阵×缩放矩阵 (行优先中间计算)
    let r0c0 = (1.0 - yy - zz) * sx;
    let r0c1 = (xy - wz) * sy;
    let r0c2 = (xz + wy) * sz;
    let r1c0 = (xy + wz) * sx;
    let r1c1 = (1.0 - xx - zz) * sy;
    let r1c2 = (yz - wx) * sz;
    let r2c0 = (xz - wy) * sx;
    let r2c1 = (yz + wx) * sy;
    let r2c2 = (1.0 - xx - yy) * sz;
    // 列主序输出 (添加平移分量)
    [
        r0c0,
        r1c0,
        r2c0,
        0.0,
        r0c1,
        r1c1,
        r2c1,
        0.0,
        r0c2,
        r1c2,
        r2c2,
        0.0,
        fbx_transform.translation.x,
        fbx_transform.translation.y,
        fbx_transform.translation.z,
        1.0,
    ]
}
