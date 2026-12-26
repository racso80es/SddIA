//! Guardia fail-closed fila vs descriptor del puerto activo.

use super::error::EmbeddingError;
use super::port::EmbeddingPort;

/// Valida que las filas existentes sean compatibles con el espacio vectorial del puerto.
/// Tabla vacía → `Ok`. Usado antes de consultas vectoriales y escrituras en tabla no vacía.
pub fn assert_rows_compatible_with_port(
    rows: &[(String, u16, usize)],
    port: &dyn EmbeddingPort,
) -> Result<(), EmbeddingError> {
    if rows.is_empty() {
        return Ok(());
    }
    let desc = port.descriptor();
    for (model, dim, vector_len) in rows {
        if model != &desc.model {
            return Err(EmbeddingError::ModelMismatch {
                expected: desc.model.clone(),
                actual: model.clone(),
            });
        }
        let dim_u = *dim as usize;
        if dim_u != desc.dim || *vector_len != desc.dim {
            return Err(EmbeddingError::DimensionMismatch {
                expected: desc.dim,
                actual: if dim_u != desc.dim {
                    dim_u
                } else {
                    *vector_len
                },
            });
        }
    }
    Ok(())
}