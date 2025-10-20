use std::fs::File;
use std::io::{Error, Read, Write};

use crate::math_tools::Vertex;

// 一个顶点的二进制大小，4+24=28 bytes
const VERTEX_SIZE: usize = std::mem::size_of::<u32>() + 3 * std::mem::size_of::<f64>();

// 把顶点数据写出到文件
pub fn write_vertices_raw(vertices: &Vec<Vertex>, path: &str) -> std::io::Result<()> {
    println!("写入顶点{}个-->[{}]", vertices.len(), path);

    // 预分配缓冲区（假设每个Vertex约20字节，按实际大小调整）
    let mut buffer = Vec::with_capacity(vertices.len() * 20);

    // 将所有顶点数据写入缓冲区
    for v in vertices {
        buffer.extend_from_slice(&v.mesh_id.to_le_bytes());
        buffer.extend_from_slice(&v.x.to_le_bytes());
        buffer.extend_from_slice(&v.y.to_le_bytes());
        buffer.extend_from_slice(&v.z.to_le_bytes());
    }

    // 一次性写入文件并刷新
    let mut file = File::create(path)?;
    file.write_all(&buffer)?;
    file.flush()?;

    println!("写入完成");
    Ok(())
}

// 获取按批次读取数据的迭代器
pub fn read_vertices_batched(
    path: &str,
    limit_size: usize,
) -> Result<impl Iterator<Item = Result<Vec<Vertex>, Error>>, Error> {
    println!("按最大{} B大小获取顶点数据", limit_size);
    Ok(BatchReader {
        file: File::open(path)?,
        limit_size,
        remaining: vec![]
    })
}
struct BatchReader {
    file: File,
    // 获取到的批次的顶点合起来最大的字节数量
    limit_size: usize,
    remaining: Vec<Vertex>,
}

// 这里的分页算法存在问题。
impl Iterator for BatchReader {
    type Item = Result<Vec<Vertex>, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        // limit_size字节,除以3 得到顶点数
        let actually_vertices: usize = self.limit_size / VERTEX_SIZE;
        // 1. 合并上一次剩余的顶点
        let mut batch = std::mem::take(&mut self.remaining);
        batch.reserve(actually_vertices);
        // 需要读取的大小
        let buffer_size = VERTEX_SIZE * actually_vertices;
        let mut buffer = vec![0; buffer_size];
        let n = match self.file.read(&mut buffer) {
            Ok(n) => n,
            Err(e) => return Some(Err(e)),
        };
        // 是否已到文件末尾
        let eof = n == 0;
        // 2. 处理新读取的顶点
        for i in 0..(n / VERTEX_SIZE) {
            let data = &buffer[i * VERTEX_SIZE..(i + 1) * VERTEX_SIZE];
            let mesh_id = u32::from_le_bytes(data[0..4].try_into().unwrap());
            let x = f64::from_le_bytes(data[4..12].try_into().unwrap());
            let y = f64::from_le_bytes(data[12..20].try_into().unwrap());
            let z = f64::from_le_bytes(data[20..28].try_into().unwrap());
            batch.push(Vertex { mesh_id, x, y, z });
        }
        // 3. 计算有效顶点数（EOF时返回所有剩余顶点，否则取3的倍数）
        let valid_count = if eof {
            batch.len()
        } else {
            (batch.len() / 3) * 3
        };
        if valid_count == 0 {
            if eof {
                None // EOF且无顶点，结束
            } else {
                self.remaining = batch; // 缓存未处理顶点，等待下一次读取
                None
            }
        } else {
            // 分割返回部分和剩余部分
            let remaining = batch.split_off(valid_count);
            self.remaining = remaining;
            Some(Ok(batch))
        }
    }
}
