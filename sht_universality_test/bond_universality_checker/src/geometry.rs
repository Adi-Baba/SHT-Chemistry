use crate::constants::COMPTON_LAMBDA;

pub struct ShtParticle {
    pub s: f64,          // Metric index
    pub radius: f64,
    pub pitch: f64,
    pub center_x: f64,
    pub kappa: f64,
}

impl ShtParticle {
    pub fn new(s: f64, r_u: f64, p_u: f64, center_x: f64) -> Self {
        // Use dimensionless units for all internal SHT* math
        Self {
            s,
            radius: r_u,
            pitch: p_u,
            center_x,
            kappa: r_u / (r_u*r_u + p_u*p_u),
        }
    }
}
