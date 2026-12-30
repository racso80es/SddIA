//! Binario cápsula `sddia-audit-kit`.

use sddia_audit_kit::{canal1::{resolve_repo_root, SealedQaBinary}, run, validate_meta, Deps, ENTITY_ID};
use sddia_io::{emit_error, emit_success, read_capsule_json_from_args};
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = match read_capsule_json_from_args(&args, true) {
        Ok(v) => v,
        Err(e) => {
            emit_error(&format!("read error: {e}"), 1);
            return;
        }
    };
    if let Err(e) = validate_meta(&root) {
        emit_error(&e.message(), 1);
        return;
    }
    let repo = resolve_repo_root().unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_else(|_| ".".into())
    });
    let deps = Deps {
        canal1: Arc::new(SealedQaBinary::new(repo.clone())),
        store_base: repo,
    };
    match run(&root, &deps) {
        Ok(result) => emit_success(Some(result)),
        Err(e) => emit_error(&e.message(), 1),
    }
}

// Referencia de entidad para oráculos estáticos
const _: &str = ENTITY_ID;