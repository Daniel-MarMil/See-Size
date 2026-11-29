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

pub struct Node {
    pub name: OsString,
    pub parent: Option<PathBuf>,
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

fn add_node(node: Node, tree_node: &mut Vec<Node>, sub_father: &mut usize) {
    tree_node.push(node);
    *sub_father += 1;
}

fn create_node(
    name: OsString,
    parent: Option<PathBuf>,
    error: Option<AnalyzeDirectoryError>,
) -> Node {
    Node {
        name: (name),
        parent: (parent),
        error: (error),
    }
}

fn init_create_tree_node(dir: ReadDir, initpath: &OsString, tree_node: &mut Vec<Node>) {
    let mut sub_father_indice: usize = 0;
    add_node(
        create_node(initpath.clone(), None, None),
        tree_node,
        &mut sub_father_indice,
    );
    generate_tree_node(
        dir,
        PathBuf::from(initpath),
        tree_node,
        &mut sub_father_indice,
    )
}

fn create_sub_node(
    dir: (PathBuf, usize),
    tree_node: &mut Vec<Node>,
    list_dir: &mut Vec<(PathBuf, usize)>,
    sub_father: &mut usize,
) {
    let path = dir.0;
    let localitation = dir.1;
    match std::fs::read_dir(&path) {
        Ok(dir_read) => {
            for entry in dir_read {
                match entry {
                    Ok(dir_entry) => {
                        if dir_entry.path().is_dir() && !dir_entry.path().is_symlink() {
                            // It's a dir
                            list_dir.push((dir_entry.path(), *sub_father));
                        }
                        add_node(
                            create_node(dir_entry.file_name(), Some(path.clone()), None),
                            tree_node,
                            sub_father,
                        )
                    }
                    Err(err) => {
                        if let Some(value) = tree_node.get_mut(localitation) {
                            value.error = Some(calculate_error(err))
                        }
                    }
                }
            }
        }
        Err(err) => {
            if let Some(value) = tree_node.get_mut(localitation) {
                value.error = Some(calculate_error(err))
            }
        }
    }
}

fn generate_tree_node(
    dir: ReadDir,
    fatherpath: PathBuf,
    tree_node: &mut Vec<Node>,
    sub_father: &mut usize,
) {
    let mut list_dir: Vec<(PathBuf, usize)> = Vec::new();
    for entry in dir {
        match entry {
            Ok(dir_entry) => {
                if dir_entry.path().is_dir() && !dir_entry.path().is_symlink() {
                    // It's a dir
                    list_dir.push((dir_entry.path(), *sub_father));
                }
                add_node(
                    create_node(dir_entry.file_name(), Some(fatherpath.clone()), None),
                    tree_node,
                    sub_father,
                );
            }
            Err(err) => {
                if let Some(value) = tree_node.get_mut(0) {
                    value.error = Some(calculate_error(err))
                }
            }
        }
    }

    while let Some(dir) = list_dir.pop() {
        create_sub_node(dir, tree_node, &mut list_dir, sub_father);
    }
}

pub fn analyze_directory_space(path: &Path) -> Result<Vec<Node>, AnalyzeDirectoryError> {
    match absolute(path) {
        Ok(absolute_path) => match std::fs::read_dir(&absolute_path) {
            Ok(dir) => {
                let mut tree_node: Vec<Node> = Vec::new();
                init_create_tree_node(dir, &absolute_path.into_os_string(), &mut tree_node);
                Ok(tree_node)
            }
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
        let mut temporal_dir_compare: Vec<(OsString, Option<PathBuf>)> = Vec::new();
        let root = TempDir::new().unwrap();
        let root_path = root.path();

        temporal_dir_compare.push((root_path.to_path_buf().into_os_string(), None));

        // Create tree to check
        let mut analyce_dir_compare: Vec<(OsString, Option<PathBuf>)> = Vec::new();
        for node in
            analyze_directory_space(Path::new(root_path)).expect("Error to analyze directory")
        {
            analyce_dir_compare.push((node.name, node.parent));
        }

        // Compare vector
        assert_eq!(temporal_dir_compare, analyce_dir_compare);
    }

    #[test]
    fn no_error() {
        // Create temporal dir to check analyze
        let mut temporal_dir_compare: Vec<(OsString, Option<PathBuf>)> = Vec::new();
        let root = TempDir::new().unwrap();
        let root_path = root.path();

        temporal_dir_compare.push((root_path.to_path_buf().into_os_string(), None));

        let file1 = root_path.join("file1.txt");
        fs::write(&file1, "Contenido del archivo 1").unwrap();

        temporal_dir_compare.push((OsString::from("file1.txt"), Some(root_path.to_path_buf())));

        let file2 = root_path.join("file2.txt");
        fs::write(&file2, "Contenido del archivo 2").unwrap();

        temporal_dir_compare.push((OsString::from("file2.txt"), Some(root_path.to_path_buf())));

        let sub_dir1 = root_path.join("sub_dir1");

        temporal_dir_compare.push((OsString::from("sub_dir1"), Some(root_path.to_path_buf())));

        let sub_dir2 = root_path.join("sub_dir2");

        temporal_dir_compare.push((OsString::from("sub_dir2"), Some(root_path.to_path_buf())));

        fs::create_dir(&sub_dir1).unwrap();
        fs::create_dir(&sub_dir2).unwrap();

        let file1_sub1 = sub_dir1.join("file1.txt");
        fs::write(&file1_sub1, "Contenido del archivo 1").unwrap();

        temporal_dir_compare.push((OsString::from("file1.txt"), Some(sub_dir1.to_path_buf())));

        let sub_sub_dir1 = sub_dir1.join("sub_dir1");
        fs::create_dir(&sub_sub_dir1).unwrap();
        temporal_dir_compare.push((OsString::from("sub_dir1"), Some(sub_dir1.to_path_buf())));

        let file1_sub1 = sub_sub_dir1.join("file1.txt");
        fs::write(&file1_sub1, "Contenido del archivo 1").unwrap();

        temporal_dir_compare.push((
            OsString::from("file1.txt"),
            Some(sub_sub_dir1.to_path_buf()),
        ));

        // Create tree to check
        let mut analyce_dir_compare: Vec<(OsString, Option<PathBuf>)> = Vec::new();
        for node in
            analyze_directory_space(Path::new(root_path)).expect("Error to analyze directory")
        {
            analyce_dir_compare.push((node.name, node.parent));
        }

        // Order vector
        temporal_dir_compare.sort();
        analyce_dir_compare.sort();

        // Compare vector
        assert_eq!(temporal_dir_compare, analyce_dir_compare);
    }
}
