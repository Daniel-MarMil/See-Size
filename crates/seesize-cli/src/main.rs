use seesize_core::AnalyzeDirectoryError;
use seesize_core::Node;
use seesize_core::analyze_directory_space;
use std::path::PathBuf;

fn print_error(err: &AnalyzeDirectoryError) {
    match err {
        AnalyzeDirectoryError::PermissionDenied => {
            eprintln!("Permission Denied: directory impossible to access")
        }
        AnalyzeDirectoryError::NotADirectory => {
            eprintln!("It's not a directory")
        }
        AnalyzeDirectoryError::NotFound => {
            eprintln!("Directory not found")
        }
        AnalyzeDirectoryError::InvalidInput => {
            eprintln!("Invalid input path")
        }
        AnalyzeDirectoryError::UnexpectedError(error) => eprintln!(
            "Unexpected error occurred: directory impossible to access. Error data: {}",
            error
        ),
    }
}

fn see_all_tree_node(tree_node: &[Node]) {
    for node in tree_node {
        println!("Name: {}", node.name.display());
        match node.parent {
            Some(parent) => println!("Parent: {}", parent),
            None => println!("I'm root"),
        };
        match &node.error {
            Some(err) => print_error(err),
            None => println!("No error"),
        };
    }
}

fn main() {
    let stdin = std::io::stdin();
    let mut line_readed = String::new();

    println!("Enter the path to open: ");
    stdin
        .read_line(&mut line_readed)
        .expect("Error to read the Path");

    let path: PathBuf = line_readed.trim().into();

    match analyze_directory_space(&path) {
        Ok(tree_node) => see_all_tree_node(tree_node.see_all_tree_node()),
        Err(err) => print_error(&err),
    }
}
