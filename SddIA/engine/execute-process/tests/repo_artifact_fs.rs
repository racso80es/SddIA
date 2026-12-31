//! RepoArtifactFs — seguridad de rutas y escritura atómica (AUT-369 AC-10).

use execute_process::engine::cycle_persist::RepoArtifactFs;
use std::fs;
use sw_cycle_persist::ArtifactFsPort;

#[test]
fn repo_fs_read_write() {
    let dir = std::env::temp_dir().join(format!("sddia-repo-fs-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let fs = RepoArtifactFs::new(&dir);
    fs.write_text("a/b.txt", "hi").unwrap();
    assert_eq!(fs.read_text("a/b.txt").unwrap(), "hi");
    assert!(fs.exists("a/b.txt"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn repo_fs_rejects_traversal_and_absolute() {
    let dir = std::env::temp_dir().join(format!("sddia-repo-fs-sec-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let fs = RepoArtifactFs::new(&dir);
    assert!(fs.write_text("../escape.txt", "x").is_err());
    assert!(fs.write_text("/abs", "x").is_err());
    assert!(!fs.exists("../x"));
    let parent_escape = dir.parent().unwrap().join("escape.txt");
    assert!(!parent_escape.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn repo_fs_dot_slash_prefix_ok() {
    let dir = std::env::temp_dir().join(format!("sddia-repo-fs-dot-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let fs = RepoArtifactFs::new(&dir);
    fs.write_text("./a/b.txt", "dot").unwrap();
    assert_eq!(fs.read_text("./a/b.txt").unwrap(), "dot");
    let parent = dir.join("a");
    let entries: Vec<_> = fs::read_dir(&parent).unwrap().flatten().collect();
    assert!(entries.iter().all(|e| {
        e.path()
            .extension()
            .map(|x| x != "tmp")
            .unwrap_or(true)
    }));
    let _ = fs::remove_dir_all(&dir);
}
