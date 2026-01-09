use crate::geometry::Helix;
use crate::physics::ShtPhysics;

pub struct PhaseSpaceScanner;

pub struct ScanResult {
    pub radius: f64,
    pub pitch: f64,
    pub energy: f64,
}

impl PhaseSpaceScanner {
    pub fn find_ground_state(s: f64) -> Vec<ScanResult> {
        let mut results = Vec::new();
        
        // Scan R and P from 0.1 to 2.0
        for ri in 1..=20 {
            let r = ri as f64 * 0.1;
            for pi in 1..=20 {
                let p = pi as f64 * 0.1;
                let helix = Helix::new(r, p, 200);
                let e = ShtPhysics::compute_energy(&helix, s);
                results.push(ScanResult { radius: r, pitch: p, energy: e });
            }
        }
        results
    }

    pub fn render_heatmap(results: &[ScanResult]) {
        println!("\n--- SHT Ground State Heatmap: E(R, P) at s=2.9 ---");
        println!("Rows = Radius (R), Cols = Pitch (P)\n");
        
        // Find range
        let max_e = results.iter().map(|r| r.energy).fold(0.0, f64::max);
        let min_e = results.iter().map(|r| r.energy).fold(f64::INFINITY, f64::min);
        
        print!("     ");
        for pi in 1..=10 { print!("{:>5.1}", pi as f64 * 0.2); }
        println!("\n-----|--------------------------------------------------");

        for ri in 1..=10 {
            let r_val = ri as f64 * 0.2;
            print!("{:>4.1} |", r_val);
            for pi in 1..=10 {
                let p_val = pi as f64 * 0.2;
                let result = results.iter()
                    .find(|res| (res.radius - r_val).abs() < 0.05 && (res.pitch - p_val).abs() < 0.05)
                    .unwrap();
                
                // Color mapping by intensity
                let intensity = (result.energy - min_e) / (max_e - min_e);
                if intensity < 0.1 { print!("  \x1b[34m[G]\x1b[0m"); } // Ground State
                else if intensity < 0.4 { print!("  \x1b[32m[S]\x1b[0m"); } // Stable
                else { print!("  \x1b[31m[U]\x1b[0m"); } // Unstable
            }
            println!();
        }
        println!("\x1b[34m[G]\x1b[0m = Ground State (Min Energy), \x1b[32m[S]\x1b[0m = Stable, \x1b[31m[U]\x1b[0m = Unstable");
    }
}
