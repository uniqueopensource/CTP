pub fn estimate(text: &str) -> usize {
    text.len().div_ceil(4)
}
#[cfg(feature = "exact")]
pub fn exact(text: &str, o200k: bool) -> usize {
    let bpe = if o200k {
        tiktoken_rs::o200k_base_singleton()
    } else {
        tiktoken_rs::cl100k_base_singleton()
    };
    bpe.encode_ordinary(text).len()
}
