use crate::pulse::PulseOut;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dyno {
    pub lo: f64,
    pub hi: f64,
    pub step: f64,
    pub sos: f64,
    pub rho: f64,
    pub far: f64,
    pub imep: f64,
}

impl Default for Dyno {
    fn default() -> Self {
        Self { lo: 2000.0, hi: 10000.0, step: 500.0, sos: 1125.0, rho: 0.001225, far: 0.102, imep: 210.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Pull {
    pub rpm: f64,
    pub mps: f64,
    pub vel: f64,
    pub z: f64,
    pub choke: f64,
    pub ve: f64,
    pub air: f64,
    pub fuel: f64,
    pub imep: f64,
    pub fmep: f64,
    pub bmep: f64,
    pub tq: f64,
    pub hp: f64,
}

#[derive(Clone, Debug, Default)]
pub struct DynoOut {
    pub rows: Vec<Pull>,
    pub peak_hp: Option<(f64, f64)>,
    pub peak_tq: Option<(f64, f64)>,
}

pub struct Eng {
    pub bore: f64,
    pub stroke: f64,
    pub cid: f64,
    pub swept_cc: f64,
    pub min_csa: f64,
}

impl Dyno {
    pub fn run(&self, e: &Eng, p: &PulseOut, gamma: f64, trap: f64) -> DynoOut {
        let g = |rpm: f64, c: f64, w: f64| (-0.5 * ((rpm - c) / w).powi(2)).exp();
        let mut rows = Vec::new();
        let step = self.step.max(50.0);
        let mut rpm = self.lo.max(0.0);
        while rpm <= self.hi + 1e-9 && rows.len() < 2000 {
            let mps = e.stroke * rpm / 6.0;
            let vel = if e.min_csa > 0.0 { (PI / 4.0 * e.bore * e.bore / e.min_csa) * (mps / 60.0) } else { 0.0 };
            let z = vel / self.sos;
            let choke = if z > 0.6 { (-5.0 * (z - 0.6).powi(2)).exp() } else { 1.0 };
            let ve = (0.85
                + 0.1 * g(rpm, p.h_rpm, 1000.0)
                + 0.08 * g(rpm, p.h2, 800.0)
                + 0.06 * g(rpm, p.h3, 600.0)
                + 0.04 * g(rpm, p.h4, 400.0))
                * (1.0 + 0.5 * (gamma - 1.0) * z * z * trap)
                * choke;
            let air = ve * e.swept_cc * self.rho;
            let imep = ve * self.imep;
            let fmep = 15.0 + 0.002 * rpm + 0.0000005 * rpm * rpm;
            let bmep = imep - fmep;
            let tq = bmep * e.cid / 150.8;
            rows.push(Pull { rpm, mps, vel, z, choke, ve, air, fuel: air * self.far, imep, fmep, bmep, tq, hp: tq * rpm / 5252.0 });
            rpm += step;
        }
        let best = |f: fn(&Pull) -> f64| rows.iter().max_by(|a, b| f(a).total_cmp(&f(b))).map(|r| (f(r), r.rpm));
        DynoOut { peak_hp: best(|r| r.hp), peak_tq: best(|r| r.tq), rows }
    }
}
