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
        let mut remaining = self.limit;
        loop {
            // 从缓冲区读取完整顶点
            while self.buf.len() >= VERTEX_SIZE {
                let data = self.buf.drain(..VERTEX_SIZE).collect::<Vec<_>>();
                let mesh_id = u32::from_le_bytes(data[0..4].try_into().unwrap());
                let x = f64::from_le_bytes(data[4..12].try_into().unwrap());
                let y = f64::from_le_bytes(data[12..20].try_into().unwrap());
                let z = f64::from_le_bytes(data[20..28].try_into().unwrap());

                batch.push(Vertex { id: 0, mesh_id, x, y, z });
                remaining = remaining.saturating_sub(VERTEX_SIZE);
                if remaining < VERTEX_SIZE {
                    return Some(Ok(batch));
                }
            }
            // 填充缓冲区
            let need = VERTEX_SIZE.saturating_sub(self.buf.len());
            let read_size = need.min(remaining);
            if read_size == 0 {
                if !batch.is_empty() {
                    return Some(Ok(batch));
                }
                break;
            }
            let mut chunk = vec![0; read_size];
            match self.file.read(&mut chunk) {
                Ok(0) => { // 文件结束
                    if !batch.is_empty() {
                        return Some(Ok(batch));
                    }
                    return None;
                }
                Ok(n) => {
                    self.buf.extend_from_slice(&chunk[..n]);
                    remaining -= n;
                }
                Err(e) => return Some(Err(e)),
            }
        }
        None
    }
}