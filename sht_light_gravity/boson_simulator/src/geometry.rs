use crate::constants::zeta;

pub struct BosonState {
    pub s: f64,
    pub area: f64,
    pub singularity_order: usize,
    pub field_reach: f64,
}

impl BosonState {
    pub fn new(s: f64) -> Self {
        // From GIP_HST: Area = pi * zeta(2s - 1)
        let area = std::f64::consts::PI * zeta(2.0 * s - 1.0);
        
        // From HOSP_HST: Smoothness m = floor(s - 1)
        let m = (s - 1.0).floor().max(0.0) as usize;
        
        // Field Reach is inversely related to Mass emergence
        // For s=1, Area is infinite => Infinite reach (Photon)
        let reach = if s <= 1.0 { f64::INFINITY } else { area / (s - 1.0) };
        
        Self {
            s,
            area,
            singularity_order: m,
            field_reach: reach,
        }
    }
}
