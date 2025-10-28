#[derive(Clone, Copy)]
pub struct BBoxAndGeoError {
    pub bbox: [f64; 12],
    pub geo_error: f64
}

pub type Transform = [f64; 16];

#[derive(Debug)]
pub struct Vertex {
    pub mesh_id: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub base_color: Option<[f64; 3]>,
    // pub spec_color: Option<[f64; 4]>,
}

impl BBoxAndGeoError {
    pub fn new(bbox: [f64; 12], geo_error: f64) -> Self {
        BBoxAndGeoError {
            bbox: bbox,
            geo_error: geo_error
        }
    }
}

pub fn compute_geo_error(bbox: [f64; 12]) -> f64 {
    let min_x = bbox[0];
    let min_y = bbox[1];
    let min_z = bbox[2];
    let max_x = bbox[3];
    let max_y = bbox[4];
    let max_z = bbox[5];

    let dx = max_x - min_x;
    let dy = max_y - min_y;
    let dz = max_z - min_z;

    (dx * dx + dy * dy + dz * dz).sqrt()
}

// 最大最小顶点生成box包围盒
pub fn compute_bbox(min_b: [f64; 3], max_b: [f64; 3]) -> [f64; 12] {
    let center_x = (min_b[0] + max_b[0]) / 2.0;
    let center_y = (min_b[1] + max_b[1]) / 2.0;
    let center_z = (min_b[2] + max_b[2]) / 2.0;

    let half_x = (max_b[0] - min_b[0]) / 2.0;
    let half_y = (max_b[1] - min_b[1]) / 2.0;
    let half_z = (max_b[2] - min_b[2]) / 2.0;

    [
        center_x, center_y, center_z, half_x, 0.0, 0.0, 0.0, half_y, 0.0, 0.0, 0.0, half_z,
    ]
}


pub fn transform_point(matrix: &[f64; 16], point: [f64; 3]) ->  [f64; 3] {
    let x = point[0] * matrix[0] + point[1] * matrix[4] + point[2] * matrix[8] + matrix[12];
    let y = point[0] * matrix[1] + point[1] * matrix[5] + point[2] * matrix[9] + matrix[13];
    let z = point[0] * matrix[2] + point[1] * matrix[6] + point[2] * matrix[10] + matrix[14];
    [x, y, z]
}

pub fn ufbx_transform_to_matrix(fbx_transform: ufbx::Transform) -> Transform {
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



// 计算获取最大包围盒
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
