use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Port {
    pub rpm: f64,
    pub vdia: f64,
    pub n: u32,
    pub pct: f64,
    pub sos: f64,
}

impl Default for Port {
    fn default() -> Self {
        Self { rpm: 9200.0, vdia: 1.496, n: 2, pct: 0.86, sos: 1125.328 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PortOut {
    pub mps: f64,
    pub pa: f64,
    pub va: f64,
    pub eqd: f64,
    pub vd: f64,
    pub vena: f64,
    pub gas: f64,
    pub mach: f64,
}

impl Port {
    pub fn run(&self, bore: f64, stroke: f64) -> PortOut {
        let mps = stroke * self.rpm / 360.0;
        let pa = bore * bore * 0.7854;
        let va = self.vdia * self.vdia * 0.7854 * self.n as f64;
        let eqd = (va / 0.7854).sqrt();
        let vd = self.pct * eqd;
        let vena = vd * vd * 0.7854;
        let gas = if vena > 0.0 { mps * pa / vena } else { 0.0 };
        PortOut { mps, pa, va, eqd, vd, vena, gas, mach: gas / self.sos }
    }
}
