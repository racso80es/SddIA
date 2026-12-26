//! Suite contractual sin I/O.

use super::error::EmbeddingError;
use super::port::EmbeddingPort;

pub fn embedding_contract_suite(port: &dyn EmbeddingPort) {
    let desc = port.descriptor();
    assert!(desc.validate_shape(), "descriptor shape invalid: {desc:?}");

    let sample = port.embed_text("contract-suite-sample").expect("embed_text");
    assert_eq!(sample.len(), desc.dim);
    assert!(sample.iter().all(|x| x.is_finite()));
    assert!(sample.iter().any(|x| *x != 0.0));

    let again = port.embed_text("contract-suite-sample").expect("embed_text again");
    assert_eq!(sample, again);

    let batch = port
        .embed_batch(&["alpha-embed", "beta-embed"])
        .expect("embed_batch");
    assert_eq!(batch.len(), 2);
    for v in &batch {
        assert_eq!(v.len(), desc.dim);
        assert!(v.iter().all(|x| x.is_finite()));
        assert!(v.iter().any(|x| *x != 0.0));
    }
    let single = port.embed_text("alpha-embed").expect("single");
    assert_eq!(batch[0], single);

    let empty_batch = port.embed_batch(&[]).expect("empty batch");
    assert!(empty_batch.is_empty());

    if desc.norm == "l2" {
        let norm: f32 = sample.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-5, "L2 norm expected ~1, got {norm}");
    }

    for empty in ["", "   "] {
        match port.embed_text(empty) {
            Err(EmbeddingError::EmptyInput) => {}
            other => panic!("expected EmptyInput for {empty:?}, got {other:?}"),
        }
    }
    match port.embed_batch(&["ok", ""]) {
        Err(EmbeddingError::EmptyInput) => {}
        other => panic!("expected EmptyInput on batch with empty item, got {other:?}"),
    }
}