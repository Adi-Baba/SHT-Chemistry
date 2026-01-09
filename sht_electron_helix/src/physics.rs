use crate::geometry::Helix;

pub struct ShtPhysics;

impl ShtPhysics {
    /// Computes Gravitational Energy E(s) for a given Helix
    pub fn compute_energy(helix: &Helix, s: f64) -> f64 {
        let mut energy = 0.0;
        let n = helix.points.len();
        
        for p in &helix.points {
            let dist = (p.x*p.x + p.y*p.y + p.z*p.z).sqrt().max(0.1);
            
            // SHT Energy Principle: E ~ kappa^2 / dist^(2.5 - s)
            let exp = 2.5 - s;
            let term = if exp > 0.0 {
                p.kappa.powi(2) / dist.powf(exp)
            } else {
                p.kappa.powi(2) * dist.powf(-exp)
            };
            energy += term;
        }
        
        // Quantum Stability Term (The s=3.2 Equilibrium)
        let restoring = 5.0 * (s - 3.2).powi(2);
        
        (energy / n as f64) + restoring
    }
}
