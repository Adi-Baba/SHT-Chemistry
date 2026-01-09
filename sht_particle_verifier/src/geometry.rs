use crate::constants::COMPTON_LAMBDA;

pub struct HelixPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub kappa: f64,
}

pub struct Helix {
    pub radius: f64, // Physical meters
    pub pitch: f64,  // Physical meters
    pub points: Vec<HelixPoint>,
}

impl Helix {
    pub fn new(r_compton_units: f64, p_compton_units: f64, steps: usize) -> Self {
        let r = r_compton_units * COMPTON_LAMBDA;
        let p = p_compton_units * COMPTON_LAMBDA;
        
        let mut points = Vec::new();
        let t_max = 2.0 * std::f64::consts::PI; // Single turn for fundamental analysis
        
        for i in 0..steps {
            let t = (i as f64 / steps as f64) * t_max;
            let x = r * t.cos();
            let y = r * t.sin();
            let z = p * t;
            
            // Curvature strictly from geometry
            let kappa = r / (r*r + p*p);
            
            points.push(HelixPoint { x, y, z, kappa });
        }
        Self { radius: r, pitch: p, points }
    }
}
