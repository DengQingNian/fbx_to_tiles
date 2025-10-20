use crate::math_tools::Vertex;
use std::fs::File;
use std::io;
use std::io::{Error, Read, Write};
use std::path::Path;

// 一个顶点的二进制大小，4+24=28 + 64 bytes
const VERTEX_SIZE: usize = size_of::<u32>() // mesh id
        + 3 * size_of::<f64>()  // xyz
        + 8 * size_of::<f64>(); // color x4 rgba x2

struct BatchReader {
    file: File,
    // 获取到的批次的顶点合起来最大的字节数量
    limit_size: usize,
    remaining: Vec<Vertex>,
}
pub struct VertexWriter {
    buffer: Vec<u8>,
    file: File,
    buffer_size: usize,
}

impl VertexWriter {
    // 创建新的顶点写入器，指定文件路径和缓冲区大小（字节）
    pub fn new<P: AsRef<Path>>(path: P, buffer_size: usize) -> io::Result<Self> {
        Ok(Self {
            buffer: Vec::with_capacity(buffer_size),
            file: File::create(path)?,
            buffer_size,
        })
    }
    // 写入单个顶点到缓冲区，缓冲区满时自动刷新到文件
    pub fn write_vertex(&mut self, v: &Vertex) -> io::Result<()> {
        let vertex_bytes = std::mem::size_of::<Vertex>();
        // 检查缓冲区剩余空间是否足够容纳新顶点
        if self.buffer.len() + vertex_bytes > self.buffer_size {
            self.flush()?;
        }
        // 将顶点各个字段按小端字节序写入缓冲区
        self.buffer.extend_from_slice(&v.mesh_id.to_le_bytes());
        self.buffer.extend_from_slice(&v.x.to_le_bytes());
        self.buffer.extend_from_slice(&v.y.to_le_bytes());
        self.buffer.extend_from_slice(&v.z.to_le_bytes());

            let base_color = if let Some(base_color) = v.base_color {
                base_color
            } else {
                [1.0, 1.0, 1.0, 0.0]
            };

            let br = base_color[0];
            let bg = base_color[1];
            let bb = base_color[2];
            let ba = base_color[3];
            self.buffer.extend_from_slice(&br.to_le_bytes());
            self.buffer.extend_from_slice(&bg.to_le_bytes());
            self.buffer.extend_from_slice(&bb.to_le_bytes());
            self.buffer.extend_from_slice(&ba.to_le_bytes());

            let spec_color = if let Some(spec_color) = v.spec_color {
                spec_color
            } else {
                [1.0, 1.0, 1.0, 0.0]
            };

            let sr = spec_color[0];
            let sg = spec_color[1];
            let sb = spec_color[2];
            let sa = spec_color[3];
            self.buffer.extend_from_slice(&sr.to_le_bytes());
            self.buffer.extend_from_slice(&sg.to_le_bytes());
            self.buffer.extend_from_slice(&sb.to_le_bytes());
            self.buffer.extend_from_slice(&sa.to_le_bytes());
        Ok(())
    }
    // 手动刷新缓冲区内容到文件
    pub fn flush(&mut self) -> io::Result<()> {
        if !self.buffer.is_empty() {
            self.file.write_all(&self.buffer)?;
            self.buffer.clear();
        }
        Ok(())
    }
}
// 实现Drop trait，确保在VertexWriter被销毁时自动刷新剩余数据
impl Drop for VertexWriter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

// 把顶点数据写出到文件
pub fn write_vertices_raw(vertices: &Vec<Vertex>, path: &str) -> std::io::Result<()> {
    println!("写入顶点{}个-->[{}]", vertices.len(), path);

    // 预分配缓冲区（假设每个Vertex约20字节，按实际大小调整）
    let mut buffer = Vec::with_capacity(vertices.len() * size_of::<Vertex>());

    // 将所有顶点数据写入缓冲区
    for v in vertices {
        buffer.extend_from_slice(&v.mesh_id.to_le_bytes());
        buffer.extend_from_slice(&v.x.to_le_bytes());
        buffer.extend_from_slice(&v.y.to_le_bytes());
        buffer.extend_from_slice(&v.z.to_le_bytes());

        let base_color = if let Some(base_color) = v.base_color {
            base_color
        } else {
            [1.0, 1.0, 1.0, 0.0]
        };

        let br = base_color[0];
        let bg = base_color[1];
        let bb = base_color[2];
        let ba = base_color[3];
        buffer.extend_from_slice(&br.to_le_bytes());
        buffer.extend_from_slice(&bg.to_le_bytes());
        buffer.extend_from_slice(&bb.to_le_bytes());
        buffer.extend_from_slice(&ba.to_le_bytes());

        let spec_color = if let Some(spec_color) = v.spec_color {
            spec_color
        } else {
            [1.0, 1.0, 1.0, 0.0]
        };

        let sr = spec_color[0];
        let sg = spec_color[1];
        let sb = spec_color[2];
        let sa = spec_color[3];
        buffer.extend_from_slice(&sr.to_le_bytes());
        buffer.extend_from_slice(&sg.to_le_bytes());
        buffer.extend_from_slice(&sb.to_le_bytes());
        buffer.extend_from_slice(&sa.to_le_bytes());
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
        remaining: vec![],
    })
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

            let base_color_r = f64::from_le_bytes(data[28..36].try_into().unwrap());
            let base_color_g = f64::from_le_bytes(data[36..44].try_into().unwrap());
            let base_color_b = f64::from_le_bytes(data[44..52].try_into().unwrap());
            let base_color_a = f64::from_le_bytes(data[52..60].try_into().unwrap());

            let spec_color_r = f64::from_le_bytes(data[60..68].try_into().unwrap());
            let spec_color_g = f64::from_le_bytes(data[68..76].try_into().unwrap());
            let spec_color_b = f64::from_le_bytes(data[76..84].try_into().unwrap());
            let spec_color_a = f64::from_le_bytes(data[84..92].try_into().unwrap());

            batch.push(Vertex {
                mesh_id,
                x,
                y,
                z,
                base_color: Some([base_color_r, base_color_g, base_color_b, base_color_a]),
                spec_color: Some([spec_color_r, spec_color_g, spec_color_b, spec_color_a]),
            });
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
