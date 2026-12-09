use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pulse {
    pub iat: f64,
    pub rev: f64,
    pub ecd: f64,
    pub gamma: f64,
    pub trap: f64,
}

impl Default for Pulse {
    fn default() -> Self {
        Self { iat: 85.0, rev: 2.0, ecd: 260.0, gamma: 1.4, trap: 0.8 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PulseOut {
    pub tk: f64,
    pub c_ms: f64,
    pub c_fts: f64,
    pub l: f64,
    pub dh: f64,
    pub leff: f64,
    pub csa: f64,
    pub vcyl: f64,
    pub hz: f64,
    pub h_rpm: f64,
    pub h2: f64,
    pub h3: f64,
    pub h4: f64,
    pub mach: f64,
    pub ram: f64,
    pub ve: f64,
}

impl Pulse {
    pub fn run(&self, l: f64, dh: f64, csa: f64, vcyl: f64, mach: f64) -> PulseOut {
        let tk = (self.iat - 32.0) * 5.0 / 9.0 + 273.15;
        let c_ms = (self.gamma * 287.0 * tk).sqrt();
        let c_fts = c_ms * 3.28084;
        let leff = l + 0.3 * dh;
        let hz = (c_fts * 12.0 / (2.0 * PI)) * (csa / (leff * vcyl)).sqrt();
        let h = |n: f64| self.ecd * c_fts / (n * leff);
        let ram = 0.5 * (self.gamma - 1.0) * mach * mach;
        PulseOut {
            tk,
            c_ms,
            c_fts,
            l,
            dh,
            leff,
            csa,
            vcyl,
            hz,
            h_rpm: hz * 60.0 / self.rev,
            h2: h(2.0),
            h3: h(3.0),
            h4: h(4.0),
            mach,
            ram,
            ve: 1.0 + ram * self.trap,
        }
    }
}
