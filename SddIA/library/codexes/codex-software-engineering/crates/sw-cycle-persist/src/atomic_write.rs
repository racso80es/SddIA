//! Escritura atómica delegada al núcleo (primitiva expuesta para motor/cápsulas SE).

use std::path::Path;

pub fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    sddia_core::atomic_write::write_bytes_atomic(path, bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn roundtrip_no_leftover_tmp() {
        let base = std::env::temp_dir().join("swcp_atomic_t");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let target = base.join("a.txt");
        write_bytes_atomic(&target, b"hi").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "hi");
        let names: Vec<_> = fs::read_dir(&base)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names.len(), 1);
        let _ = fs::remove_dir_all(&base);
    }
}