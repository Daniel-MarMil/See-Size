use std::{
    ffi::OsString,
    fs::ReadDir,
    io::{Error, ErrorKind},
    path::{Path, PathBuf, absolute},
};

#[derive(Debug)]
pub enum AnalyzeDirectoryError {
    PermissionDenied,
    NotADirectory,
    NotFound,
    InvalidInput,
    UnexpectedError(Error),
}

#[derive(Debug)]
pub enum NodePathError {
    OutOfRange,
}

#[derive(Debug)]
pub struct Node {
    pub name: OsString,
    pub parent: Option<usize>,
    pub sons: Option<(usize, u64)>,
    pub error: Option<AnalyzeDirectoryError>,
}

fn calculate_error(err: Error) -> AnalyzeDirectoryError {
    match err.kind() {
        ErrorKind::PermissionDenied => AnalyzeDirectoryError::PermissionDenied,
        ErrorKind::NotADirectory => AnalyzeDirectoryError::NotADirectory,
        ErrorKind::NotFound => AnalyzeDirectoryError::NotFound,
        ErrorKind::InvalidInput => AnalyzeDirectoryError::InvalidInput,
        _ => AnalyzeDirectoryError::UnexpectedError(err),
    }
}

#[derive(Debug)]
pub struct TreeNodeFiles {
    tree_nodes: Vec<Node>,
}

impl TreeNodeFiles {
    pub fn see_all_tree_node(&self) -> &[Node] {
        &self.tree_nodes
    }

    fn node_path_create(&self, position: usize) -> PathBuf {
        let mut node_path: PathBuf = PathBuf::new();
        let mut current_position = Some(position);
        let mut list_position: Vec<usize> = Vec::new();

        while let Some(position_tree) = current_position {
            list_position.push(position_tree);
            current_position = self.tree_nodes[position_tree].parent;
        }

        while let Some(position_tree) = list_position.pop() {
            node_path.push(&self.tree_nodes[position_tree].name);
        }

        node_path
    }

    pub fn node_path(&self, position: usize) -> Result<PathBuf, NodePathError> {
        match self.tree_nodes.get(position) {
            None => Err(NodePathError::OutOfRange),
            Some(_) => Ok(self.node_path_create(position)),
        }
    }
}

fn set_error_in_node(tree_node: &mut [Node], position: usize, err: Error) {
    let node: &mut Node = &mut tree_node[position];
    node.error = Some(calculate_error(err));
}

fn add_nodes(auxiliar_tree_node: &mut Vec<Node>, tree_node: &mut Vec<Node>) -> usize {
    let position = tree_node.len();
    tree_node.append(auxiliar_tree_node);
    position
}

fn add_list_dir(
    auxiliar_tree_node: &mut Vec<(PathBuf, usize)>,
    list_dir: &mut Vec<(PathBuf, usize)>,
) {
    list_dir.append(auxiliar_tree_node);
}

fn create_node(
    name: OsString,
    parent: Option<usize>,
    error: Option<AnalyzeDirectoryError>,
    sons: Option<(usize, u64)>,
) -> Node {
    Node {
        name: (name),
        parent: (parent),
        sons: (sons),
        error: (error),
    }
}

fn create_child_nodes(
    dir: ReadDir,
    tree_node: &mut Vec<Node>,
    list_dir: &mut Vec<(PathBuf, usize)>,
    position_dir: usize,
) {
    let mut auxiliar_tree_node: Vec<Node> = Vec::new();
    let mut auxiliar_list_dir: Vec<(PathBuf, usize)> = Vec::new();
    for entry in dir {
        match entry {
            Ok(dir_entry) => {
                let mut node = create_node(dir_entry.file_name(), Some(position_dir), None, None);
                match dir_entry.file_type() {
                    Ok(file_type) => {
                        if file_type.is_dir() {
                            auxiliar_list_dir.push((dir_entry.path(), auxiliar_tree_node.len()));
                        }
                    }
                    Err(err) => node.error = Some(calculate_error(err)),
                }
                auxiliar_tree_node.push(node);
            }
            Err(err) => set_error_in_node(tree_node, position_dir, err),
        }
    }

    if !auxiliar_tree_node.is_empty() {
        let sons = auxiliar_tree_node.len() as u64;
        let position = add_nodes(&mut auxiliar_tree_node, tree_node);

        let node_parent: &mut Node = &mut tree_node[position_dir];
        node_parent.sons = Some((position, sons));

        if !auxiliar_list_dir.is_empty() {
            for dir_element in &mut auxiliar_list_dir {
                dir_element.1 += position;
            }

            add_list_dir(&mut auxiliar_list_dir, list_dir);
        }
    }
}

fn init_create_tree_node(dir: ReadDir, initpath: &OsString) -> Vec<Node> {
    let mut tree_node: Vec<Node> = Vec::new();
    let mut vec_auxiliar: Vec<Node> = Vec::new();
    vec_auxiliar.push(create_node(initpath.clone(), None, None, None));
    let position = add_nodes(&mut vec_auxiliar, &mut tree_node);
    generate_tree_node(dir, &mut tree_node, position);
    tree_node
}

fn create_sub_node(
    dir: (PathBuf, usize),
    tree_node: &mut Vec<Node>,
    list_dir: &mut Vec<(PathBuf, usize)>,
) {
    let path = dir.0;
    let position_dir = dir.1;
    match std::fs::read_dir(&path) {
        Ok(dir_read) => create_child_nodes(dir_read, tree_node, list_dir, position_dir),
        Err(err) => set_error_in_node(tree_node, position_dir, err),
    }
}

fn generate_tree_node(dir: ReadDir, tree_node: &mut Vec<Node>, position_dir: usize) {
    let mut list_dir: Vec<(PathBuf, usize)> = Vec::new();
    create_child_nodes(dir, tree_node, &mut list_dir, position_dir);

    while let Some(dir) = list_dir.pop() {
        create_sub_node(dir, tree_node, &mut list_dir);
    }
}

pub fn analyze_directory_space(path: &Path) -> Result<TreeNodeFiles, AnalyzeDirectoryError> {
    match absolute(path) {
        Ok(absolute_path) => match std::fs::read_dir(&absolute_path) {
            Ok(dir) => Ok(TreeNodeFiles {
                tree_nodes: init_create_tree_node(dir, &absolute_path.into_os_string()),
            }),
            Err(err) => Err(calculate_error(err)),
        },
        Err(err) => Err(calculate_error(err)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self};
    use tempfile::*;

    use super::*;

    #[cfg(windows)]
    #[test]
    fn permission_denied() {
        assert!(matches!(
            analyze_directory_space(Path::new(r"C:\System Volume Information")),
            Err(AnalyzeDirectoryError::PermissionDenied)
        ))
    }

    #[cfg(windows)]
    #[test]
    fn not_adirectory() {
        assert!(matches!(
            analyze_directory_space(Path::new(r"C:\Windows\notepad.exe")),
            Err(AnalyzeDirectoryError::NotADirectory)
        ))
    }

    #[cfg(windows)]
    #[test]
    fn not_found() {
        assert!(matches!(
            analyze_directory_space(Path::new(r"C:\no-existe")),
            Err(AnalyzeDirectoryError::NotFound)
        ))
    }

    #[test]
    fn path_empty() {
        assert!(matches!(
            analyze_directory_space(Path::new(r"")),
            Err(AnalyzeDirectoryError::InvalidInput)
        ))
    }

    #[test]
    fn empty_dir() {
        let mut temporal_dir_compare: Vec<(OsString, Option<usize>)> = Vec::new();
        let root = TempDir::new().unwrap();
        let root_path = root.path();

        temporal_dir_compare.push((root_path.to_path_buf().into_os_string(), None));

        // Create tree to check
        let mut analyce_dir_compare: Vec<(OsString, Option<usize>)> = Vec::new();
        for node in analyze_directory_space(Path::new(root_path))
            .expect("Error to analyze directory")
            .see_all_tree_node()
        {
            analyce_dir_compare.push((node.name.clone(), node.parent));
        }

        // Compare vector
        assert_eq!(temporal_dir_compare, analyce_dir_compare);
    }

    #[test]
    fn no_error() {
        // Create temporal dir to check analyze
        let mut temporal_dir_compare: Vec<(OsString, Option<usize>)> = Vec::new();
        let root = TempDir::new().unwrap();
        let root_path = root.path();
        let root_usize: usize = 0;

        temporal_dir_compare.push((root_path.to_path_buf().into_os_string(), None));

        let file1 = root_path.join("file1.txt");
        fs::write(&file1, "Contenido del archivo 1").unwrap();

        temporal_dir_compare.push((OsString::from("file1.txt"), Some(root_usize)));

        let file2 = root_path.join("file2.txt");
        fs::write(&file2, "Contenido del archivo 2").unwrap();

        temporal_dir_compare.push((OsString::from("file2.txt"), Some(root_usize)));

        let sub_dir1 = root_path.join("sub_dir1");
        let sub_dir1_usize: usize = temporal_dir_compare.len();
        temporal_dir_compare.push((OsString::from("sub_dir1"), Some(root_usize)));

        let sub_dir2 = root_path.join("sub_dir2");

        temporal_dir_compare.push((OsString::from("sub_dir2"), Some(root_usize)));

        fs::create_dir(&sub_dir1).unwrap();
        fs::create_dir(&sub_dir2).unwrap();

        let file1_sub1 = sub_dir1.join("file1.txt");
        fs::write(&file1_sub1, "Contenido del archivo 1").unwrap();

        temporal_dir_compare.push((OsString::from("file1.txt"), Some(sub_dir1_usize)));

        let sub_sub_dir1 = sub_dir1.join("sub_dir1");
        fs::create_dir(&sub_sub_dir1).unwrap();
        let sub_sub_dir1_usize: usize = temporal_dir_compare.len();
        temporal_dir_compare.push((OsString::from("sub_dir1"), Some(sub_dir1_usize)));

        let file1_sub1 = sub_sub_dir1.join("file1.txt");
        fs::write(&file1_sub1, "Contenido del archivo 1").unwrap();

        temporal_dir_compare.push((OsString::from("file1.txt"), Some(sub_sub_dir1_usize)));

        // Create tree to check
        let mut analyce_dir_compare: Vec<(OsString, Option<usize>)> = Vec::new();
        for node in analyze_directory_space(Path::new(root_path))
            .expect("Error to analyze directory")
            .see_all_tree_node()
        {
            analyce_dir_compare.push((node.name.clone(), node.parent));
        }

        // Order vector
        temporal_dir_compare.sort();
        analyce_dir_compare.sort();

        // Compare vector
        assert_eq!(temporal_dir_compare, analyce_dir_compare);
    }
}
