use std::{cmp::Ordering, collections::{BinaryHeap, HashMap, HashSet}};

use crate::glb::GLbVertex;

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

fn compute_edge_error(v1: &GLbVertex, v2: &GLbVertex) -> f32 {
    let dx = v2.position[0] - v1.position[0];
    let dy = v2.position[1] - v1.position[1];
    let dz = v2.position[2] - v1.position[2];
    (dx * dx + dy * dy + dz * dz) / 4.0
}

fn compute_target_position(v1: &GLbVertex, v2: &GLbVertex) -> [f32; 3] {
    v1.position // 保留原始顶点位置而非平均，避免特征丢失
    // [(v1.position[0] + v2.position[0]) / 2.0,
    //  (v1.position[1] + v2.position[1]) / 2.0,
    //  (v1.position[2] + v2.position[2]) / 2.0]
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
    let mut active_edges = BinaryHeap::new();
    let mut vertex_edges: HashMap<usize, Vec<Edge>> = HashMap::new();
    let mut removed = HashSet::new();
    // 构建初始边集
    let mut edge_set = HashSet::new();
    for tri in indices.iter() {
        for i in 0..3 {
            let a = tri[i];
            let b = tri[(i + 1) % 3];
            let (min_v, max_v) = (a.min(b), a.max(b));
            if edge_set.insert((min_v, max_v)) {
                let error = compute_edge_error(&vertices[a], &vertices[b]);
                let edge = Edge { a, b, error };
                active_edges.push(edge.clone());
                vertex_edges.entry(a).or_default().push(edge.clone());
                vertex_edges.entry(b).or_default().push(edge);
            }
        }
    }
    // 修复：限制最小顶点数为1
    let actual_target = target_count.max(1);
    while vertices.len() - removed.len() > actual_target {
        let Some(edge) = active_edges.pop() else { break };
        if removed.contains(&edge.a) || removed.contains(&edge.b) {
            continue;
        }
        // 始终保留顶点a，标记b为移除
        let (keep, remove) = (edge.a, edge.b);
        removed.insert(remove);
        let target_pos = compute_target_position(&vertices[keep], &vertices[remove]);
        vertices[keep].position = target_pos;
        // 更新三角形索引（修复重复顶点检查）
        let mut new_indices = Vec::with_capacity(indices.len());
        for tri in indices.drain(..) {
            let mut new_tri = [0; 3];
            for i in 0..3 {
                new_tri[i] = if tri[i] == remove { keep } else { tri[i] };
            }
            // 仅保留非退化三角形（三个顶点不完全相同）
            if new_tri[0] != new_tri[1] && new_tri[1] != new_tri[2] && new_tri[0] != new_tri[2] {
                new_indices.push(new_tri);
            }
        }
        indices = new_indices;
        // 更新关联边
        let adjacent: Vec<usize> = vertex_edges[&remove]
            .iter()
            .filter_map(|e| {
                if e.a == remove { Some(e.b) }
                else if e.b == remove { Some(e.a) }
                else { None }
            })
            .filter(|v| !removed.contains(v) && *v != keep)
            .collect();
        // 添加新边
        for &v in &adjacent {
            let error = compute_edge_error(&vertices[keep], &vertices[v]);
            let edge = Edge { a: keep, b: v, error };
            active_edges.push(edge.clone());
            vertex_edges.entry(keep).or_default().push(edge.clone());
            vertex_edges.entry(v).or_default().push(edge);
        }
    }
    // 提取未移除的顶点（修复核心问题）
    let mut new_vertices = Vec::new();
    let mut vertex_map = HashMap::new();
    for (i, v) in vertices.iter().enumerate() {
        if !removed.contains(&i) {
            vertex_map.insert(i, new_vertices.len());
            new_vertices.push(v.clone());
        }
    }
    // 过滤无效索引并映射
    let mut new_indices = Vec::new();
    for tri in indices {
        let a = match vertex_map.get(&tri[0]) { Some(&id) => id, None => continue };
        let b = match vertex_map.get(&tri[1]) { Some(&id) => id, None => continue };
        let c = match vertex_map.get(&tri[2]) { Some(&id) => id, None => continue };
        if a != b && b != c && a != c {
            new_indices.push([a, b, c]);
        }
    }
    // 安全防护：确保至少保留1个顶点
    if new_vertices.is_empty() && !vertices.is_empty() {
        new_vertices.push(vertices[0].clone());
    }


    // 索引去重处理
    let mut unique_indices = HashSet::new();
    for tri in new_indices.drain(..) {
        // 标准化三角形顶点顺序（按升序排列）
        let mut sorted = tri;
        sorted.sort();
        unique_indices.insert((sorted[0], sorted[1], sorted[2]));
    }
    let new_indices: Vec<[usize; 3]> = unique_indices
        .into_iter()
        .map(|(a, b, c)| [a, b, c])
        .collect();

    (new_vertices, new_indices) 

    // (new_vertices, new_indices)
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

