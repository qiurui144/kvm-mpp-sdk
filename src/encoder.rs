//! `Encoder` — owns the MPP context. Drop closes the encoder, releases
//! ION buffers, and frees the rkvenc HW channel.
//!
//! This module is intentionally a thin facade in v0.1: the FFI calls are
//! stubbed out so the crate compiles on hosts without `librockchip_mpp.so`
//! installed. v0.2 will wire the real `mpp_create` / `mpp_init` /
//! `encode_put_frame` calls behind a `cfg(target_arch = "aarch64")` guard.
//!
//! Until the real FFI lands, `Encoder::new` returns `MppError::CreateFailed`
//! on non-aarch64 hosts so consumers can integration-test their code path
//! without a real RK3588 device.

use crate::config::EncoderConfig;
use crate::error::MppError;
use crate::packet::Packet;

/// MPP H.264 encoder. Not Send — must stay on the thread that created it.
pub struct Encoder {
    config: EncoderConfig,
    // Future: ctx: *mut MppCtx, mpi: *mut MppApi, buf_grp: MppBufferGroup
    destroyed: bool,
}

impl Encoder {
    /// Construct a new encoder. Validates config then asks MPP for a HW
    /// channel. On non-aarch64 hosts returns `MppError::CreateFailed(-1)`
    /// so unit tests can exercise the error path.
    pub fn new(config: &EncoderConfig) -> Result<Self, MppError> {
        config.validate()?;
        #[cfg(not(target_arch = "aarch64"))]
        {
            return Err(MppError::CreateFailed(-1));
        }
        #[cfg(target_arch = "aarch64")]
        {
            // TODO(v0.2): wire real FFI:
            //   ffi::mpp_create(&mut ctx, &mut mpi);
            //   ffi::mpp_init(ctx, MPP_CTX_ENC, MPP_VIDEO_CodingAVC);
            //   apply EncoderConfig via ffi::mpp_enc_cfg_set_*
            Ok(Self { config: config.clone(), destroyed: false })
        }
    }

    /// Submit one NV12 frame for encoding. `pts_us` is the presentation
    /// timestamp in microseconds — passes through to the output Packet.
    pub fn encode_nv12(&mut self, nv12: &[u8], pts_us: i64) -> Result<(), MppError> {
        if self.destroyed {
            return Err(MppError::Destroyed);
        }
        let want = self.config.nv12_size();
        if nv12.len() != want {
            return Err(MppError::FrameSizeMismatch {
                got: nv12.len(),
                want,
            });
        }
        let _ = pts_us;
        // TODO(v0.2): construct MppFrame, set buffer, ffi::encode_put_frame.
        Ok(())
    }

    /// Pull the next encoded packet. Returns `Ok(None)` when no packet is
    /// available yet (encoder still consuming the input frame). Caller
    /// should loop until None.
    pub fn next_packet(&mut self) -> Result<Option<Packet>, MppError> {
        if self.destroyed {
            return Err(MppError::Destroyed);
        }
        // TODO(v0.2): ffi::encode_get_packet → wrap in Packet
        Ok(None)
    }

    /// Force the next encoded frame to be an IDR. Useful for honoring
    /// client PLI requests in WebRTC pipelines.
    pub fn force_idr(&mut self) -> Result<(), MppError> {
        if self.destroyed {
            return Err(MppError::Destroyed);
        }
        // TODO(v0.2): ffi::mpp_ctrl(MPP_ENC_SET_IDR_FRAME)
        Ok(())
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        if !self.destroyed {
            // TODO(v0.2): ffi::mpp_destroy(self.ctx); free buf_grp.
            self.destroyed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Profile;

    #[test]
    #[cfg_attr(target_arch = "aarch64", ignore = "requires real RK3588 device")]
    fn new_fails_on_non_aarch64() {
        let cfg = EncoderConfig {
            width: 1920, height: 1080, fps: 60,
            bitrate_bps: 8_000_000, gop_size: 60, profile: Profile::High,
        };
        let result = Encoder::new(&cfg);
        assert!(matches!(result, Err(MppError::CreateFailed(-1))));
    }

    #[test]
    fn invalid_config_rejected() {
        let cfg = EncoderConfig {
            width: 0, height: 0, fps: 60,
            bitrate_bps: 8_000_000, gop_size: 60, profile: Profile::High,
        };
        assert!(matches!(Encoder::new(&cfg), Err(MppError::InvalidConfig(_))));
    }
}
