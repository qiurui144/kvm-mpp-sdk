//! Encoder configuration. Validated at `Encoder::new` time so callers see
//! errors before the hardware context is created.

use crate::error::MppError;

/// H.264 profile — passed to the MPP encoder as a u8. Profile.value() maps
/// to the ITU-T standard profile_idc number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    /// Baseline (CBP) — no B frames, no CABAC. Lowest hardware overhead.
    Baseline,
    /// Main — supports B frames + CABAC.
    Main,
    /// High — full feature set. Default for KVM.
    High,
}

impl Profile {
    /// Returns the wire-protocol profile_idc value.
    pub fn value(&self) -> u8 {
        match self {
            Profile::Baseline => 66,
            Profile::Main => 77,
            Profile::High => 100,
        }
    }
}

/// Encoder configuration. All fields are required — no defaults.
#[derive(Debug, Clone)]
pub struct EncoderConfig {
    /// Output width in pixels. Must be a multiple of 16. Max 3840 (4K).
    pub width: u32,
    /// Output height in pixels. Must be a multiple of 16. Max 2160 (4K).
    pub height: u32,
    /// Frame rate. Honored by the encoder's rate-control loop.
    pub fps: u32,
    /// Target bitrate in bps. VBR mode floor/ceiling derived from this.
    pub bitrate_bps: u32,
    /// Distance between IDR frames. KVM main uses fps = 60 for one
    /// keyframe per second.
    pub gop_size: u32,
    /// H.264 profile.
    pub profile: Profile,
}

impl EncoderConfig {
    /// Validate field combinations. Called by `Encoder::new` so callers
    /// rarely invoke directly; useful in tests.
    pub fn validate(&self) -> Result<(), MppError> {
        if self.width == 0 || self.height == 0 {
            return Err(MppError::InvalidConfig("width/height must be > 0".into()));
        }
        // RK3588 rkvenc + NV12 invariants: width 16-aligned, height even.
        // MPP pads strides internally so common resolutions like 1920x1080
        // work even though 1080 is not 16-aligned.
        if self.width % 16 != 0 {
            return Err(MppError::InvalidConfig(
                "width must be a multiple of 16 for RK3588 rkvenc".into(),
            ));
        }
        if self.height % 2 != 0 {
            return Err(MppError::InvalidConfig(
                "height must be even (NV12 chroma subsampling)".into(),
            ));
        }
        if self.width > 3840 || self.height > 2160 {
            return Err(MppError::InvalidConfig("resolution exceeds 4K cap".into()));
        }
        if self.fps == 0 || self.fps > 240 {
            return Err(MppError::InvalidConfig("fps must be in (0, 240]".into()));
        }
        if self.bitrate_bps == 0 || self.bitrate_bps > 100_000_000 {
            return Err(MppError::InvalidConfig(
                "bitrate must be in (0, 100 Mbps]".into(),
            ));
        }
        if self.gop_size == 0 {
            return Err(MppError::InvalidConfig("gop_size must be > 0".into()));
        }
        Ok(())
    }

    /// Expected NV12 byte size for the configured resolution.
    pub fn nv12_size(&self) -> usize {
        (self.width as usize) * (self.height as usize) * 3 / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_typical_1080p60() {
        let c = EncoderConfig {
            width: 1920,
            height: 1080,
            fps: 60,
            bitrate_bps: 8_000_000,
            gop_size: 60,
            profile: Profile::High,
        };
        assert!(c.validate().is_ok());
        assert_eq!(c.nv12_size(), 1920 * 1080 * 3 / 2);
    }

    #[test]
    fn reject_non_aligned() {
        let c = EncoderConfig {
            width: 1921,
            height: 1080,
            fps: 30,
            bitrate_bps: 1_000_000,
            gop_size: 30,
            profile: Profile::Baseline,
        };
        assert!(c.validate().is_err());
    }

    #[test]
    fn profile_values_match_h264_spec() {
        assert_eq!(Profile::Baseline.value(), 66);
        assert_eq!(Profile::Main.value(), 77);
        assert_eq!(Profile::High.value(), 100);
    }
}
