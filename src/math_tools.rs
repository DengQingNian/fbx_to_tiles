#[derive(Clone, Copy)]
pub struct BBoxAndGeoError {
    pub bbox: [f64; 12],
    pub geo_error: f64,
    // 4x4
    pub transform: [f64; 16],
}


impl BBoxAndGeoError {
    pub fn new(bbox: [f64; 12], geo_error: f64, transform: Option<[f64; 16]>) -> Self {
        BBoxAndGeoError {
            bbox: bbox,
            geo_error: geo_error,
            transform: if let Some(t) = transform {
                t
            } else {
                [
                    1.0, 0.0, 0.0, 0.0, 
                    0.0, 1.0, 0.0, 0.0, 
                    0.0, 0.0, 1.0, 0.0, 
                    0.0, 0.0, 0.0, 1.0,
                ]
            },
        }
    }

    pub fn with_transform(self) -> BBoxAndGeoError {
            // 提取中心和半轴
        let center = [self.bbox[0], self.bbox[1], self.bbox[2]];
        let half = [self.bbox[3], self.bbox[7], self.bbox[11]];
        // 构建8个顶点 (中心 ± 半轴组合)
        let directions = [
            [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0], [1.0, -1.0, 1.0], [-1.0, -1.0, 1.0],
            [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0], [1.0, -1.0, -1.0], [-1.0, -1.0, -1.0],
        ];
        let vertices: Vec<[f64; 4]> = directions.iter()
            .map(|d| [
                center[0] + d[0] * half[0],
                center[1] + d[1] * half[1],
                center[2] + d[2] * half[2],
                1.0,
            ])
            .collect();
        // 应用4x4变换矩阵
        let transformed: Vec<[f64; 3]> = vertices.iter()
            .map(|v| {
                let x = self.transform[0]*v[0] + self.transform[1]*v[1] + self.transform[2]*v[2] + self.transform[3]*v[3];
                let y = self.transform[4]*v[0] + self.transform[5]*v[1] + self.transform[6]*v[2] + self.transform[7]*v[3];
                let z = self.transform[8]*v[0] + self.transform[9]*v[1] + self.transform[10]*v[2] + self.transform[11]*v[3];
                [x, y, z]
            })
            .collect();
        // 计算新包围盒
        let min_x = transformed.iter().map(|v| v[0]).fold(f64::INFINITY, f64::min);
        let max_x = transformed.iter().map(|v| v[0]).fold(f64::NEG_INFINITY, f64::max);
        let min_y = transformed.iter().map(|v| v[1]).fold(f64::INFINITY, f64::min);
        let max_y = transformed.iter().map(|v| v[1]).fold(f64::NEG_INFINITY, f64::max);
        let min_z = transformed.iter().map(|v| v[2]).fold(f64::INFINITY, f64::min);
        let max_z = transformed.iter().map(|v| v[2]).fold(f64::NEG_INFINITY, f64::max);
        // 按格式重组bbox (center_x, center_y, center_z, half_x, 0, 0, 0, half_y, 0, 0, 0, half_z)
        let new_center_x = (min_x + max_x) / 2.0;
        let new_center_y = (min_y + max_y) / 2.0;
        let new_center_z = (min_z + max_z) / 2.0;
        let new_half_x = (max_x - min_x) / 2.0;
        let new_half_y = (max_y - min_y) / 2.0;
        let new_half_z = (max_z - min_z) / 2.0;
        BBoxAndGeoError {
            bbox: [new_center_x, new_center_y, new_center_z, new_half_x, 0.0, 0.0, 0.0, new_half_y, 0.0, 0.0, 0.0, new_half_z],
            geo_error: self.geo_error,
            transform: self.transform,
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

pub type Transform = [f64; 16];
pub fn unit_matrix() -> Transform {
    [
        1.0, 0.0, 0.0, 0.0,
        1.0, 1.0, 0.0, 0.0,
        1.0, 0.0, 1.0, 0.0,
        1.0, 0.0, 0.0, 1.0,
    ]
}

pub fn multiply_transform(a: &Transform, b: &Transform) -> Transform {
    let mut result = [0.0; 16];
    for i in 0..4 {
        for j in 0..4 {
            result[i * 4 + j] = a[i * 4 + 0] * b[0 * 4 + j]
                + a[i * 4 + 1] * b[1 * 4 + j]
                + a[i * 4 + 2] * b[2 * 4 + j]
                + a[i * 4 + 3] * b[3 * 4 + j];
        }
    }
    result
}


pub fn transform_point(matrix: &[f64; 16], point: [f64; 3]) ->  [f64; 3] {
    let x = point[0] * matrix[0] + point[1] * matrix[4] + point[2] * matrix[8] + matrix[12];
    let y = point[0] * matrix[1] + point[1] * matrix[5] + point[2] * matrix[9] + matrix[13];
    let z = point[0] * matrix[2] + point[1] * matrix[6] + point[2] * matrix[10] + matrix[14];
    [x, y, z]
}