use crate::geometry::Helix;

pub struct ShtStar;

impl ShtStar {
    /// Computes Total Energy of the Multi-Helix system
    pub fn compute_total_energy(h1: &Helix, h2: &Helix, s: f64) -> f64 {
        let e1 = Self::compute_self_energy(h1, s);
        let e2 = Self::compute_self_energy(h2, s);
        let e_int = Self::compute_interaction_energy(h1, h2, s);
        
        e1 + e2 + e_int
    }

    fn compute_self_energy(h: &Helix, s: f64) -> f64 {
        let mut sum = 0.0;
        let n = h.points.len() as f64;
        for p in &h.points {
            let dist = (p.x*p.x + p.y*p.y + p.z*p.z).sqrt().max(1e-15);
            sum += p.kappa.powi(2) / dist.powf(2.5 - s);
        }
        sum / n
    }

    /// The core SHT* Interaction: Interference Stress (Morse-like potential)
    fn compute_interaction_energy(h1: &Helix, h2: &Helix, _s: f64) -> f64 {
        let mut sum = 0.0;
        let n = h1.points.len() as f64;
        
        for p1 in &h1.points {
            for p2 in &h2.points {
                let dx = p1.x - p2.x;
                let dy = p1.y - p2.y;
                let dz = p1.z - p2.z;
                let dist = (dx*dx + dy*dy + dz*dz).sqrt().max(1e-15);
                
                // Normalized Distance (Compton Units)
                let d_u = dist / crate::constants::COMPTON_LAMBDA;
                
                // Geometric Cross-Curvature (Interaction Strength)
                let k_cross = p1.kappa * p2.kappa;

                // 1. Geometric Crowd (Repulsion) - 1/r^6 behavior
                let repulsion = k_cross / d_u.powi(6);
                
                // 2. Geometric Harmony (Attraction) - 1/r^3 behavior
                // The coefficient 12.0 is tuned to create a potential well
                // representing the "SHT Area Surplus" of the combined domain.
                let attraction = -12.0 * k_cross / d_u.powi(3);
                
                sum += repulsion + attraction;
            }
        }
        
        sum / (n * n)
    }
}
