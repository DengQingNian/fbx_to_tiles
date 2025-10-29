#include <iostream>
//bbox
#include <CGAL/Simple_cartesian.h>
#include <CGAL/Surface_mesh.h>
#include <CGAL/IO/read_xyz_points.h>
#include <CGAL/Surface_mesh_simplification/edge_collapse.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Count_ratio_stop_predicate.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Edge_count_stop_predicate.h>
using namespace std;

namespace SMS = CGAL::Surface_mesh_simplification;
typedef CGAL::Simple_cartesian<double>                        Kernel;
typedef Kernel::Point_3                                       Point_3;
typedef CGAL::Surface_mesh<Point_3>                           Surface;


void print_args(
    double* vertices, int num_vertices,
    int* triangles, int num_triangles,
    int target_triangles,
    double** out_vertices, int* out_num_vertices,
    int** out_triangles, int* out_num_triangles)
{
    cout << "Parameters:       " << endl;
    // cout << "vertices: " << vertices << " (address)" << endl;
    cout << "num_vertices:     " << num_vertices << "" << endl;
    // cout << "triangles: " << triangles << " (address)" << endl;
    cout << "num_triangles:    " << num_triangles << "" << endl;
    cout << "target_triangles: " << target_triangles << "" << endl;
    // cout << "out_vertices: " << out_vertices << " (address)" << endl;
    // cout << "out_num_vertices: " << out_num_vertices << " (address)" << endl;
    // cout << "out_triangles: " << out_triangles << " (address)" << endl;
    // cout << "out_num_triangles: " << out_num_triangles << " (address)" << endl;
};

void print_mesh_info(const Surface& mesh) 
{
    std::cout << "==================================" << std::endl;
    std::cout << "Mesh info: Vertices=" << mesh.number_of_vertices() << ", Edges=" << mesh.number_of_edges() << ", Faces=" << mesh.number_of_faces() << "\nVertices:\n";
    // for (const auto& v : mesh.vertices()) {
    //     const auto& p = mesh.point(v);
    //     std::cout << "  (" << p.x() << ", " << p.y() << ", " << p.z() << ")\n";
    // }
};

extern "C" {
    // 简化网格（输入：顶点数组、三角形数组、目标三角形数；输出：简化后顶点/三角形数组）
    void simplify_mesh(
        double* vertices, int num_vertices,
        int* triangles, int num_triangles,
        int target_triangles,
        double** out_vertices, int* out_num_vertices,
        int** out_triangles, int* out_num_triangles) 
    {
        // 打印参数
        print_args(
            vertices, num_vertices, 
            triangles, num_triangles, 
            target_triangles, 
            out_vertices, out_num_vertices, 
            out_triangles, out_num_triangles
        );
        

        Surface mesh;


        
        cout << "1edge:" << mesh.edges().size() << ", halfedge:" << mesh.halfedges().size() << endl;

        // 载入顶点
        for (int i = 0; i < num_vertices; ++i) {
            double x = vertices[3*i];
            double y = vertices[3*i + 1];
            double z = vertices[3*i + 2];
            mesh.add_vertex(CGAL::Point_3<Kernel>(x, y, z));
        }
        // 载入三角形
        std::vector<Surface::Vertex_index> vindices;
        for (auto v : mesh.vertices()) vindices.push_back(v);
        for (int i = 0; i < num_triangles; ++i) {
            int v0 = triangles[3*i];
            int v1 = triangles[3*i + 1];
            int v2 = triangles[3*i + 2];
            mesh.add_face(vindices[v0], vindices[v1], vindices[v2]);
        }

        if (!CGAL::is_closed(mesh)) {
            cout << "不是闭合的" << endl;
            // Surface simplified_mesh;
            // SMS::cluster_vertices(mesh, simplified_mesh, 0.01); // 0.01为聚类阈值
            // mesh = simplified_mesh;
        }

        cout << "2edge:" << mesh.edges().size() 
             << ", halfedge:" << mesh.halfedges().size() 
             << ", face:" << mesh.faces().size() 
             << endl;

        // if (!CGAL::is_triangle_mesh(mesh))
        // {
        //     std::cerr << "Input geometry is not triangulated." << std::endl;
        //     return ;
        // }

        // // double stop_ratio = 0.5;
        // // SMS::Count_ratio_stop_predicate<Surface> stop(stop_ratio);
        // // int r = SMS::edge_collapse(mesh, stop);
        // cout<< "mesh.is_valid:" << mesh.is_valid() << endl;
       
        // // // 停止边数
        int target_edges = target_triangles * 3 - 3;
        SMS::Edge_count_stop_predicate<Surface> stop(target_edges);
        int r = SMS::edge_collapse(mesh, stop);
        std::cout << "edge_collapse r = " << r << ", number_of_edges:" << mesh.number_of_edges() << std::endl;

        print_mesh_info(mesh);
    }
}
