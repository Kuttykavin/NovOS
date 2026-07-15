//! Virtual File System (RAM Disk) for NovOS
//!
//! Provides a memory-backed file structure of directories and files,
//! path normalization, and utility methods to read, write, and delete files/directories.
//! Disk persistence via ATA is in `persist`.

pub mod persist;

use alloc::sync::Arc;
use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;

pub type INodeRef = Arc<Mutex<INode>>;

pub enum INodeContent {
    File(Vec<u8>),
    Directory(Vec<INodeRef>),
}

pub struct INode {
    pub name: String,
    pub is_dir: bool,
    pub content: INodeContent,
}

pub struct FileInfo {
    pub name: String,
    pub is_dir: bool,
    pub size: usize,
}

pub static ROOT_DIR: Mutex<Option<INodeRef>> = Mutex::new(None);
pub static CURRENT_PATH: Mutex<String> = Mutex::new(String::new());

/// Get a clone of the root directory INodeRef
pub fn get_root() -> INodeRef {
    ROOT_DIR.lock().as_ref().expect("VFS not initialized").clone()
}

/// Helper function to normalize path absolute/relative references and double dots
pub fn normalize_path(base: &str, path: &str) -> String {
    let abs_path = if path.starts_with('/') {
        String::from(path)
    } else {
        let mut p = String::from(base);
        if !p.ends_with('/') {
            p.push('/');
        }
        p.push_str(path);
        p
    };

    let mut components = Vec::new();
    for comp in abs_path.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        } else if comp == ".." {
            components.pop();
        } else {
            components.push(comp);
        }
    }

    let mut result = String::new();
    for comp in components {
        result.push('/');
        result.push_str(comp);
    }
    if result.is_empty() {
        result.push('/');
    }
    result
}

/// Resolve a normalized path starting from root to its INodeRef
pub fn resolve_path(path: &str) -> Option<INodeRef> {
    let norm = normalize_path("/", path);
    if norm == "/" {
        return Some(get_root());
    }

    let mut current = get_root();
    for comp in norm.split('/') {
        if comp.is_empty() {
            continue;
        }
        let next = {
            let node = current.lock();
            match &node.content {
                INodeContent::Directory(children) => {
                    let mut found = None;
                    for child in children {
                        if child.lock().name == comp {
                            found = Some(Arc::clone(child));
                            break;
                        }
                    }
                    found
                }
                _ => return None,
            }
        };
        match next {
            Some(n) => current = n,
            None => return None,
        }
    }
    Some(current)
}

/// Write data to a file. Overwrites if exists, creates if not.
pub fn write_file(path: &str, data: Vec<u8>) -> Result<(), &'static str> {
    let norm = normalize_path("/", path);
    let last_slash = norm.rfind('/').ok_or("Invalid path")?;
    let parent_path = &norm[..last_slash];
    let parent_path = if parent_path.is_empty() { "/" } else { parent_path };
    let file_name = &norm[last_slash + 1..];

    if file_name.is_empty() {
        return Err("Filename cannot be empty");
    }

    let parent_node = resolve_path(parent_path).ok_or("Parent directory not found")?;
    let mut parent = parent_node.lock();
    match &mut parent.content {
        INodeContent::Directory(children) => {
            // Check if file already exists
            for child in children.iter() {
                let mut child_locked = child.lock();
                if child_locked.name == file_name {
                    if child_locked.is_dir {
                        return Err("A directory with that name already exists");
                    }
                    child_locked.content = INodeContent::File(data);
                    return Ok(());
                }
            }
            // Create new
            let new_file = Arc::new(Mutex::new(INode {
                name: String::from(file_name),
                is_dir: false,
                content: INodeContent::File(data),
            }));
            children.push(new_file);
            Ok(())
        }
        _ => Err("Parent is not a directory"),
    }
}

/// Create a directory
pub fn create_dir(path: &str) -> Result<(), &'static str> {
    let norm = normalize_path("/", path);
    let last_slash = norm.rfind('/').ok_or("Invalid path")?;
    let parent_path = &norm[..last_slash];
    let parent_path = if parent_path.is_empty() { "/" } else { parent_path };
    let dir_name = &norm[last_slash + 1..];

    if dir_name.is_empty() {
        return Err("Directory name cannot be empty");
    }

    let parent_node = resolve_path(parent_path).ok_or("Parent directory not found")?;
    let mut parent = parent_node.lock();
    match &mut parent.content {
        INodeContent::Directory(children) => {
            for child in children.iter() {
                if child.lock().name == dir_name {
                    return Err("Directory or file already exists");
                }
            }
            let new_dir = Arc::new(Mutex::new(INode {
                name: String::from(dir_name),
                is_dir: true,
                content: INodeContent::Directory(Vec::new()),
            }));
            children.push(new_dir);
            Ok(())
        }
        _ => Err("Parent is not a directory"),
    }
}

/// Delete a file or directory
pub fn remove_node(path: &str) -> Result<(), &'static str> {
    let norm = normalize_path("/", path);
    if norm == "/" {
        return Err("Cannot remove root directory");
    }
    let last_slash = norm.rfind('/').ok_or("Invalid path")?;
    let parent_path = &norm[..last_slash];
    let parent_path = if parent_path.is_empty() { "/" } else { parent_path };
    let node_name = &norm[last_slash + 1..];

    let parent_node = resolve_path(parent_path).ok_or("Parent directory not found")?;
    let mut parent = parent_node.lock();
    match &mut parent.content {
        INodeContent::Directory(children) => {
            let mut index_to_remove = None;
            for (i, child) in children.iter().enumerate() {
                if child.lock().name == node_name {
                    index_to_remove = Some(i);
                    break;
                }
            }
            if let Some(idx) = index_to_remove {
                children.remove(idx);
                Ok(())
            } else {
                Err("File or directory not found")
            }
        }
        _ => Err("Parent is not a directory"),
    }
}

/// Read file contents
pub fn read_file(path: &str) -> Result<Vec<u8>, &'static str> {
    let node = resolve_path(path).ok_or("File not found")?;
    let node_locked = node.lock();
    match &node_locked.content {
        INodeContent::File(data) => Ok(data.clone()),
        _ => Err("Not a file"),
    }
}

/// List directory contents
pub fn list_dir(path: &str) -> Result<Vec<(String, bool)>, &'static str> {
    let node = resolve_path(path).ok_or("Directory not found")?;
    let node_locked = node.lock();
    match &node_locked.content {
        INodeContent::Directory(children) => {
            let mut list = Vec::new();
            for child in children {
                let child_locked = child.lock();
                list.push((child_locked.name.clone(), child_locked.is_dir));
            }
            Ok(list)
        }
        _ => Err("Not a directory"),
    }
}

/// Read directory contents with metadata
pub fn read_dir(path: &str) -> Result<Vec<FileInfo>, &'static str> {
    let node = resolve_path(path).ok_or("Directory not found")?;
    let node_locked = node.lock();
    match &node_locked.content {
        INodeContent::Directory(children) => {
            let mut list = Vec::new();
            for child in children {
                let child_locked = child.lock();
                let size = match &child_locked.content {
                    INodeContent::File(data) => data.len(),
                    INodeContent::Directory(_) => 0,
                };
                list.push(FileInfo {
                    name: child_locked.name.clone(),
                    is_dir: child_locked.is_dir,
                    size,
                });
            }
            Ok(list)
        }
        _ => Err("Not a directory"),
    }
}

pub fn rename_node(path: &str, new_name: &str) -> Result<(), &'static str> {
    if new_name.is_empty() || new_name.contains('/') {
        return Err("Invalid new name");
    }
    let norm = normalize_path("/", path);
    if norm == "/" { return Err("Cannot rename root"); }
    let node = resolve_path(path).ok_or("Node not found")?;
    
    let last_slash = norm.rfind('/').unwrap();
    let parent_path = &norm[..last_slash];
    let parent_path = if parent_path.is_empty() { "/" } else { parent_path };
    
    let parent_node = resolve_path(parent_path).unwrap();
    let parent = parent_node.lock();
    if let INodeContent::Directory(children) = &parent.content {
        for child in children {
            if child.lock().name == new_name {
                return Err("Name already exists");
            }
        }
    }
    drop(parent);

    let mut n = node.lock();
    n.name = String::from(new_name);
    Ok(())
}

pub fn move_node(path: &str, dest_dir: &str) -> Result<(), &'static str> {
    let norm = normalize_path("/", path);
    if norm == "/" { return Err("Cannot move root"); }
    let last_slash = norm.rfind('/').unwrap();
    let parent_path = &norm[..last_slash];
    let parent_path = if parent_path.is_empty() { "/" } else { parent_path };
    let node_name = &norm[last_slash + 1..];

    let old_parent_node = resolve_path(parent_path).ok_or("Old parent not found")?;
    let dest_node = resolve_path(dest_dir).ok_or("Dest directory not found")?;
    
    use alloc::format;
    let dest_norm = normalize_path("/", dest_dir);
    if dest_norm.starts_with(&format!("{}/", norm)) || dest_norm == norm {
        return Err("Cannot move directory into itself");
    }

    let mut dest = dest_node.lock();
    if let INodeContent::Directory(children) = &mut dest.content {
        for child in children.iter() {
            if child.lock().name == node_name {
                return Err("File already exists in destination");
            }
        }
    } else {
        return Err("Destination is not a directory");
    }
    
    let mut old_parent = old_parent_node.lock();
    if let INodeContent::Directory(children) = &mut old_parent.content {
        let mut index_to_remove = None;
        for (i, child) in children.iter().enumerate() {
            if child.lock().name == node_name {
                index_to_remove = Some(i);
                break;
            }
        }
        if let Some(idx) = index_to_remove {
            let node_to_move = children.remove(idx);
            if let INodeContent::Directory(dest_children) = &mut dest.content {
                dest_children.push(node_to_move);
            }
            Ok(())
        } else {
            Err("File not found in source")
        }
    } else {
        Err("Source parent is not a directory")
    }
}

pub fn copy_node(path: &str, dest_dir: &str) -> Result<(), &'static str> {
    let node = resolve_path(path).ok_or("Node not found")?;
    let dest_node = resolve_path(dest_dir).ok_or("Dest directory not found")?;
    
    let node_locked = node.lock();
    let node_name = node_locked.name.clone();
    
    let mut dest = dest_node.lock();
    if let INodeContent::Directory(children) = &mut dest.content {
        for child in children.iter() {
            if child.lock().name == node_name {
                return Err("File already exists in destination");
            }
        }
        
        let new_node = clone_inode(&node_locked);
        children.push(new_node);
        Ok(())
    } else {
        Err("Destination is not a directory")
    }
}

fn clone_inode(node: &INode) -> INodeRef {
    let content = match &node.content {
        INodeContent::File(data) => INodeContent::File(data.clone()),
        INodeContent::Directory(children) => {
            let mut new_children = Vec::new();
            for child in children {
                new_children.push(clone_inode(&child.lock()));
            }
            INodeContent::Directory(new_children)
        }
    };
    Arc::new(Mutex::new(INode {
        name: node.name.clone(),
        is_dir: node.is_dir,
        content,
    }))
}

/// Initialize Virtual File System and populate defaults
pub fn init() {
    *ROOT_DIR.lock() = Some(Arc::new(Mutex::new(INode {
        name: String::from(""),
        is_dir: true,
        content: INodeContent::Directory(Vec::new()),
    })));
    *CURRENT_PATH.lock() = String::from("/");

    // 1. Create directory structure
    let _ = create_dir("/garage");
    let _ = create_dir("/logs");
    let _ = create_dir("/config");

    // 2. Populate default files
    let theme_content = b"cyan\n";
    let _ = write_file("/config/theme.txt", theme_content.to_vec());

    let readme_content = b"NovOS v0.1.0 (Virtual File System Active)\n\n\
Welcome to NovOS, the ultimate OS for automotive enthusiasts.\n\
Use 'ls', 'cd', 'mkdir', 'cat', 'write', and 'rm' to manage files.\n\
Type 'help' to see other commands.\n";
    let _ = write_file("/readme.txt", readme_content.to_vec());

    let log_content = b"NovOS Boot Log:\n\
- Initialized 128MB Memory Layout\n\
- Bump Allocator setup at 0x400000\n\
- Interrupt Descriptor Table configured\n\
- Framebuffer graphics running at 800x600\n\
- Virtual File System loaded successfully\n";
    let _ = write_file("/logs/boot.log", log_content.to_vec());

    crate::serial::print("NOV: Virtual File System initialized with default directory tree.\n");

    // M11 App Manifests
    let _ = create_dir("/apps");
    let _ = create_dir("/apps/terminal");
    let _ = write_file("/apps/terminal/manifest.toml", b"id = \"nov.terminal\"\nname = \"Terminal\"\nversion = \"1.0.0\"\nicon = \"console\"\nentry_point = \"bin/terminal\"\npermissions = [\"filesystem.read\", \"filesystem.write\"]\n".to_vec());

    let _ = create_dir("/apps/settings");
    let _ = write_file("/apps/settings/manifest.toml", b"id = \"nov.settings\"\nname = \"Settings\"\nversion = \"1.0.0\"\nicon = \"gear\"\nentry_point = \"bin/settings\"\npermissions = [\"system.config.read\", \"system.config.write\"]\n".to_vec());

    let _ = create_dir("/apps/navigator");
    let _ = write_file("/apps/navigator/manifest.toml", b"id = \"nov.files\"\nname = \"Navigator\"\nversion = \"1.0.0\"\nicon = \"folder\"\nentry_point = \"bin/navigator\"\npermissions = [\"filesystem.read\", \"filesystem.write\", \"clipboard.read\", \"clipboard.write\"]\n".to_vec());

    let _ = create_dir("/apps/monitor");
    let _ = write_file("/apps/monitor/manifest.toml", b"id = \"nov.monitor\"\nname = \"System Monitor\"\nversion = \"1.0.0\"\nicon = \"chart\"\nentry_point = \"bin/monitor\"\npermissions = [\"system.stats.read\"]\n".to_vec());
}
