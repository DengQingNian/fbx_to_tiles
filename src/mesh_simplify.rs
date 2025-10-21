use std::{cmp::Ordering, collections::{BinaryHeap, HashMap, HashSet}};
use std::cmp::Reverse;
use crate::glb::GLbVertex;


// 假设Q矩阵类型（若用QEM算法）
type QMatrix = [[f32; 4]; 4];


// 策略枚举定义
#[derive(Debug, Clone, Copy)]
pub enum SimplifyStrategy {
    Ratio(f32),              // 保留原始数量的比例 (0.0-1.0)
    Absolute(usize),         // 固定目标数量
    ErrorThreshold(f32),     // 最大允许位置误差 (单位: 几何空间距离)
    FeaturePreserving(Importance), // 基于特征重要性
}
#[derive(Debug, Clone, Copy)]
pub enum Importance {
    Low, Medium, High
}

#[derive(Debug, Clone, PartialEq)]
struct Edge {
    a: usize,
    b: usize,
    error: f32,
}

impl Eq for Edge {
    
}


impl Ord for Edge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
       if self.error.is_nan() || other.error.is_nan() {
            Ordering::Equal
        } else {
            self.error.partial_cmp(&other.error).unwrap()
        }
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Edge) -> Option<std::cmp::Ordering> { 
        if self.error.is_nan() || other.error.is_nan() {
            None
        } else {
            self.error.partial_cmp(&other.error)
        }
     }
}

// 计算边误差（基于Q矩阵，O(1)复杂度）
fn compute_edge_error(q_a: &QMatrix, q_b: &QMatrix, v: &[f32; 3]) -> f32 {
    let v_h = [v[0], v[1], v[2], 1.0]; // 齐次坐标
    let mut q_sum = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            q_sum[i][j] = q_a[i][j] + q_b[i][j];
        }
    }
    // 计算v_h · Q_sum · v_h
    let mut res = 0.0;
    for i in 0..4 {
        let mut dot = 0.0;
        for j in 0..4 {
            dot += q_sum[i][j] * v_h[j];
        }
        res += v_h[i] * dot;
    }
    res
}


// 预计算顶点Q矩阵（QEM算法核心，需根据实际顶点属性实现）
fn compute_vertex_qmatrix(vertex: &GLbVertex) -> QMatrix {
    // 示例：平面方程ax+by+cz+d=0，Q = [a² ab ac ad; ab b² bc bd; ac bc c² cd; ad bd cd d²]
    // 实际需根据顶点的法线/平面信息计算，此处为占位
    [[1.0, 0.0, 0.0, 0.0],
     [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0],
     [0.0, 0.0, 0.0, 1.0]]
}

// 计算合并后顶点位置（基于Q矩阵）
fn compute_target_position(q_a: &QMatrix, q_b: &QMatrix) -> [f32; 3] {
    let mut q_sum = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            q_sum[i][j] = q_a[i][j] + q_b[i][j];
        }
    }
    // 求Q_sum的逆矩阵（简化版，假设最后一行是[0,0,0,1]）
    let mut inv = [[0.0; 4]; 4];
    for i in 0..3 {
        for j in 0..3 {
            inv[i][j] = q_sum[i][j];
        }
        inv[i][3] = -q_sum[i][3];
    }
    inv[3] = [0.0, 0.0, 0.0, 1.0];
    // 计算v = inv · [0,0,0,1]^T（齐次坐标）
    let mut v = [0.0; 3];
    for i in 0..3 {
        v[i] = inv[i][3];
    }
    v
}

// 修改simplify_vertices函数中的顶点清理逻辑
pub fn simplify_vertices(
    vertices: &Vec<GLbVertex>,
    indices: &Vec<[usize; 3]>,
    target_count: usize
) -> (Vec<GLbVertex>, Vec<[usize; 3]>) {
    println!("简化计算{}-->{}", vertices.len(), target_count);
    let mut vertices = vertices.to_vec();
    let mut indices = indices.to_vec();
    let num_vertices = vertices.len();
    let num_indices = indices.len();
    // 1. 预计算顶点Q矩阵（QEM核心优化）
    let mut q_matrices: Vec<QMatrix> = vertices.iter().map(compute_vertex_qmatrix).collect();
    // 2. 初始化数据结构（利用顶点ID连续性优化）
    let mut vertex_adj: Vec<Vec<usize>> = vec![vec![]; num_vertices]; // 相邻顶点列表（Vec比HashMap快）
    let mut vertex_triangles: Vec<Vec<usize>> = vec![vec![]; num_vertices]; // 顶点关联的三角形索引
    let mut edge_set: HashSet<(usize, usize)> = HashSet::with_capacity(num_indices * 3 / 2);
    let mut active_edges = BinaryHeap::with_capacity(num_indices * 3 / 2);
    let mut removed = vec![false; num_vertices]; // 用Vec<bool>标记移除状态（比HashSet快）
    let mut current_count = num_vertices; // 当前有效顶点数（避免重复计算）
    let actual_target = target_count.max(1);
    // 3. 构建初始边集与关联关系
    for (tri_idx, tri) in indices.iter().enumerate() {
        for i in 0..3 {
            let a = tri[i];
            let b = tri[(i + 1) % 3];
            let key = (a.min(b), a.max(b));
            // 添加唯一边到优先队列
            if edge_set.insert(key) {
                let error = compute_edge_error(&q_matrices[a], &q_matrices[b], &vertices[a].position);
                active_edges.push(Reverse(Edge { a, b, error }));
            }
            // 更新相邻列表与三角形关联
            vertex_adj[a].push(b);
            vertex_adj[b].push(a);
            vertex_triangles[a].push(tri_idx);
            vertex_triangles[b].push(tri_idx);
        }
    }
    // 4. 核心简化循环（减少无效操作）
    while current_count > actual_target {
        println!("化简 {}>>>{}", current_count, target_count);
        let Some(Reverse(edge)) = active_edges.pop() else { break };
        let (a, b) = (edge.a, edge.b);
        // 跳过已移除顶点或无效边
        if removed[a] || removed[b] || edge.a == edge.b {
            continue;
        }
        let (keep, remove) = (a, b);
        removed[remove] = true;
        current_count -= 1;
        // 5. 计算合并后顶点位置与Q矩阵（QEM优化）
        let target_pos = compute_target_position(&q_matrices[keep], &q_matrices[remove]);
        vertices[keep].position = target_pos;
        // 合并Q矩阵（后续边误差计算用）
        for i in 0..4 {
            for j in 0..4 {
                q_matrices[keep][i][j] += q_matrices[remove][i][j];
            }
        }
        // 6. 快速更新三角形（仅处理关联三角形，避免全量遍历）
        let mut affected_tris: HashSet<usize> = HashSet::new();
        affected_tris.extend(&vertex_triangles[keep]);
        affected_tris.extend(&vertex_triangles[remove]);
        let mut new_indices = Vec::with_capacity(affected_tris.len());
        let mut tri_removed = vec![false; num_indices];
        for &tri_idx in &affected_tris {
            if tri_removed[tri_idx] { continue; }
            let mut tri = indices[tri_idx];
            // 替换移除顶点为保留顶点
            for i in 0..3 {
                if tri[i] == remove {
                    tri[i] = keep;
                }
            }
            // 过滤退化三角形
            if tri[0] != tri[1] && tri[1] != tri[2] && tri[0] != tri[2] {
                new_indices.push(tri);
            }
            tri_removed[tri_idx] = true;
        }
        // 替换受影响的三角形（保留未受影响的三角形）
        let mut filtered_indices = Vec::with_capacity(num_indices - affected_tris.len() + new_indices.len());
        for (tri_idx, tri) in indices.iter().enumerate() {
            if !tri_removed[tri_idx] {
                filtered_indices.push(*tri);
            }
        }
        filtered_indices.extend(new_indices);
        indices = filtered_indices;
        // 7. 高效更新相邻关系（合并remove的相邻顶点到keep）
        let mut keep_adj = std::mem::take(&mut vertex_adj[keep]);
        let remove_adj = std::mem::take(&mut vertex_adj[remove]);
        // 合并相邻顶点（去重+移除已删除顶点）
        for &v in &remove_adj {
            if !removed[v] && v != keep {
                keep_adj.push(v);
                // 更新v的相邻列表（移除remove，添加keep）
                if let Some(pos) = vertex_adj[v].iter().position(|&x| x == remove) {
                    vertex_adj[v][pos] = keep;
                }
                // 添加新边到优先队列（避免重复）
                let key = (keep.min(v), keep.max(v));
                if edge_set.insert(key) {
                    let error = compute_edge_error(&q_matrices[keep], &q_matrices[v], &vertices[keep].position);
                    active_edges.push(Reverse(Edge { a: keep, b: v, error }));
                }
            }
        }
        vertex_adj[keep] = keep_adj;
        vertex_adj[remove].clear(); // 清空已移除顶点的相邻列表
        // 8. 更新顶点-三角形关联（移除remove的关联）
        vertex_triangles[remove].clear();
        // 优化：仅更新keep的三角形关联（后续处理用）
        vertex_triangles[keep].retain(|&tri_idx| !tri_removed[tri_idx]);
    }
    // 9. 生成最终顶点与索引（用数组映射优化）
    let mut new_vertices = Vec::with_capacity(current_count);
    let mut remap = vec![usize::MAX; num_vertices]; // 旧ID→新ID映射（数组比HashMap快）
    for (old_id, v) in vertices.iter().enumerate() {
        if !removed[old_id] {
            remap[old_id] = new_vertices.len();
            new_vertices.push(v.clone());
        }
    }
    let mut new_indices = Vec::with_capacity(indices.len());
    for tri in indices {
        let a = remap[tri[0]];
        let b = remap[tri[1]];
        let c = remap[tri[2]];
        if a != usize::MAX && b != usize::MAX && c != usize::MAX && a != b && b != c && a != c {
            new_indices.push([a, b, c]);
        }
    }
    // 安全防护
    if new_vertices.is_empty() && !vertices.is_empty() {
        new_vertices.push(vertices[0].clone());
    }
    (new_vertices, new_indices)
}

// 为仅有顶点数据生成三角形索引的辅助函数
pub fn generate_indices_from_vertices(vertices: &Vec<GLbVertex>) -> Vec<[usize; 3]> {
    let mut indices = Vec::new();
    // 简单三角化：假设顶点按顺序构成三角形带（实际应用需根据顶点拓扑调整）
    for i in 2..vertices.len() {
        if i % 2 == 0 {
            indices.push([i - 2, i - 1, i]); // 偶数索引三角形
        } else {
            indices.push([i - 1, i - 2, i]); // 奇数索引三角形（修复缠绕顺序）
        }
    }
    indices
}

/// 动态计算目标顶点数
pub fn calculate_target_count(original_count: usize, strategy: SimplifyStrategy) -> usize {
    match strategy {
        // 1. 比例模式（最常用）
        SimplifyStrategy::Ratio(ratio) => {
            (original_count as f32 * ratio.clamp(0.1, 0.9)) as usize  // 限制比例在10%-90%
        }
        // 2. 绝对数量模式
        SimplifyStrategy::Absolute(count) => count.clamp(3, original_count),  // 至少保留3个顶点
        
        // 3. 误差阈值模式（基于位置精度）
        SimplifyStrategy::ErrorThreshold(threshold) => {
            let min_count = (original_count as f32 * 0.1) as usize;  // 最小保留10%
            let max_error = threshold * threshold;  // 平方距离阈值
            
            // 这里需要实际计算误差分布，返回满足误差的最小顶点数
            // 简化实现：假设每减少10%顶点增加0.1误差
            let estimated_ratio = 1.0 - (max_error / 1.0).clamp(0.1, 0.9);

            (((original_count as f32) * estimated_ratio) as usize)
                .max(min_count)
                .min(original_count)
        }
        
        // 4. 视觉重要性模式（结合模型特征）
        SimplifyStrategy::FeaturePreserving(importance) => {
            let base_ratio = match importance {
                Importance::Low => 0.3,    // 低重要性模型保留30%
                Importance::Medium => 0.5, // 中等保留50%
                Importance::High => 0.7,   // 高重要性保留70%
            };
            (original_count as f32 * base_ratio) as usize
        }
    }
}

