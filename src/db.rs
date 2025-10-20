use std::fs::File;
use std::io::{Error, Read, Write};

use crate::math_tools::Vertex;

// 一个顶点的二进制大小，4+24=28 bytes
const VERTEX_SIZE: usize = std::mem::size_of::<u32>() + 3 * std::mem::size_of::<f64>();

// 把顶点数据写出到文件
pub fn write_vertices_raw(vertices: &Vec<Vertex>, path: &str) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    for v in vertices {
        file.write(&v.mesh_id.to_le_bytes())?;
        file.write(&v.x.to_le_bytes())?;
        file.write(&v.y.to_le_bytes())?;
        file.write(&v.z.to_le_bytes())?;
    }
    file.flush()?;
    file.sync_all()?;
    Ok(())
}

// 获取按批次读取数据的迭代器
pub fn read_vertices_batched(path: &str, limit_size: usize) -> Result<impl Iterator<Item = Result<Vec<Vertex>, Error>>, Error> {
    println!("按最大{}B大小获取顶点数据", limit_size);
    Ok(BatchReader {
        file: File::open(path)?
    })
}
struct BatchReader {
    file: File
}

// 这里的分页算法存在问题。
impl Iterator for BatchReader {
    type Item = Result<Vec<Vertex>, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        const BATCH_SIZE: usize = 1024; // 3072 vertices per batch (1024 triangles)
        let mut batch = Vec::with_capacity(BATCH_SIZE * 3);
        let mut buffer = [0; VERTEX_SIZE * BATCH_SIZE * 3]; // Pre-allocated buffer

        while batch.len() < BATCH_SIZE * 3 {
            // Read directly into aligned buffer
            let read_size = (BATCH_SIZE * 3 - batch.len()) * VERTEX_SIZE;
            let n = match self.file.read(&mut buffer[..read_size]) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            // Process in chunks without Vec drain
            let mut pos = 0;
            while pos + VERTEX_SIZE <= n {
                let data = &buffer[pos..pos + VERTEX_SIZE];
                let mesh_id = u32::from_le_bytes(data[0..4].try_into().unwrap());
                let x = f64::from_le_bytes(data[4..12].try_into().unwrap());
                let y = f64::from_le_bytes(data[12..20].try_into().unwrap());
                let z = f64::from_le_bytes(data[20..28].try_into().unwrap());
                batch.push(Vertex { mesh_id, x, y, z });
                pos += VERTEX_SIZE;
            }
        }
        // Truncate to multiple of 3
        let valid_count = (batch.len() / 3) * 3;
        if valid_count == 0 {
            None
        } else {
            batch.truncate(valid_count);
            Some(Ok(batch))
        }
    }
}