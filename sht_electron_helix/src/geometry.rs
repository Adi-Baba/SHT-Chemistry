pub struct HelixPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub kappa: f64,
}

pub struct Helix {
    pub radius: f64,
    pub pitch: f64,
    pub points: Vec<HelixPoint>,
}

impl Helix {
    pub fn new(r: f64, p: f64, steps: usize) -> Self {
        let mut points = Vec::new();
        let t_max = 6.0 * std::f64::consts::PI; // 3 turns for better averaging
        
        for i in 0..steps {
            let t = (i as f64 / steps as f64) * t_max;
            let x = r * t.cos();
            let y = r * t.sin();
            let z = p * t;
            
            // Curvature: R / (R^2 + P^2)
            let kappa = r / (r*r + p*p);
            
            points.push(HelixPoint { x, y, z, kappa });
        }
        Self { radius: r, pitch: p, points }
    }
}
