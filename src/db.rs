use std::fs::File;
use std::io::{BufReader, Error, Read, Seek, SeekFrom, Write};
use rusqlite::{Connection, params};

#[derive(Debug)]
pub struct Vertex {
    pub id: i64,
    pub mesh_id: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
pub fn init_db(conn: &Connection) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS vertices (
            id INTEGER PRIMARY KEY,
            mesh_id INTEGER NOT NULL,
            x REAL NOT NULL,
            y REAL NOT NULL,
            z REAL NOT NULL
        )",
        [],
    )?;
    Ok(0)
}
pub fn insert_vertex(
    conn: &Connection,
    mesh_id: u32,
    x: f64,
    y: f64,
    z: f64,
) -> Result<i64, rusqlite::Error> {
    conn.execute(
        "INSERT INTO vertices (mesh_id, x, y, z) VALUES (?1, ?2, ?3, ?4)",
        params![mesh_id, x, y, z],
    )?;
    Ok(conn.last_insert_rowid())
}


pub fn insert_vertices_batch(
    conn: &mut Connection,
    vertices: &[Vertex],
) -> Result<Vec<i64>, rusqlite::Error> {
    let mut tx = conn.transaction()?;
    let mut row_ids = Vec::with_capacity(vertices.len());

    {
        let mut stmt = tx.prepare("INSERT INTO vertices (mesh_id, x, y, z) VALUES (?1, ?2, ?3, ?4)")?;
        for v in vertices {
            stmt.execute(params![v.mesh_id, v.x, v.y, v.z])?;
            row_ids.push(tx.last_insert_rowid());
        }
    }

    tx.commit()?;
    Ok(row_ids)
}

pub fn select_vertices(
    conn: &Connection,
    skip: usize,
    limit: usize,
) -> Result<Vec<Vertex>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT id, mesh_id, x, y, z FROM vertices LIMIT ?1 OFFSET ?2")?;
    let rows = stmt.query_map(params![limit, skip], |row| {
        Ok(Vertex {
            id: row.get(0)?,
            mesh_id: row.get(1)?,
            x: row.get(2)?,
            y: row.get(3)?,
            z: row.get(4)?,
        })
    })?;
    let mut vertices = Vec::new();
    for row in rows {
        vertices.push(row?);
    }
    Ok(vertices)
}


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


pub fn read_vertices(
    path: &str,
    skip: usize,
    limit: usize,
) -> std::io::Result<Vec<Vertex>> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let vertex_size = std::mem::size_of::<u32>() + 3 * std::mem::size_of::<f64>();
    let offset = skip * vertex_size;
    reader.seek(SeekFrom::Start(offset as u64))?;
    let mut buffer = vec![0u8; limit * vertex_size];
    let bytes_read = reader.read(&mut buffer)?;
    let count = bytes_read / vertex_size;
    let mut vertices: Vec<Vertex> = Vec::with_capacity(count);
    for i in 0..count {
        let start = i * vertex_size;
        let mesh_id = u32::from_le_bytes([buffer[start], buffer[start+1], buffer[start+2], buffer[start+3]]);
        let x = f64::from_le_bytes(buffer[start+4..start+12].try_into().unwrap());
        let y = f64::from_le_bytes(buffer[start+12..start+20].try_into().unwrap());
        let z = f64::from_le_bytes(buffer[start+20..start+28].try_into().unwrap());
        vertices.push(Vertex{
            id: (i + 1) as i64,
            mesh_id,
            x,
            y,
            z,
        });
    }
    Ok(vertices)
}

const VERTEX_SIZE: usize = std::mem::size_of::<u32>() + 3 * std::mem::size_of::<f64>(); // 4+24=28 bytes
pub fn read_vertices_batched(path: &str, limit_size: usize) -> Result<impl Iterator<Item = Result<Vec<Vertex>, Error>>, Error> {
    Ok(BatchReader {
        file: File::open(path)?,
        buf: Vec::new(),
        limit: limit_size,
    })
}
struct BatchReader {
    file: File,
    buf: Vec<u8>,
    limit: usize,
}
impl Iterator for BatchReader {
    type Item = Result<Vec<Vertex>, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        let mut batch = Vec::new();
        let max_vertices = (self.limit / VERTEX_SIZE).min(usize::MAX); // 最大顶点数（字节限制）
        let max_batched = (max_vertices / 3) * 3; // 确保3的倍数（三角形面）
        while batch.len() < max_batched {
            // println!("batch len: {}", batch.len());
            // 从缓冲区读取完整顶点
            while self.buf.len() >= VERTEX_SIZE && batch.len() < max_batched {
                let data = self.buf.drain(..VERTEX_SIZE).collect::<Vec<_>>();
                let mesh_id = u32::from_le_bytes(data[0..4].try_into().unwrap());
                let x = f64::from_le_bytes(data[4..12].try_into().unwrap());
                let y = f64::from_le_bytes(data[12..20].try_into().unwrap());
                let z = f64::from_le_bytes(data[20..28].try_into().unwrap());
                // println!("mesh_id: {}, x: {}, y: {}, z: {}", mesh_id, x, y, z);
                batch.push(Vertex { id: 0, mesh_id, x, y, z });
            }
            // 若已达到目标数量，返回批次
            if batch.len() == max_batched {
                return Some(Ok(batch));
            }
            // 填充缓冲区（按需读取）
            let remaining_vertices = max_batched - batch.len();
            let need = remaining_vertices * VERTEX_SIZE - self.buf.len();
            if need <= 0 {
                break;
            }
            let mut chunk = vec![0; need];
            match self.file.read(&mut chunk) {
                Ok(0) => { // 文件结束
                    if !batch.is_empty() && batch.len() % 3 == 0 {
                        return Some(Ok(batch));
                    }
                    // 丢弃不完整三角形（不足3个顶点）
                    while batch.len() % 3 != 0 {
                        batch.pop();
                    }
                    return if batch.is_empty() { None } else { Some(Ok(batch)) };
                }
                Ok(n) => self.buf.extend_from_slice(&chunk[..n]),
                Err(e) => return Some(Err(e)),
            }
        }
        // 确保最后返回3的倍数
        if batch.len() % 3 == 0 && !batch.is_empty() {
            Some(Ok(batch))
        } else {
            None
        }
    }
}