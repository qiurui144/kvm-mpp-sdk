//! Error type returned across the SDK. Maps Rockchip MPP negative error
//! codes onto strongly-typed variants where possible; falls back to
//! `RawMppError(code)` for unrecognized values.

use thiserror::Error;

/// All fallible operations in the SDK return `Result<T, MppError>`.
#[derive(Debug, Error)]
pub enum MppError {
    /// `mpp_create` returned NULL or non-zero. Usually means MPP driver
    /// is missing (`librockchip_mpp.so` not on load path) or the kernel
    /// rkvenc node `/dev/mpp_service` is unavailable.
    #[error("mpp_create failed: rc={0}")]
    CreateFailed(i32),

    /// Encoder configuration rejected — e.g. unsupported resolution
    /// (>4K) or invalid bitrate combination.
    #[error("invalid encoder config: {0}")]
    InvalidConfig(String),

    /// `mpp_init` returned non-zero. The encoder context exists but the
    /// hardware refused initialization.
    #[error("mpp_init failed: rc={0}")]
    InitFailed(i32),

    /// `encode_put_frame` / `encode_get_packet` errored. Inner code is
    /// the raw MPP_RET value.
    #[error("encode failed: rc={0}")]
    EncodeFailed(i32),

    /// ION/dmabuf buffer allocation failed. Almost always memory pressure;
    /// retry after a brief sleep or shrink the pool.
    #[error("buffer allocation failed: rc={0}")]
    BufferAllocFailed(i32),

    /// Input frame size does not match the configured resolution.
    #[error("input frame size {got} bytes does not match expected {want}")]
    FrameSizeMismatch {
        /// Bytes provided by caller.
        got: usize,
        /// Bytes expected for `width * height * 3 / 2` (NV12).
        want: usize,
    },

    /// Encoder is already destroyed. Likely a double-drop or use-after-free
    /// in unsafe wrapper code.
    #[error("encoder is destroyed")]
    Destroyed,

    /// Any other MPP error code we haven't classified. Preserved so callers
    /// can match exhaustively via a wildcard arm.
    #[error("raw MPP error: rc={0}")]
    Raw(i32),
}
