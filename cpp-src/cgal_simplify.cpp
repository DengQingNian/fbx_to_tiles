#include <iostream>
//bbox
#include <CGAL/Polygon_mesh_processing/bbox.h>
#include <iostream>
#include <CGAL/Simple_cartesian.h>
#include <CGAL/Surface_mesh.h>
#include <CGAL/Surface_mesh_simplification/edge_collapse.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Edge_count_stop_predicate.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/LindstromTurk_cost.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/LindstromTurk_placement.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Bounded_normal_change_filter.h>
#include <CGAL/Surface_mesh_simplification/Policies/Edge_collapse/Polyhedral_envelope_filter.h>
using namespace std;

namespace SMS = CGAL::Surface_mesh_simplification;
typedef CGAL::Simple_cartesian<double>                        Kernel;
typedef Kernel::Point_3                                       Point_3;
typedef CGAL::Surface_mesh<Point_3>                           Surface;
typedef SMS::LindstromTurk_cost<Surface>                      Cost;
typedef SMS::LindstromTurk_placement<Surface>                 Placement;
typedef SMS::Polyhedral_envelope_filter<Kernel,SMS::Bounded_normal_change_filter<> > Filter;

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
    std::cout << "Mesh info:\n";
    std::cout << "  Vertices: " << mesh.number_of_vertices() << "\n";
    std::cout << "  Edges: " << mesh.number_of_edges() << "\n";
    std::cout << "  Faces: " << mesh.number_of_faces() << "\n";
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
        SMS::Edge_count_stop_predicate<Surface> stop(1); // go as far as you can while in the envelope
        CGAL::Iso_cuboid_3<Kernel> bbox(CGAL::Polygon_mesh_processing::bbox(mesh));
        Point_3 cmin = (bbox.min)();
        Point_3 cmax = (bbox.max)();
        const double diag = CGAL::approximate_sqrt(CGAL::squared_distance(cmin, cmax));
        std::cout << "eps = " << 0.01*diag << std::endl;
        Placement placement;
        Filter filter(0.01*diag);
        SMS::edge_collapse(mesh, stop, CGAL::parameters::get_cost(Cost()).filter(filter).get_placement(placement));

        print_mesh_info(mesh);
    }
}
