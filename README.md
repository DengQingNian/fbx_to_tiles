# fbx_to_tiles

A tool to convert FBX models to 3D Tiles format.

## Features
- Converts FBX geometry and textures to 3D Tiles (glTF-based)
- Efficient processing for files under 1GB

## Dependencies
- bytemuck
- gltf
- serde_json
- ufbx

## Usage
```bash
fbx_to_tiles <input.fbx> <output_directory>
```

## Notes
- Intermediate file `vertex-raw.db` may grow large during conversion (TODO)
- Processing time depends on mesh complexity and texture sizes
- Output follows 3D Tiles 1.0 specification

---

# fbx_to_tiles

FBX 模型转换为 3D Tiles 格式的工具。

## 特性
- 将 FBX 几何数据和纹理转换为 3D Tiles (基于 glTF)
- 高效处理 1GB 以下文件

## 依赖库
- bytemuck
- gltf
- serde_json
- ufbx

## 使用方法
```bash
fbx_to_tiles <输入文件.fbx> <输出目录>
```

## 注意事项
- 转换过程中中间文件 `vertex-raw.db` 体积可能较大（TODO）
- 处理时间取决于网格复杂度和纹理尺寸
- 输出遵循 3D Tiles 1.0 规范