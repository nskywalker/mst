use ndarray::{Array2};
use core::borrow;
use std::{cell::RefCell, cmp::{max, min, Ordering}, collections::LinkedList, i32, string::ParseError};

#[derive(Debug)]
pub struct Edge {
    pub v1: i32,
    pub v2: i32,
    pub w: i32
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> Ordering {
        self.w.cmp(&other.w)
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.w.partial_cmp(&other.w)
    }
}

impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.w == other.w
    }
}

impl Eq for Edge {}


impl Edge {
    pub fn create(v1_: i32, v2_: i32, w_: i32) -> Self {
        Edge { v1: v1_, v2: v2_ , w: w_}
    }
}

pub struct Graph {
    matrix: Array2::<i32>,
    parent: RefCell<Vec<i32>>,
    edges : RefCell<LinkedList<Edge>>
}

#[derive(PartialEq, Debug)]
enum State {
    None,
    Seen,
}

impl Graph {
    pub fn from(matrix_: Array2::<i32>) -> Self {
        let cap = matrix_.dim().0;
        Graph {matrix: matrix_, parent: Vec::with_capacity(cap).into(), edges: RefCell::from(LinkedList::new())}
    }

    fn init_parents(&self) {
        let mut p = self.parent.borrow_mut();
        p.clear();
        for i in 0..p.capacity() {
            p.push(i as i32);
        }
    }

    fn get_parent(&self, v: i32) -> Option<i32> {
        if let Some(res) = self.parent.borrow().get(v as usize) {
            if *res == v {
                return Some(v);
            }
            return self.get_parent(*res);
        }
        None
    }

    pub fn kruskal(&self) -> LinkedList<Edge> {
        let mut sorted_edges = LinkedList::new();
        for (i, row) in self.matrix.rows().into_iter().enumerate() {
            for (j, weight) in row.iter().enumerate().skip(i + 1).filter(|&(_, w)|(*w != 0)) {
                sorted_edges.push_back(Edge::create(i as i32, j as i32, *weight));
            }
        }
        {
            let mut v: Vec<_> = sorted_edges.into_iter().collect();
            v.sort();
            sorted_edges = v.into_iter().collect();
        }
        let mut res = LinkedList::new();
        self.init_parents();
        for edge in sorted_edges {
            if let Some(beg) = self.get_parent(edge.v1) {
                if let Some(end) = self.get_parent(edge.v2) {
                    if beg != end {
                        self.parent.borrow_mut()[end as usize] = beg;
                        res.push_back(Edge::create(edge.v1 + 1, edge.v2 + 1, edge.w));
                    }
                }
            }
        }
        res
    }

    pub fn prim(&self, beg: i32) -> LinkedList<Edge> {
        let mut result = LinkedList::new();
        let mut vertex = Vec::with_capacity(self.matrix.dim().0);
        for _ in 0..vertex.capacity() {
            vertex.push(State::None);
        }
        vertex[beg as usize] = State::Seen;
        let ref_vertex = RefCell::from(vertex);

        for _ in 0..self.matrix.dim().0 {
            let mut edge: Option<Edge> = None;
            let mut min_w = i32::MAX;
            let seen_rows = self.matrix.rows().into_iter().enumerate()
                        .filter(|&(i, _)|{ref_vertex.borrow()[i] == State::Seen});
            for (i, rowi) in seen_rows {
                let rowj = rowi.iter().enumerate()
                    .filter(|&(j, _)|{ref_vertex.borrow()[j] != State::Seen})
                    .filter(|&(_, x)|{*x != 0}).min_by_key(|&(_, x)|{x});
                if let Some((j, w)) = rowj {
                    let is_less = match edge {
                        None => true,
                        Some(ref e) => *w < e.w
                    };
                    if is_less {
                        let v1_ = i as i32;
                        let v2_ = j as i32;
                        let w_ = *w;
                        edge = Some(Edge::create(v1_, v2_, w_))
                    }
                }
                
            }
            if let Some(e) = edge {
                ref_vertex.borrow_mut()[e.v2 as usize] = State::Seen;
                result.push_back(Edge::create(e.v1 + 1, e.v2 + 1, e.w));
            }
        }
        result
    }

    fn add_adges(&self, i: i32, j: i32, w: i32) {
        if i != j {
            let beg = min(i, j);
            let end = max(i, j);
            let beg_parent = self.get_parent(beg);
            if beg_parent.is_none() {
                return;
            }
            let end_parent = self.get_parent(end);
            if end_parent.is_none() {
                return;
            }
            if beg_parent.unwrap() != end_parent.unwrap() {
                self.edges.borrow_mut().push_back(Edge::create(beg, end, w));
                if let Some(end_) = self.get_parent(end) {
                    if end == end_ {
                        self.parent.borrow_mut()[end as usize] = self.get_parent(beg).unwrap();
                    }
                }
                if let Some(beg_) = self.get_parent(beg) {
                    if beg == beg_ {
                        self.parent.borrow_mut()[beg as usize] = self.get_parent(end).unwrap();
                    }
                }
            }
        }
    }

    pub fn boruvka(&self) -> LinkedList<Edge> {
        self.init_parents();
        self.edges.borrow_mut().clear();
        for (i, row) in self.matrix.rows().into_iter().enumerate() {
            let min = row.iter().enumerate()
                    .filter(|&(_, x)|{*x != 0})
                    .min_by_key(|&(_, x)|{x});
            if let Some((j, w)) = min {
                self.add_adges(i as i32, j as i32, *w);
            }
        }
        for _ in 0..self.matrix.dim().0 - 1 {
            let mut edge: Option<Edge> = None;
            for i in 0..self.matrix.dim().0 - 1 {
                let rowi = self.matrix.row(i);
                let min = rowi.iter().enumerate().skip(i + 1)
                            .filter(|&(j, _)|{self.get_parent(i as i32).unwrap() != self.get_parent(j as i32).unwrap()})
                            .filter(|&(_, x)|{*x != 0}).min_by_key(|&(_, x)|{x});
                if let Some((j, w)) = min {
                    let is_less = match edge {
                        None => true,
                        Some(ref e) => *w < e.w
                    };
                    if is_less {
                        let v1 = i as i32;
                        let v2 = j as i32;
                        edge = Some(Edge::create(v1, v2, *w))
                    }
                }
            }
            if let Some(e) = edge {
                self.add_adges(e.v1, e.v2, e.w);
            }
        }
        let mut edges = LinkedList::new();
        for e in self.edges.borrow().iter() {
            edges.push_back(Edge::create(e.v1 + 1, e.v2 + 1, e.w));
        }
        edges
    }
}