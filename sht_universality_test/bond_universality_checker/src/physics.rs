use crate::geometry::ShtParticle;
use crate::constants::COMPTON_LAMBDA;

pub struct UniversalSht;

impl UniversalSht {
    pub fn compute_interaction(p1: &ShtParticle, p2: &ShtParticle, d_u: f64) -> f64 {
        let k_cross = p1.kappa * p2.kappa;
        let k_sum = p1.kappa + p2.kappa;

        // Dimensionless SHT* Interaction
        // 1. Core Repulsion (Geometric Crowd)
        let repulsion = k_cross / d_u.powi(6);
        
        let s_avg = (p1.s + p2.s) / 2.0;
        let delta_s = (p1.s - p2.s).abs();
        
        // 2. Ionic Contribution (Δs Asymmetry)
        // Stronger attractor for asymmetric metrics
        let ionic_attr = -40.0 * delta_s * k_sum / d_u.powi(2);
        
        // 3. Covalent/Metallic Contribution (s index)
        // Harmony term: Strength increases as s -> 1
        let harmony_attr = -5.0 * k_sum / d_u.powf(s_avg);
        
        // 4. Van der Waals (Induced Fluctuations)
        let vdw_attr = -0.01 * k_cross / d_u.powi(6);
        
        repulsion + ionic_attr + harmony_attr + vdw_attr
    }
}
