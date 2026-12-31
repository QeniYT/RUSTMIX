use crate::audio::Params;

#[derive(Clone, Copy)]
pub struct Visual {
    pub params: Params,
    pub switches: [f32; 3],
}
impl Visual {
    pub fn from_params(p: Params) -> Self {
        Self {
            params: p,
            switches: [p.gate as u8 as f32, p.eq as u8 as f32, p.comp as u8 as f32],
        }
    }
    pub fn mix(self, to: Self, t: f32) -> Self {
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        let a = self.params;
        let b = to.params;
        let mut p = b;
        p.volume = lerp(a.volume, b.volume);
        p.threshold = lerp(a.threshold, b.threshold);
        p.bass = lerp(a.bass, b.bass);
        p.mid = lerp(a.mid, b.mid);
        p.treble = lerp(a.treble, b.treble);
        p.comp_threshold = lerp(a.comp_threshold, b.comp_threshold);
        p.ratio = lerp(a.ratio, b.ratio);
        p.makeup = lerp(a.makeup, b.makeup);
        Self {
            params: p,
            switches: std::array::from_fn(|i| lerp(self.switches[i], to.switches[i])),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_transitions_preserve_visible_values() {
        let a = Visual::from_params(Params::default());
        let mut p = a.params;
        p.volume = 180.;
        p.gate = true;
        p.bass = 12.;
        let b = Visual::from_params(p);
        let halfway = a.mix(b, 0.5);
        assert_eq!(halfway.params.volume, 140.);
        assert_eq!(halfway.switches[0], 0.5);
        let reversed = halfway.mix(a, 0.);
        assert_eq!(reversed.params.bass, 6.);
        assert_eq!(reversed.switches[0], 0.5);
    }
}
