use crate::tiles::json::validation::Checked::Valid;
use gltf::json::validation::USize64;
use gltf::json::{self, Root};
use std::borrow::Cow;
use std::fs::{self, File};
use std::io::Write;
use std::mem;
use std::path::Path;
use ufbx::{Mesh, Node, Ref, Vec3};

struct BBoxAndGeoError {
    bbox: [f64; 12],
    geo_error: f64
}

#[derive(Copy, Clone, Debug, bytemuck::NoUninit)]
#[repr(C)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

pub fn create_tile_folders(root_node: &Ref<Node>, parent_dir: &str) {
    build_tileset(root_node, Path::new(parent_dir), true);
}

// parent_path 父级目录
fn build_tileset(node: &Ref<Node>, parent_path: &Path,  leaf: bool) -> [f64; 12] {
    let tile_id = node.element.element_id.to_string();
    // 当前目录
    let tile_dir = parent_path.join(&tile_id);
    // 创建目录
    fs::create_dir_all(&tile_dir).unwrap();
    // 创建tileset.json
    // 生成当前层级tileset.json
    // 子节点列表
    let mut bvs: Vec<[f64; 12]> = vec![];

    // 获取一下子节点包围盒
    let mesh_bbox_geoe = if let Some(m) = &node.mesh {
        generate_glb_from_mesh(&m, &tile_dir);
        let bbox_and_geo_error: BBoxAndGeoError = get_bounding_volume(&m);
        bvs.push(bbox_and_geo_error.bbox);
        bbox_and_geo_error
    } else {
        BBoxAndGeoError {
            bbox: [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            geo_error: 2.0,
        }
    };

    let mut children_tilesets = Vec::new();
    for child_node_index in 0..node.children.len() {
        let child = node.children.get(child_node_index).unwrap();
        let child_tile_id = child.element.element_id.to_string();
        let child_tileset_uri = format!("{}/tileset.json", child_tile_id);
        // 递归创建子节点
        let max_child_bv: [f64; 12] = build_tileset(child, &tile_dir);
        // 对子节点的包围盒做一下转换
        let child_t = child.local_transform.translation;
        let child_r = child.local_transform.rotation;
        let child_s = child.local_transform.scale;
        /////////////////
        /// 计算子节点包围盒
        // 构造子节点变换矩阵 (缩放 -> 旋转 -> 平移)
        let scale_mat = glam::Mat4::from_scale(glam::Vec3::new(child_s.x as f32, child_s.y as f32, child_s.z as f32));
        let rot_mat = glam::Mat4::from_quat(glam::Quat::from_array([child_r.x as f32, child_r.y as f32, child_r.z as f32, child_r.w as f32]));
        let trans_mat = glam::Mat4::from_translation(glam::Vec3::new(child_t.x as f32, child_t.y as f32, child_t.z as f32));
        let transform = trans_mat * rot_mat * scale_mat;
        // AABB 8个顶点 (假设max_child_bv是[xmin, ymin, zmin, xmax, ymax, zmax, ...]，此处取前6个元素)
        let min = glam::Vec3::new(max_child_bv[0] as f32, max_child_bv[1] as f32, max_child_bv[2] as f32);
        let max = glam::Vec3::new(max_child_bv[3] as f32, max_child_bv[4] as f32, max_child_bv[5] as f32);
        let corners = [
            glam::Vec3::new(min.x, min.y, min.z),
            glam::Vec3::new(min.x, min.y, max.z),
            glam::Vec3::new(min.x, max.y, min.z),
            glam::Vec3::new(min.x, max.y, max.z),
            glam::Vec3::new(max.x, min.y, min.z),
            glam::Vec3::new(max.x, min.y, max.z),
            glam::Vec3::new(max.x, max.y, min.z),
            glam::Vec3::new(max.x, max.y, max.z),
        ];
        // 变换所有顶点并计算新AABB
        let transformed_corners: Vec<glam::Vec3> = corners.iter().map(|v| transform.transform_point3(*v)).collect();
        let new_min = transformed_corners.iter().fold(glam::Vec3::INFINITY, |acc, &v| acc.min(v));
        let new_max = transformed_corners.iter().fold(glam::Vec3::NEG_INFINITY, |acc, &v| acc.max(v));
        // 转换为 [xmin, ymin, zmin, xmax, ymax, zmax] (如需12元素数组，补充其余分量为0或复制)
        let max_child_bv_fixed = [
            new_min.x, new_min.y, new_min.z,
            new_max.x, new_max.y, new_max.z,
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, // 若原始max_child_bv含额外数据，按需填充
        ].map(|d| d as f64);
        /////////////////


        bvs.push(max_child_bv_fixed);
        children_tilesets.push(serde_json::json!({
            "boundingVolume": { "box": max_child_bv },
            "content": {
                "uri": child_tileset_uri,
            },
            // "transform": m,
            "geometricError": length(Vec3 { x: max_child_bv[3], y: max_child_bv[7], z:max_child_bv[11] }),
            "refine": "ADD"
        }));
    }

    if let Some(m) = &node.mesh {
        generate_glb_from_mesh(&m, &tile_dir);
    }

    let r = node.local_transform.rotation;
    let t = if node.element.element_id == 0 {
        Vec3 {
            x: -2177654.3087887135,
            y: 4388753.000599514,
            z: 4070091.3391014845,
        }
    } else {
        node.local_transform.translation
    };

    // let s = node.local_transform.scale;
    // 生成列优先4x4变换矩阵
    let x = r.x;
    let y = r.y;
    let z = r.z;
    let w = r.w;
    let m = [
        1.0 - 2.0 * y * y - 2.0 * z * z,
        2.0 * x * y - 2.0 * z * w,
        2.0 * x * z + 2.0 * y * w,
        0.0,
        2.0 * x * y + 2.0 * z * w,
        1.0 - 2.0 * x * x - 2.0 * z * z,
        2.0 * y * z - 2.0 * x * w,
        0.0,
        2.0 * x * z - 2.0 * y * w,
        2.0 * y * z + 2.0 * x * w,
        1.0 - 2.0 * x * x - 2.0 * y * y,
        0.0,
        t.x,
        t.y,
        t.z,
        1.0,
    ];

    // 当前目录下创建tileset.json
    let tileset_json_file = tile_dir.join("tileset.json");
    let mut file = File::create(tileset_json_file).unwrap();

    // 返回子节点的最大范围
    let mut max_bv: [f64; 12] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

    compute_max_bv(&mut max_bv, &bvs);
    let parent_ge = compute_geometric_error(&max_bv);

    let tileset_data = serde_json::json!({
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
            "geometricError": length(Vec3 { x: max_bv[3], y: max_bv[7], z:max_bv[11] }),
            "refine": "ADD",
            "content": if node.mesh.is_some() {
                serde_json::json!({ "uri": "mesh.glb" })
            } else {
                serde_json::json!({})
            },
            "children": children_tilesets,
            "transform": m
        }
    });
    file.write_all(
        serde_json::to_string_pretty(&tileset_data)
            .unwrap()
            .as_bytes(),
    )
    .unwrap();

    max_bv
}

fn compute_geometric_error(bv: &[f64; 12]) -> f64 {
    let dx = bv[3] - bv[0];
    let dy = bv[4] - bv[1];
    let dz = bv[5] - bv[2];
    (dx * dx + dy * dy + dz * dz).sqrt() * 0.5
}

fn compute_max_bv(max_bv: &mut [f64; 12], bvs: &[[f64; 12]]) {
    if bvs.is_empty() {
        return;
    }
    *max_bv = bvs[0];
    for bv in &bvs[1..] {
        for i in 0..3 {
            max_bv[i] = max_bv[i].min(bv[i]); // min x, y, z
            max_bv[i + 3] = max_bv[i + 3].max(bv[i + 3]); // max x, y, z
        }
    }
}

fn get_bounding_volume(mesh: &Mesh) -> BBoxAndGeoError {
    let mut min = Vec3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut max = Vec3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };

    for vertex in &mesh.vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
        max.x = max.x.max(vertex.x);
        max.y = max.y.max(vertex.y);
        max.z = max.z.max(vertex.z);
    }

    let center = Vec3 {
        x: (min.x + max.x) / 2.0,
        y: (min.y + max.y) / 2.0,
        z: (min.z + max.z) / 2.0,
    };

    let half_extents = Vec3 {
        x: (max.x - min.x) / 2.0,
        y: (max.y - min.y) / 2.0,
        z: (max.z - min.z) / 2.0,
    };

    let geometric_error = length(half_extents) * 2.0;

    BBoxAndGeoError { 
        bbox: [
            center.x,
            center.y,
            center.z,
            half_extents.x,
            0.0,
            0.0,
            0.0,
            half_extents.y,
            0.0,
            0.0,
            0.0,
            half_extents.z,
        ],
        geo_error: geometric_error,
    }
}

fn length(v: Vec3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}

fn generate_glb_from_mesh(mesh: &Ref<Mesh>, dir: &Path) -> [f64; 12] {
    let glb_path = dir.join("mesh.glb");
    println!("生成glb[{}]", glb_path.as_path().to_str().unwrap());

    // 初始化包围盒
    let mut min_b = [f64::INFINITY; 3];
    let mut max_b = [f64::NEG_INFINITY; 3];
    // 计算所有顶点的包围盒
    for v in &mesh.vertices {
        min_b[0] = min_b[0].min(v.x as f64);
        min_b[1] = min_b[1].min(v.y as f64);
        min_b[2] = min_b[2].min(v.z as f64);
        max_b[0] = max_b[0].max(v.x as f64);
        max_b[1] = max_b[1].max(v.y as f64);
        max_b[2] = max_b[2].max(v.z as f64);
    }

    let triangle_vertices = mesh
        .vertex_indices
        .iter()
        .filter_map(|&idx| {
            mesh.vertices.get(idx as usize).map(|v| Vertex {
                position: [
                    (v.x / 10.0) as f32,
                    (v.y / 10.0) as f32,
                    (v.z / 10.0) as f32,
                ],
                color: [0.8, 0.8, 0.8],
            })
        })
        .collect();

    let (min, max) = bounding_coords(&triangle_vertices);
    let mut root = Root::default();
    let buffer_length = triangle_vertices.len() * mem::size_of::<Vertex>();
    let buffer = root.push(json::Buffer {
        byte_length: USize64::from(buffer_length),
        extensions: Default::default(),
        extras: Default::default(),
        name: None,
        uri: None,
    });
    let buffer_view = root.push(json::buffer::View {
        buffer,
        byte_length: USize64::from(buffer_length),
        byte_offset: None,
        byte_stride: Some(json::buffer::Stride(mem::size_of::<Vertex>())),
        extensions: Default::default(),
        extras: Default::default(),
        name: None,
        target: Some(Valid(json::buffer::Target::ArrayBuffer)),
    });
    let positions = root.push(json::Accessor {
        buffer_view: Some(buffer_view),
        byte_offset: Some(USize64(0)),
        count: USize64::from(triangle_vertices.len()),
        component_type: Valid(json::accessor::GenericComponentType(
            json::accessor::ComponentType::F32,
        )),
        extensions: Default::default(),
        extras: Default::default(),
        type_: Valid(json::accessor::Type::Vec3),
        min: Some(json::Value::from(Vec::from(min))),
        max: Some(json::Value::from(Vec::from(max))),
        name: None,
        normalized: false,
        sparse: None,
    });
    let colors = root.push(json::Accessor {
        buffer_view: Some(buffer_view),
        byte_offset: Some(USize64::from(3 * mem::size_of::<f32>())),
        count: USize64::from(triangle_vertices.len()),
        component_type: Valid(json::accessor::GenericComponentType(
            json::accessor::ComponentType::F32,
        )),
        extensions: Default::default(),
        extras: Default::default(),
        type_: Valid(json::accessor::Type::Vec3),
        min: None,
        max: None,
        name: None,
        normalized: false,
        sparse: None,
    });
    let primitive = json::mesh::Primitive {
        attributes: {
            let mut map = std::collections::BTreeMap::new();
            map.insert(Valid(json::mesh::Semantic::Positions), positions);
            map.insert(Valid(json::mesh::Semantic::Colors(0)), colors);
            map
        },
        extensions: Default::default(),
        extras: Default::default(),
        indices: None,
        material: None,
        mode: Valid(json::mesh::Mode::Triangles),
        targets: None,
    };
    let mesh = root.push(json::Mesh {
        extensions: Default::default(),
        extras: Default::default(),
        name: None,
        primitives: vec![primitive],
        weights: None,
    });

    let node = root.push(json::Node {
        mesh: Some(mesh),
        ..Default::default()
    });
    root.push(json::Scene {
        extensions: Default::default(),
        extras: Default::default(),
        name: None,
        nodes: vec![node],
    });

    // 写入文件
    let json_string = json::serialize::to_string(&root).expect("Serialization error");
    let mut json_offset = json_string.len();
    align_to_multiple_of_four(&mut json_offset);
    let glb = gltf::binary::Glb {
        header: gltf::binary::Header {
            magic: *b"glTF",
            version: 2,
            // N.B., the size of binary glTF file is limited to range of `u32`.
            length: (json_offset + buffer_length)
                .try_into()
                .expect("file size exceeds binary glTF limit"),
        },
        bin: Some(Cow::Owned(to_padded_byte_vector(&triangle_vertices))),
        json: Cow::Owned(json_string.into_bytes()),
    };
    let writer = std::fs::File::create(glb_path).expect("I/O error");
    glb.to_writer(writer).expect("glTF binary output error");

    // 填充返回的包围盒数组 [min_x, min_y, min_z, max_x, max_y, max_z, ...] (剩余6个元素默认0.0)
    [
        min_b[0], min_b[1], min_b[2], max_b[0], max_b[1], max_b[2], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ]
}

fn bounding_coords(points: &Vec<Vertex>) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::MAX, f32::MAX, f32::MAX];
    let mut max = [f32::MIN, f32::MIN, f32::MIN];

    for point in points {
        let p = point.position;
        for i in 0..3 {
            min[i] = f32::min(min[i], p[i]);
            max[i] = f32::max(max[i], p[i]);
        }
    }
    (min, max)
}

fn align_to_multiple_of_four(n: &mut usize) {
    *n = (*n + 3) & !3;
}

fn to_padded_byte_vector<T: bytemuck::NoUninit>(data: &[T]) -> Vec<u8> {
    let byte_slice: &[u8] = bytemuck::cast_slice(data);
    let mut new_vec: Vec<u8> = byte_slice.to_owned();

    while new_vec.len() % 4 != 0 {
        new_vec.push(0); // pad to multiple of four bytes
    }

    new_vec
}
