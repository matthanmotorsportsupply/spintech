use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stn {
    pub x: f64,
    pub tag: String,
    pub h: f64,
    pub w: f64,
    pub r: [f64; 4],
    pub ovr: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lift {
    pub l: f64,
    pub test: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tract {
    pub rpm: f64,
    pub sos: f64,
    pub stns: Vec<Stn>,
    pub od: f64,
    pub stem: f64,
    pub throat: f64,
    pub seat_a: f64,
    pub cd: f64,
    pub k_calc: f64,
    pub k_theo: f64,
    pub lifts: Vec<Lift>,
}

#[derive(Clone, Debug, Default)]
pub struct StnOut {
    pub ded: f64,
    pub net: f64,
    pub csa: f64,
    pub per: f64,
    pub dh: f64,
    pub vel: f64,
    pub mach: f64,
}

#[derive(Clone, Debug, Default)]
pub struct LiftOut {
    pub curtain: f64,
    pub throat: f64,
    pub calc: f64,
    pub min: f64,
    pub theo: f64,
    pub cd: Option<f64>,
    pub d_calc: Option<f64>,
    pub d_theo: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct TractOut {
    pub stns: Vec<StnOut>,
    pub len: f64,
    pub min: f64,
    pub max: f64,
    pub taper: f64,
    pub choke: f64,
    pub net_throat: f64,
    pub angle: f64,
    pub rate: f64,
    pub dh_avg: f64,
    pub csa_avg: f64,
    pub mach_avg: f64,
    pub pa: f64,
    pub mps: f64,
    pub lifts: Vec<LiftOut>,
}

impl Default for Tract {
    fn default() -> Self {
        let rows: [(f64, &str, f64, f64); 25] = [
            (0.0, "Bellmouth", 2.5, 0.5),
            (0.5, "Entry", 2.4, 0.4),
            (1.0, "Runner", 2.3, 0.3),
            (1.5, "Runner", 2.2, 0.3),
            (2.0, "Runner", 2.1, 0.3),
            (2.5, "Runner", 2.0, 0.2),
            (3.0, "Runner", 1.9, 0.2),
            (3.5, "Runner", 1.9, 0.2),
            (4.0, "Runner", 1.8, 0.2),
            (4.5, "Runner", 1.8, 0.2),
            (5.0, "Runner", 1.7, 0.2),
            (5.5, "Runner", 1.7, 0.2),
            (6.0, "Runner", 1.6, 0.2),
            (6.5, "Runner", 1.6, 0.2),
            (7.0, "Runner", 1.5, 0.2),
            (7.5, "Runner", 1.5, 0.2),
            (8.0, "Runner", 1.5, 0.2),
            (8.5, "Port Entry", 1.4, 0.2),
            (9.0, "Port", 1.4, 0.2),
            (9.5, "Port", 1.4, 0.2),
            (10.0, "Short Turn", 1.3, 0.2),
            (10.5, "Short Turn", 1.3, 0.2),
            (11.0, "Bowl", 1.4, 0.3),
            (11.5, "Throat", 1.2, 0.1),
            (12.0, "Valve Seat", 1.3, 0.1),
        ];
        Self {
            rpm: 9000.0,
            sos: 1125.0,
            stns: rows
                .iter()
                .map(|&(x, t, s, r)| Stn { x, tag: t.into(), h: s, w: s, r: [r; 4], ovr: None })
                .collect(),
            od: 1.772,
            stem: 0.217,
            throat: 1.568,
            seat_a: 45.0,
            cd: 0.6,
            k_calc: 137.4,
            k_theo: 136.5,
            lifts: (1..=12).map(|i| Lift { l: i as f64 * 0.05, test: None }).collect(),
        }
    }
}

impl Tract {
    // pa: piston area in², mps: mean piston speed ft/s at self.rpm
    pub fn run(&self, pa: f64, mps: f64) -> TractOut {
        let stns: Vec<StnOut> = self
            .stns
            .iter()
            .map(|s| {
                let ded = s.r.iter().map(|r| r * r).sum::<f64>() * (1.0 - PI / 4.0);
                let net = s.h * s.w - ded;
                let csa = s.ovr.unwrap_or(net);
                let per = 2.0 * (s.h + s.w) - s.r.iter().sum::<f64>() * (2.0 - PI / 2.0);
                let dh = if per > 0.0 { 4.0 * csa / per } else { 0.0 };
                let vel = if csa > 0.0 { mps * pa / csa } else { 0.0 };
                let mach = if self.sos > 0.0 { vel / self.sos } else { 0.0 };
                StnOut { ded, net, csa, per, dh, vel, mach }
            })
            .collect();

        let n = stns.len().max(1) as f64;
        let len = self.stns.iter().map(|s| s.x).fold(0.0, f64::max);
        let min = stns.iter().map(|s| s.csa).fold(f64::INFINITY, f64::min);
        let max = stns.iter().map(|s| s.csa).fold(0.0, f64::max);
        let min = if min.is_finite() { min } else { 0.0 };
        let taper = if max > 0.0 { (max - min) / max } else { 0.0 };
        let choke = stns.iter().position(|s| s.csa == min).map(|i| self.stns[i].x).unwrap_or(0.0);
        let net_throat = PI * ((self.od / 2.0).powi(2) - (self.stem / 2.0).powi(2));
        let angle = if len > 0.0 { ((max / PI).sqrt() - (min / PI).sqrt()).atan2(len).to_degrees() * 2.0 } else { 0.0 };

        let ca = self.seat_a.to_radians().cos();
        let throat = PI / 4.0 * (self.throat.powi(2) - self.stem.powi(2));
        let lifts = self
            .lifts
            .iter()
            .map(|l| {
                let curtain = PI * self.od * l.l * ca;
                let calc = self.cd * curtain.min(throat) * self.k_calc;
                let min = curtain.min(net_throat);
                let theo = min * self.k_theo;
                let t = l.test.filter(|v| *v > 0.0);
                LiftOut {
                    curtain,
                    throat,
                    calc,
                    min,
                    theo,
                    cd: t.map(|v| v / theo),
                    d_calc: t.map(|v| (v - calc) / calc),
                    d_theo: t.map(|v| (v - theo) / theo),
                }
            })
            .collect();

        TractOut {
            len,
            min,
            max,
            taper,
            choke,
            net_throat,
            angle,
            rate: if len > 0.0 { taper / len } else { 0.0 },
            dh_avg: stns.iter().map(|s| s.dh).sum::<f64>() / n,
            csa_avg: stns.iter().map(|s| s.csa).sum::<f64>() / n,
            mach_avg: stns.iter().map(|s| s.mach).sum::<f64>() / n,
            pa,
            mps,
            stns,
            lifts,
        }
    }
}
