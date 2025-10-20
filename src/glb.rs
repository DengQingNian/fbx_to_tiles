use std::{borrow::Cow, mem, path::Path};
use gltf::Glb;
use gltf::json::{self, validation::USize64, Material, Root};
use gltf::material::PbrMetallicRoughness;
use ufbx::{Mesh, Ref};

use crate::math_tools::{compute_bbox, compute_geo_error, BBoxAndGeoError};


#[derive(Copy, Clone, Debug, bytemuck::NoUninit)]
#[repr(C)]
pub struct GLbVertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
}


// 生成glb, 返回glb的包围盒
pub fn generate_glb_from_mesh(mesh: &Ref<Mesh>, dir: &Path) -> BBoxAndGeoError {
    let mesh_id = mesh.element.element_id.to_string();
    // 子节点tileset.json文件
    let mesh_name = format!("{}.glb", mesh_id);
    let glb_path = dir.join(mesh_name);
    // 初始化包围盒
    let mut min_b = [f64::INFINITY; 3];
    let mut max_b = [f64::NEG_INFINITY; 3];
    // 计算所有顶点的包围盒
    for v in &mesh.vertices {
        // min
        min_b[0] = min_b[0].min(v.x as f64);
        min_b[1] = min_b[1].min(v.y as f64);
        min_b[2] = min_b[2].min(v.z as f64);
        // max
        max_b[0] = max_b[0].max(v.x as f64);
        max_b[1] = max_b[1].max(v.y as f64);
        max_b[2] = max_b[2].max(v.z as f64);
    }
    // 生成glb要用的顶点数据
    let triangle_vertices: Vec<GLbVertex> = mesh
        .vertex_indices
        .iter()
        .filter_map(|&idx| {
            mesh.vertices.get(idx as usize).map(|v| GLbVertex {
                position: [
                    v.x as f32,
                    v.z as f32,
                    -v.y as f32,  // 交换Y和Z，Z轴取反
                ],
                // 暂定颜色
                color: [0.8, 0.8, 0.8],
            })
        })
        .collect();

    let glb = create_glb(min_b, max_b, &triangle_vertices);
    let writer = std::fs::File::create(glb_path).expect("I/O error");
    glb.to_writer(writer).expect("glTF binary output error");

    let bbox = compute_bbox(min_b, max_b);
    let ge = compute_geo_error(bbox);
    // 返回glb的包围盒
    BBoxAndGeoError::new(bbox, ge, None)
}

pub fn create_glb(mut min_b: [f64; 3], mut max_b: [f64; 3], triangle_vertices: &Vec<GLbVertex>) -> Glb {
    // glb数据
    let mut root = Root::default();
    let buffer_length = triangle_vertices.len() * mem::size_of::<GLbVertex>();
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
        byte_stride: Some(json::buffer::Stride(mem::size_of::<GLbVertex>())),
        extensions: Default::default(),
        extras: Default::default(),
        name: None,
        target: Some(json::validation::Checked::Valid(json::buffer::Target::ArrayBuffer)),
    });
    let positions = root.push(json::Accessor {
        buffer_view: Some(buffer_view),
        byte_offset: Some(USize64(0)),
        count: USize64::from(triangle_vertices.len()),
        component_type: json::validation::Checked::Valid(json::accessor::GenericComponentType(
            json::accessor::ComponentType::F32,
        )),
        extensions: Default::default(),
        extras: Default::default(),
        type_: json::validation::Checked::Valid(json::accessor::Type::Vec3),
        min: Some(json::Value::from(Vec::from(min_b))),
        max: Some(json::Value::from(Vec::from(max_b))),
        name: None,
        normalized: false,
        sparse: None,
    });
    let colors = root.push(json::Accessor {
        buffer_view: Some(buffer_view),
        byte_offset: Some(USize64::from(3 * mem::size_of::<f32>())),
        count: USize64::from(triangle_vertices.len()),
        component_type: json::validation::Checked::Valid(json::accessor::GenericComponentType(
            json::accessor::ComponentType::F32,
        )),
        extensions: Default::default(),
        extras: Default::default(),
        type_: json::validation::Checked::Valid(json::accessor::Type::Vec3),
        min: None,
        max: None,
        name: None,
        normalized: false,
        sparse: None,
    });
    let primitive = json::mesh::Primitive {
        attributes: {
            let mut map = std::collections::BTreeMap::new();
            map.insert(json::validation::Checked::Valid(json::mesh::Semantic::Positions), positions);
            map.insert(json::validation::Checked::Valid(json::mesh::Semantic::Colors(0)), colors);
            map
        },
        extensions: Default::default(),
        extras: Default::default(),
        indices: None,
        material: None,
        mode: json::validation::Checked::Valid(json::mesh::Mode::Triangles),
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
    // glb数据 end

    // glb写入文件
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
    glb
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
