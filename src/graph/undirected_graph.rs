#![allow(dead_code, unused_imports)]
use crate::{Graph, Node};

// // A graph keeps track of nodes and their adjacencies
pub struct UndirectedGraph<N: Node + Clone, T>
where
    T: PartialEq + Clone, // It sould be able to be signed, unsigned, and a float
{
    vertices: Vec<N>,                // vertices
    adj_matrix: Vec<Vec<Option<T>>>, // None for no egdes, Some() for a value
}

impl<
        N: Node + std::clone::Clone,
        T: std::cmp::PartialEq + std::clone::Clone + std::fmt::Display,
    > Graph<N, T> for UndirectedGraph<N, T>
{
    fn new() -> Self {
        Self {
            vertices: Vec::new(),
            adj_matrix: Vec::new(),
        }
    }

    fn add_vertex(&mut self, vertex: &N) -> Result<(), String> {
        // A node can only be added ones
        let vertex_index = self
            .vertices
            .iter()
            .position(|v| v.get_id() == vertex.get_id());

        match vertex_index {
            Some(index) => {
                return Err(format!(
                    "Vertex: ({}) is already in the graph at pos: {}",
                    vertex.get_id(),
                    index
                ))
            }
            None => {
                self.vertices.push(vertex.clone());

                // Add a new column (None) to each existing row
                for row in &mut self.adj_matrix {
                    row.push(None); // ← New edges default to None
                }

                // Add a new row for the new vertex (all None)
                self.adj_matrix.push(vec![None; self.vertices.len()]); // ← All None

                return Ok(());
            }
        }
    }

    fn add_edges(&mut self, source: &N, target: Vec<(&N, T)>) -> Result<(), String> {
        let source_index = self
            .vertices
            .iter()
            .position(|v| v.get_id() == source.get_id());

        let source_idx = match source_index {
            Some(idx) => idx,
            None => {
                return Err(format!(
                    "Source vertex: ({}) is not in the graph",
                    source.get_id()
                ))
            }
        };

        // 2. test to see if the targets are in the graph
        // 3. if some of the targets are not in the graph
        //    find out which and print the uuids in an error
        //    Err("The follow targets where not in the graph: {}")
        let mut missing_targets = Vec::new();
        let mut target_indices = Vec::new();

        for (target_node, _weight) in &target {
            match self
                .vertices
                .iter()
                .position(|v| v.get_id() == target_node.get_id())
            {
                Some(idx) => target_indices.push(idx),
                None => missing_targets.push(target_node.get_id()),
            }
        }

        if !missing_targets.is_empty() {
            let missing_uuids: Vec<String> = missing_targets
                .iter()
                .map(|uuid| uuid.to_string())
                .collect();
            return Err(format!(
                "The following targets were not in the graph: {}",
                missing_uuids.join(", ")
            ));
        }

        // 4. the nodes have an index form 0. This should be used in the adj_matrix
        for (i, target_idx) in target_indices.iter().enumerate() {
            self.adj_matrix[source_idx][*target_idx] = Some(target[i].1.clone());
            self.adj_matrix[*target_idx][source_idx] = Some(target[i].1.clone());
        }

        Ok(())
    }

    fn get_vertices(&self) -> Vec<N> {
        self.vertices.clone()
    }

    fn get_adjacency(&self, source: &N, target: &N) -> Result<Option<T>, String> {
        let source_index = self
            .vertices
            .iter()
            .position(|node| node.get_id() == source.get_id());

        let source_idx = match source_index {
            Some(idx) => idx,
            None => {
                return Err(format!(
                    "U targetertex: ({}) is not in the graph",
                    source.get_id()
                ))
            }
        };

        let target_index = self
            .vertices
            .iter()
            .position(|node| node.get_id() == target.get_id());

        let target_idx = match target_index {
            Some(idx) => idx,
            None => {
                return Err(format!(
                    "TARGET vertex: ({}) is not in the graph",
                    target.get_id()
                ))
            }
        };

        Ok(self.adj_matrix[source_idx][target_idx].clone())
    }
}

#[cfg(test)]
mod hash_map {
    use super::*;
    use uuid::Uuid;

    #[derive(Clone)]
    struct TestNode {
        id: Uuid,
    }

    impl TestNode {
        fn new() -> Self {
            Self { id: Uuid::new_v4() }
        }
    }

    impl Node for TestNode {
        fn get_id(&self) -> Uuid {
            self.id
        }
    }

    #[test]
    fn add_vertex() {
        let a = TestNode::new();
        let mut graph: UndirectedGraph<TestNode, u8> = UndirectedGraph::new();
        let result = graph.add_vertex(&a);

        assert!(result.is_ok());
    }

    #[test]
    fn add_same_vertex_twise() {
        let a = TestNode::new();
        let b = TestNode { id: a.get_id() };
        let mut graph: UndirectedGraph<TestNode, u8> = UndirectedGraph::new();
        let _ = graph.add_vertex(&a);
        let result = graph.add_vertex(&b);

        assert!(result.is_err());
    }

    // test for all None adj matrix when add new vertex
    #[test]
    fn add_vertex_add_none_to_adj_matrix() {
        let mut graph: UndirectedGraph<TestNode, u8> = UndirectedGraph::new();
        // test if empty
        assert_eq!(graph.adj_matrix.len(), 0);

        let a = TestNode::new();
        let _ = graph.add_vertex(&a);
        assert_eq!(graph.adj_matrix.len(), 1);
        assert_eq!(graph.adj_matrix[0].len(), 1);
        assert_eq!(graph.adj_matrix[0][0], None);

        let b = TestNode::new();
        let _ = graph.add_vertex(&b);
        assert_eq!(graph.adj_matrix.len(), 2);
        assert_eq!(graph.adj_matrix[0].len(), 2);
        assert_eq!(graph.adj_matrix[1].len(), 2);
        // All should be None
        assert_eq!(graph.adj_matrix[0][0], None);
        assert_eq!(graph.adj_matrix[0][1], None);
        assert_eq!(graph.adj_matrix[1][0], None);
        assert_eq!(graph.adj_matrix[1][1], None);

        // Add third vertex - should create 3×3 matrix
        let c = TestNode::new();
        let _ = graph.add_vertex(&c);
        assert_eq!(graph.adj_matrix.len(), 3);
        assert_eq!(graph.adj_matrix[0].len(), 3);
        assert_eq!(graph.adj_matrix[1].len(), 3);
        assert_eq!(graph.adj_matrix[2].len(), 3);
        // All 9 entries should still be None
        for row in &graph.adj_matrix {
            for cell in row {
                assert_eq!(*cell, None);
            }
        }
    }

    #[test]
    fn add_edge_one_target() {
        let mut graph: UndirectedGraph<TestNode, u8> = UndirectedGraph::new();
        let a = TestNode::new();
        let _ = graph.add_vertex(&a);
        let b = TestNode::new();
        let _ = graph.add_vertex(&b);

        let result = graph.add_edges(&a, vec![(&b, 3)]);

        assert!(result.is_ok());
        assert_eq!(graph.adj_matrix[0][0], None);
        assert_eq!(graph.adj_matrix[0][1], Some(3));
        assert_eq!(graph.adj_matrix[1][0], Some(3));
        assert_eq!(graph.adj_matrix[1][1], None);
    }

    #[test]
    fn add_edge_multi_target() {
        let mut graph: UndirectedGraph<TestNode, u8> = UndirectedGraph::new();
        let a = TestNode::new();
        let _ = graph.add_vertex(&a);
        let b = TestNode::new();
        let _ = graph.add_vertex(&b);
        let c = TestNode::new();
        let _ = graph.add_vertex(&c);
        let d = TestNode::new();
        let _ = graph.add_vertex(&d);

        let result = graph.add_edges(&a, vec![(&b, 3), (&c, 2), (&d, 4)]);

        assert!(result.is_ok());

        assert_eq!(graph.adj_matrix[0][0], None);
        assert_eq!(graph.adj_matrix[0][1], Some(3));
        assert_eq!(graph.adj_matrix[0][2], Some(2));
        assert_eq!(graph.adj_matrix[0][3], Some(4));

        assert_eq!(graph.adj_matrix[1][0], Some(3));
        assert_eq!(graph.adj_matrix[1][1], None);
        assert_eq!(graph.adj_matrix[1][2], None);
        assert_eq!(graph.adj_matrix[1][3], None);

        assert_eq!(graph.adj_matrix[2][0], Some(2));
        assert_eq!(graph.adj_matrix[2][1], None);
        assert_eq!(graph.adj_matrix[2][2], None);
        assert_eq!(graph.adj_matrix[2][3], None);

        assert_eq!(graph.adj_matrix[3][0], Some(4));
        assert_eq!(graph.adj_matrix[3][1], None);
        assert_eq!(graph.adj_matrix[3][2], None);
        assert_eq!(graph.adj_matrix[3][3], None);
    }

    // test for source not found
    #[test]
    fn add_edge_src_not_found() {
        let mut graph: UndirectedGraph<TestNode, u8> = UndirectedGraph::new();
        let a = TestNode::new();
        let b = TestNode::new();
        let _ = graph.add_vertex(&b);

        let result = graph.add_edges(&a, vec![(&b, 3)]);

        assert!(result.is_err());
    }

    // test for targets not found
    #[test]
    fn add_edge_target_not_found() {
        let mut graph: UndirectedGraph<TestNode, u8> = UndirectedGraph::new();
        let a = TestNode::new();
        let _ = graph.add_vertex(&a);
        let b = TestNode::new();

        let result = graph.add_edges(&a, vec![(&b, 3)]);

        assert_eq!(
            result.unwrap_err(),
            format!(
                "The following targets were not in the graph: {}",
                b.get_id(),
            )
        );
    }

    // test for targets not found
    #[test]
    fn add_multi_edge_target_not_found() {
        let mut graph = UndirectedGraph::new();
        let a = TestNode::new();
        let _ = graph.add_vertex(&a);
        let b = TestNode::new();
        let c = TestNode::new();
        let _ = graph.add_vertex(&c);
        let d = TestNode::new();

        let result = graph.add_edges(&a, vec![(&b, 3), (&c, 2), (&d, 4)]);

        assert_eq!(
            result.unwrap_err(),
            format!(
                "The following targets were not in the graph: {}, {}",
                b.get_id(),
                d.get_id()
            )
        );
    }
}
