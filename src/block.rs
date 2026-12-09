use crate::units::{Cap, Dim, Len, Vol};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
    pub bore: Dim,
    pub stroke: Dim,
    pub gbore: Dim,
    pub gthk: Dim,
    pub p2d: Dim,
    pub comph: Dim,
    pub pin: Dim,
    pub rod: Dim,
    pub rodj: Dim,
    pub rodjw: Dim,
    pub mainj: Dim,
    pub mainjw: Dim,
    pub bspace: Dim,
    pub chamber: Cap,
    pub piston: Cap,
    pub bank: f64,
    pub banks: u32,
    pub cyl: u32,
    pub want: Cap,
    pub want_cr: f64,
    pub deck: Dim,
}

impl Default for Block {
    fn default() -> Self {
        let i = |v| Dim::new(v, Len::In);
        Self {
            bore: i(4.6),
            stroke: i(3.75),
            gbore: i(4.63),
            gthk: i(0.1018679585),
            p2d: i(0.0),
            comph: i(0.125),
            pin: i(0.0),
            rod: i(4.0),
            rodj: i(1.0),
            rodjw: i(1.0),
            mainj: i(1.0),
            mainjw: i(1.0),
            bspace: i(1.0),
            chamber: Cap::new(57.0, Vol::Cc),
            piston: Cap::new(0.0, Vol::Cc),
            bank: 90.0,
            banks: 2,
            cyl: 8,
            want: Cap::new(7.0, Vol::L),
            want_cr: 13.0,
            deck: i(6.0),
        }
    }
}

// all lengths in inches, volumes in ci
#[derive(Clone, Debug, Default)]
pub struct Sug {
    pub bore: f64,
    pub stroke: f64,
    pub gbore: f64,
    pub gthk: f64,
    pub p2d: f64,
    pub comph: f64,
    pub rod: f64,
    pub bspace: f64,
    pub chamber: f64,
    pub piston: f64,
    pub bank: f64,
    pub banks: u32,
    pub deck: f64,
}

#[derive(Clone, Debug, Default)]
pub struct BlockOut {
    pub disp: f64,
    pub per: f64,
    pub cr: f64,
    pub deck: f64,
    pub clear: f64,
    pub sug: Sug,
}

pub fn area(d: f64) -> f64 {
    d * d * 0.7854
}

impl Block {
    pub fn run(&self) -> BlockOut {
        let n = self.cyl.max(1) as f64;
        let (bore, stroke) = (self.bore.inch(), self.stroke.inch());
        let (gb, gt, p2d) = (self.gbore.inch(), self.gthk.inch(), self.p2d.inch());
        let (ch, pv) = (self.chamber.cid(), self.piston.cid());
        let (rod, comph) = (self.rod.inch(), self.comph.inch());

        let disp = area(bore) * stroke * n;
        let per = disp / n;
        let gvol = area(gb) * gt;
        let dvol = area(bore) * p2d;
        let clear = ch + pv + gvol + dvol;
        let cr = (per + clear) / clear;
        let deck = stroke / 2.0 + rod + comph + p2d;

        let want = self.want.cid() / n;
        let tc = per / (self.want_cr - 1.0);
        let dk = self.deck.inch();

        let sug = Sug {
            bore: (want / (stroke * 0.7854)).sqrt(),
            stroke: want / area(bore),
            gbore: bore + 0.03,
            gthk: (tc - ch - pv - dvol) / area(gb),
            p2d: (tc - ch - pv - gvol) / area(bore),
            comph: dk - (stroke / 2.0 + p2d + rod),
            rod: dk - (stroke / 2.0 + p2d + comph),
            bspace: bore + 0.1,
            chamber: tc - pv - gvol - dvol,
            piston: tc - ch - gvol - dvol,
            bank: if self.banks == 1 {
                0.0
            } else if self.cyl % 3 == 0 {
                60.0
            } else {
                90.0
            },
            banks: if self.bank == 0.0 { 1 } else { 2 },
            deck: comph + stroke / 2.0 + p2d + rod,
        };

        BlockOut { disp, per, cr, deck, clear, sug }
    }
}
