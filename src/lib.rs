#![allow(dead_code)]

pub mod graph;
pub use crate::graph::directed_graph::DirectedGraph;
pub use crate::graph::undirected_graph::UndirectedGraph;
pub use crate::graph::Graph;

mod node;
pub use crate::node::Node;

#[cfg(test)]
mod hash_map {
    // use super::*;

    #[test]
    fn one_found() {
        assert_eq!(1, 1);
    }
}
