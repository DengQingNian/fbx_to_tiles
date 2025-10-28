#include <cstddef> // 添加此行声明size_t
#include <CGAL/Exact_predicates_inexact_constructions_kernel.h>
#include <CGAL/Surface_mesh.h>
#include <CGAL/Surface_mesh_simplification/edge_collapse.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Count_stop_predicate.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Edge_length_cost.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Constrained_placement.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/LindstromTurk_placement.h>

typedef CGAL::Exact_predicates_inexact_constructions_kernel Kernel;
typedef Kernel::Point_3 Point;
typedef CGAL::Surface_mesh<Point> Mesh;
typedef Mesh::Vertex_index Vertex_index;
typedef Mesh::Edge_index Edge_index;
// 可选：添加角度约束
// 使用Lindstrom-Turk放置策略保持几何特征
using Placement = CGAL::Surface_mesh_simplification::LindstromTurk_placement<Mesh>;
using ConstrainedPlacement = CGAL::Surface_mesh_simplification::Constrained_placement<Placement>;



extern "C" {
    // 简化网格（输入：顶点数组、三角形数组、目标三角形数；输出：简化后顶点/三角形数组）
    void simplify_mesh(
        double* vertices, int num_vertices,
        int* triangles, int num_triangles,
        int target_triangles,
        double** out_vertices, int* out_num_vertices,
        int** out_triangles, int* out_num_triangles
    ) {
        Mesh mesh;
        // 填充网格数据
        std::vector<Vertex_index> vids;
        for (int i = 0; i < num_vertices; ++i) {
            vids.push_back(mesh.add_vertex(Point(
                vertices[3*i], vertices[3*i+1], vertices[3*i+2]
            )));
        }
        for (int i = 0; i < num_triangles; ++i) {
            mesh.add_face(vids[triangles[3*i]], vids[triangles[3*i+1]], vids[triangles[3*i+2]]);
        }

        // 执行简化
        CGAL::Surface_mesh_simplification::Count_stop_predicate<Mesh> stop(target_triangles);
        CGAL::Surface_mesh_simplification::edge_collapse(
            mesh, stop,
            CGAL::parameters::get_cost(CGAL::Surface_mesh_simplification::Edge_length_cost<Mesh>())
                .get_placement(ConstrainedPlacement(Placement()))
        );

        // 输出结果
        *out_num_vertices = mesh.number_of_vertices();
        *out_vertices = new double[3 * *out_num_vertices];
        int vi = 0;
        for (auto v : mesh.vertices()) {
            auto p = mesh.point(v);
            (*out_vertices)[3*vi] = p.x();
            (*out_vertices)[3*vi+1] = p.y();
            (*out_vertices)[3*vi+2] = p.z();
            vi++;
        }

        // 修正三角形顶点索引输出代码
        *out_num_triangles = mesh.number_of_faces();
        *out_triangles = new int[3 * *out_num_triangles];
        int ti = 0;
        // 创建顶点ID到索引的映射表
        std::unordered_map<Vertex_index, int> vindex;
        int vid = 0;
        for (auto v : mesh.vertices()) {
            vindex[v] = vid++;
        }
        // 使用映射表输出三角形顶点索引
        for (auto f : mesh.faces()) {
            auto h = mesh.halfedge(f);
            (*out_triangles)[3*ti] = vindex[mesh.target(h)];
            h = mesh.next(h);
            (*out_triangles)[3*ti+1] = vindex[mesh.target(h)];
            h = mesh.next(h);
            (*out_triangles)[3*ti+2] = vindex[mesh.target(h)];
            ti++;
        }
    }
}
