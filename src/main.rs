use crate::graph::Graph;
use ndarray::array;

pub(crate) mod graph;
fn main() {
    let m = array![
        [0, 2, 2, 0, 1, 0, 3],
        [2, 0, 3, 3, 0, 0, 0],
        [2, 3, 0, 0, 0, 0, 0],
        [0, 3, 0, 0, 2, 0, 0],
        [1, 0, 0, 2, 0, 4, 0],
        [0, 0, 0, 0, 4, 0, 2],
        [3, 0, 0, 0, 0, 2, 0]
    ];
    let g = Graph::from(m);
    println!("kruskal {:?}", g.kruskal());
    println!("prim {:?}", g.prim(0));
    println!("boruvka {:?}", g.boruvka());
}
