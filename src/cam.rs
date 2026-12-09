use crate::units::Len;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const PTS: usize = 72;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cam {
    pub lift: Vec<f64>,
    pub u: Len,
    pub adv: f64,
    pub rocker: f64,
    pub vvt: Vec<(f64, f64)>,
    pub rpm: f64,
    pub probe: f64,
}

#[derive(Clone, Debug, Default)]
pub struct CamOut {
    pub mm: Vec<f64>,
    pub inch: Vec<f64>,
    pub net_mm: Vec<f64>,
    pub gross: Vec<f64>,
    pub net: Vec<f64>,
    pub max_mm: f64,
    pub max_in: f64,
    pub adv_dur: f64,
    pub dur50: f64,
    pub cl: Option<f64>,
    pub vvt: f64,
    pub probe: f64,
    pub probe_vvt: f64,
    pub curtain: f64,
    pub curtain_vvt: f64,
}

fn vvt_table() -> Vec<(f64, f64)> {
    (1..=20).map(|i| (i as f64 * 1000.0, 0.0)).collect()
}

impl Cam {
    pub fn intake() -> Self {
        let mut lift = vec![0.0; PTS];
        for (d, v) in [(60, 0.05), (65, 0.09), (70, 0.1), (75, 0.15), (80, 0.6), (85, 0.6), (90, 0.6), (95, 0.05)] {
            lift[d / 5] = v;
        }
        Self { lift, u: Len::Mm, adv: 0.0, rocker: 0.5, vvt: vvt_table(), rpm: 3000.0, probe: 57.0 }
    }

    pub fn exhaust() -> Self {
        Self { lift: vec![0.0; PTS], u: Len::Mm, adv: 0.0, rocker: 1.0, vvt: vvt_table(), rpm: 3000.0, probe: 57.0 }
    }

    // exact match or next smaller rpm
    pub fn vvt_at(&self, rpm: f64) -> f64 {
        self.vvt
            .iter()
            .filter(|(r, _)| *r <= rpm)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|v| v.1)
            .unwrap_or(0.0)
    }

    pub fn run(&self, head_in: f64) -> CamOut {
        let mm: Vec<f64> = self.lift.iter().map(|v| crate::units::len(*v, self.u, Len::Mm)).collect();
        let inch: Vec<f64> = mm.iter().map(|v| v / 25.4).collect();
        let vvt = self.vvt_at(self.rpm);
        let tot = self.adv + vvt;

        let net_mm = (0..PTS).map(|i| hermite(&mm, i as f64 * 5.0 + tot) * self.rocker).collect();
        let gross = (0..=360).map(|d| hermite(&inch, d as f64)).collect();
        let net = (0..=360).map(|d| hermite(&inch, d as f64 + tot) * self.rocker).collect();

        let max_mm = mm.iter().cloned().fold(0.0, f64::max);
        let max_in = inch.iter().cloned().fold(0.0, f64::max);
        let cl = if max_in > 0.0 {
            let hits: Vec<f64> = (0..PTS).filter(|&i| inch[i] == max_in).map(|i| i as f64 * 5.0).collect();
            Some(hits.iter().sum::<f64>() / hits.len() as f64)
        } else {
            None
        };

        let probe = hermite(&inch, self.probe + self.adv) * self.rocker;
        let probe_vvt = hermite(&inch, self.probe + tot) * self.rocker;
        let ca = |l: f64| if l <= 0.0 { 0.0 } else { PI * head_in * l };

        CamOut {
            adv_dur: dur(&inch, 0.006),
            dur50: dur(&inch, 0.05),
            mm,
            inch,
            net_mm,
            gross,
            net,
            max_mm,
            max_in,
            cl,
            vvt,
            probe,
            probe_vvt,
            curtain: ca(probe),
            curtain_vvt: ca(probe_vvt),
        }
    }
}

pub fn lsa(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    Some((a? + b?) / 2.0)
}

// periodic monotone cubic hermite on the 5° grid
pub fn hermite(y: &[f64], deg: f64) -> f64 {
    let n = y.len();
    let d = deg.rem_euclid(360.0);
    let i = (d / 5.0).floor() as usize % n;
    let t = d / 5.0 - (d / 5.0).floor();
    let (y0, y1, y2, y3) = (y[(i + n - 1) % n], y[i], y[(i + 1) % n], y[(i + 2) % n]);
    let (d0, d1, d2) = (y1 - y0, y2 - y1, y3 - y2);
    let m = |a: f64, b: f64| if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) };
    let (m1, m2) = (m(d0, d1), m(d1, d2));
    let (t2, t3) = (t * t, t * t * t);
    let v = (2.0 * t3 - 3.0 * t2 + 1.0) * y1 + (t3 - 2.0 * t2 + t) * m1 + (-2.0 * t3 + 3.0 * t2) * y2 + (t3 - t2) * m2;
    v.max(0.0)
}

// crank degrees between first opening and last closing crossing of `th` inches
pub fn dur(e: &[f64], th: f64) -> f64 {
    if e.iter().cloned().fold(0.0, f64::max) < th {
        return 0.0;
    }
    let n = e.len();
    let op = (0..n - 1).find(|&k| e[k] < th && e[k + 1] >= th);
    let cl = (0..n - 1).rev().find(|&k| e[k] >= th && e[k + 1] < th);
    match (op, cl) {
        (Some(o), Some(c)) => {
            let a = o as f64 * 5.0 + 5.0 * (th - e[o]) / (e[o + 1] - e[o]);
            let b = c as f64 * 5.0 + 5.0 * (e[c] - th) / (e[c] - e[c + 1]);
            ((2.0 * (b - a).rem_euclid(360.0)) * 100.0).round() / 100.0
        }
        _ => 0.0,
    }
}
