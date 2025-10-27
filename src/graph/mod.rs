use std::fs::File;
use std::io::prelude::*;

use crate::Node;

pub mod directed_graph;
pub mod undirected_graph;

pub trait Graph<N: Node + Clone, T: ToString> {
    fn new() -> Self;
    fn add_vertex(&mut self, vertex: &N) -> Result<(), String>;
    fn add_edges(&mut self, source: &N, target: Vec<(&N, T)>) -> Result<(), String>;
    fn get_vertices(&self) -> Vec<N>;
    fn get_adjacency(&self, source: &N, target: &N) -> Result<Option<T>, String>;
    fn print_adjacency_matrix(&self)
    where
        T: std::fmt::Display,
    {
        // Print header row
        print!(",");
        for node in self.get_vertices() {
            print!("{},", node.name());
        }
        println!();

        // Print each row
        for source in self.get_vertices() {
            print!("{},", source.name());
            for target in self.get_vertices() {
                match self.get_adjacency(&source, &target) {
                    Err(err_string) => print!("Error: {},", err_string),
                    Ok(adj) => match adj {
                        Some(adj_num) => print!("{},", adj_num),
                        None => print!("None,"),
                    },
                }
            }
            println!();
        }
    }
    fn write_adjacency_to_csv(&self) -> std::io::Result<()> {
        let mut file = File::create("adjecency_matrix.csv")?;
        for node in self.get_vertices() {
            file.write_all(b",")?;
            match file.write(node.name().as_bytes()) {
                Ok(_ok) => (),
                Err(err) => return Err(err),
            };
        }
        file.write_all(b"\n")?;

        for source in self.get_vertices() {
            match file.write(source.name().as_bytes()) {
                Ok(_ok) => (),
                Err(err) => return Err(err),
            };
            for target in self.get_vertices() {
                file.write_all(b",")?;
                match self.get_adjacency(&source, &target) {
                    Err(err_string) => {
                        return Err(std::io::Error::new(std::io::ErrorKind::Other, err_string))
                    }
                    Ok(adj) => match adj {
                        Some(adj_num) => {
                            file.write_all(adj_num.to_string().as_bytes())?;
                        }
                        None => {
                            file.write_all(b"None")?;
                        }
                    },
                }
            }
            file.write_all(b"\n")?;
        }

        Ok(())
    }
}
