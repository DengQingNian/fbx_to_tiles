use crate::glb::generate_glb_from_mesh;
use crate::math_tools::{BBoxAndGeoError, compute_geo_error};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use ufbx::{Node, Ref, Vec3};

pub fn create_tile_folders(root_node: &Ref<Node>, parent_dir: &str) {
    build_tileset(root_node, Path::new(parent_dir), String::new());
}

// parent_path 父级目录
fn build_tileset(node: &Ref<Node>, parent_path: &Path, long_path: String) -> BBoxAndGeoError {
    let tile_id = node.element.element_id.to_string();
    println!("build node: [{}]{}", tile_id, node.element.name);

    // 当前目录
    let tile_dir = parent_path.join(&tile_id);

    // 创建目录
    fs::create_dir_all(&tile_dir).unwrap();
    // 子节点包围盒列表
    let mut children_bb_geoes: Vec<BBoxAndGeoError> = vec![];
    // 子节点
    let mut children_tilesets = Vec::new();
    // 生成子节点
    for child_node_index in 0..node.children.len() {
        let child = node.children.get(child_node_index).unwrap();
        let child_tile_id = child.element.element_id.to_string();
        // 子节点tileset.json文件
        let child_tileset_uri = format!("{}/tileset.json", child_tile_id);
        // 递归创建子节点
        // 子节点的包围盒数据
        let child_bb_geoe = build_tileset(
            child,
            &tile_dir,
            format!("{}/{}", long_path, node.element.element_id),
        );
        // 对子节点包围盒应用变换矩阵
        // let child_bb_geoe_trans = child_bb_geoe.with_transform();
        // 搜集
        children_bb_geoes.push(child_bb_geoe);
        // 生成父节点的用的，子节点引用json
        children_tilesets.push(serde_json::json!({
            "boundingVolume": { "box": child_bb_geoe.bbox },
            "content": {
                "uri": child_tileset_uri,
            },
            // "geometricError": compute_geo_error(child_bb_geoe_trans.bbox),
        }));
    }
    // 节点有mesh的话，生成mesh对应的glb文件，并返回它的包围盒
    let glb_bbox = if let Some(m) = &node.mesh {
        Some(generate_glb_from_mesh(&m, &tile_dir))
    } else {
        None
    };
    // glb的包围和和子节点一起计算
    if glb_bbox.is_some() {
        children_bb_geoes.push(glb_bbox.unwrap());
    }

    // 当前节点的矩阵计算
    // let t = node.local_transform.translation; // {x,y,z}
    let t = if node.element.element_id == 0 {
        Vec3 {
            x: -2177654.3087887135,
            y: 4388753.000599514,
            z: 4070091.3391014845,
        }
    } else {
        node.local_transform.translation
    };
    let r = node.local_transform.rotation; // {x,y,z,w}
    let s = node.local_transform.scale; // {x,y,z}
    // 提取旋转四元数分量
    let (qx, qy, qz, qw) = (r.x, r.y, r.z, r.w);
    let (sx, sy, sz) = (s.x, s.y, s.z);

    let qx2 = qx * qx;
    let qy2 = qy * qy;
    let qz2 = qz * qz;
    let qxy = qx * qy;
    let qzw = qz * qw;
    let qxz = qx * qz;
    let qyw = qy * qw;
    let qyz = qy * qz;
    let qxw = qx * qw;

    let m = [
        // 列0
        sx * (1.0 - 2.0 * (qy2 + qz2)),
        2.0 * (qxy - qzw),
        2.0 * (qxz + qyw),
        0.0,
        // 列1
        2.0 * (qxy + qzw),
        sy * (1.0 - 2.0 * (qx2 + qz2)),
        2.0 * (qyz - qxw),
        0.0,
        // 列2
        2.0 * (qxz - qyw),
        2.0 * (qyz + qxw),
        sz * (1.0 - 2.0 * (qx2 + qy2)),
        0.0,
        // 列3
        t.x,
        t.y,
        t.z,
        1.0,
    ];
    // 当前目录下创建tileset.json
    let tileset_json_file = tile_dir.join("tileset.json");
    let mut file = File::create(tileset_json_file).unwrap();

    // 返回子节点的最大范围
    if children_bb_geoes.len() == 0 {
        println!(
            "children_bb_geoes 是空的[{}] chilren.size:{}, glb: {}",
            node.element.name,
            children_tilesets.len(),
            node.mesh.is_none()
        );
        println!("包围盒空了");
    }
    let max_bv = compute_max_bv(&children_bb_geoes);

    let parent_ge = compute_geo_error(max_bv);

    // 子节点tileset.json文件
    let tileset_data = if children_tilesets.len() > 0 {
        serde_json::json!({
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
                "content": if let Some(m) = &node.mesh {
                    let mesh_id = m.element.element_id.to_string();
                    serde_json::json!({ "uri": format!("{}.glb", mesh_id) })
                } else {
                    serde_json::json!({})
                },

                "transform": m
            },
            "extensionsUsed": [
                "3DTILES_content_gltf"
            ],
            "ext1": format!("{}/{}", long_path, node.element.element_id),
            "extensionsRequired": [
                "3DTILES_content_gltf"
            ]
        })
    } else {
        serde_json::json!({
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
                "content": if let Some(m) = &node.mesh {
                    let mesh_id = m.element.element_id.to_string();
                    serde_json::json!({ "uri": format!("{}.glb", mesh_id) })
                } else {
                    serde_json::json!({})
                },
                "children": children_tilesets,
                "transform": m
            },
            "extensionsUsed": [
                "3DTILES_content_gltf"
            ],
            "ext1": format!("{}/{}", long_path, node.element.element_id),
            "extensionsRequired": [
                "3DTILES_content_gltf"
            ]
        })
    };
    file.write_all(
        serde_json::to_string_pretty(&tileset_data)
            .unwrap()
            .as_bytes(),
    )
    .unwrap();
    // 当前节点的包围盒、误差、以及本节点的变换矩阵
    BBoxAndGeoError::new(max_bv, parent_ge, Some(m))
}

pub fn compute_max_bv(bvs: &Vec<BBoxAndGeoError>) -> [f64; 12] {
    let max_bv: [f64; 12] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

    if bvs.is_empty() {
        return max_bv;
    }

    let mut curr = bvs[0].bbox;
    for i in 1..bvs.len() {
        merge_aabb(&mut curr, &bvs[i].bbox);
    }

    curr

    // // 初始化max_bv为第一个子节点的变换后AABB
    // let first = &bvs[0];
    // let transformed = transform_aabb(&first.bbox, &first.transform);
    // max_bv.copy_from_slice(&transformed);
    // // 合并后续所有子节点的变换后AABB
    // for bv in &bvs[1..] {
    //     let transformed = transform_aabb(&bv.bbox, &bv.transform);
    //     merge_aabb(&mut max_bv, &transformed);
    // }
    // return max_bv;
}

// 辅助函数：将AABB从本地坐标系变换到世界坐标系
fn transform_aabb(local_aabb: &[f64; 12], transform: &[f64; 16]) -> [f64; 12] {
    let center = [local_aabb[0], local_aabb[1], local_aabb[2]];
    let half_extents = [local_aabb[3], local_aabb[7], local_aabb[11]];
    // 变换中心点
    let world_center = [
        transform[0] * center[0]
            + transform[4] * center[1]
            + transform[8] * center[2]
            + transform[12],
        transform[1] * center[0]
            + transform[5] * center[1]
            + transform[9] * center[2]
            + transform[13],
        transform[2] * center[0]
            + transform[6] * center[1]
            + transform[10] * center[2]
            + transform[14],
    ];
    // 计算变换后的半长轴（仅考虑旋转和缩放，忽略平移）
    let axis_x = [transform[0], transform[1], transform[2]];
    let axis_y = [transform[4], transform[5], transform[6]];
    let axis_z = [transform[8], transform[9], transform[10]];
    let scaled_x = vec3_scale(&axis_x, half_extents[0]);
    let scaled_y = vec3_scale(&axis_y, half_extents[1]);
    let scaled_z = vec3_scale(&axis_z, half_extents[2]);
    // 计算变换后AABB的半长轴（轴对齐包围盒的半长轴为各方向分量绝对值之和）
    let world_half_extents = [
        scaled_x[0].abs() + scaled_y[0].abs() + scaled_z[0].abs(),
        scaled_x[1].abs() + scaled_y[1].abs() + scaled_z[1].abs(),
        scaled_x[2].abs() + scaled_y[2].abs() + scaled_z[2].abs(),
    ];
    [
        world_center[0],
        world_center[1],
        world_center[2],
        world_half_extents[0],
        0.0,
        0.0,
        0.0,
        world_half_extents[1],
        0.0,
        0.0,
        0.0,
        world_half_extents[2],
    ]
}
// 辅助函数：向量缩放
fn vec3_scale(v: &[f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}
// 辅助函数：合并两个AABB
fn merge_aabb(dest: &mut [f64; 12], src: &[f64; 12]) {
    // 计算dest的min/max
    let dest_min = [dest[0] - dest[3], dest[1] - dest[7], dest[2] - dest[11]];
    let dest_max = [dest[0] + dest[3], dest[1] + dest[7], dest[2] + dest[11]];
    // 计算src的min/max
    let src_min = [src[0] - src[3], src[1] - src[7], src[2] - src[11]];
    let src_max = [src[0] + src[3], src[1] + src[7], src[2] + src[11]];
    // 计算合并后的min/max
    let merged_min = [
        dest_min[0].min(src_min[0]),
        dest_min[1].min(src_min[1]),
        dest_min[2].min(src_min[2]),
    ];
    let merged_max = [
        dest_max[0].max(src_max[0]),
        dest_max[1].max(src_max[1]),
        dest_max[2].max(src_max[2]),
    ];
    // 更新dest为合并后的AABB
    dest[0] = (merged_min[0] + merged_max[0]) / 2.0; // 新中心x
    dest[1] = (merged_min[1] + merged_max[1]) / 2.0; // 新中心y
    dest[2] = (merged_min[2] + merged_max[2]) / 2.0; // 新中心z
    dest[3] = (merged_max[0] - merged_min[0]) / 2.0; // 新半长x
    dest[7] = (merged_max[1] - merged_min[1]) / 2.0; // 新半长y
    dest[11] = (merged_max[2] - merged_min[2]) / 2.0; // 新半长z
}
