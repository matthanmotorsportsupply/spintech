use crate::block::{area, Block, BlockOut};
use crate::cam::{lsa, Cam, CamOut};
use crate::dyno::{Dyno, DynoOut, Eng};
use crate::port::{Port, PortOut};
use crate::pulse::{Pulse, PulseOut};
use crate::tract::{Tract, TractOut};
use crate::units::CC_PER_CID;
use crate::valve::{Seat, Side, Valve, ValveOut};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Proj {
    pub name: String,
    pub block: Block,
    pub dyno: Dyno,
    pub pulse: Pulse,
    pub tract: Tract,
    pub vin: Valve,
    pub vex: Valve,
    pub sin: Seat,
    pub sex: Seat,
    pub cin: Cam,
    pub cex: Cam,
    pub port: Port,
}

impl Default for Proj {
    fn default() -> Self {
        Self {
            name: "Untitled".into(),
            block: Block::default(),
            dyno: Dyno::default(),
            pulse: Pulse::default(),
            tract: Tract::default(),
            vin: Valve::intake(),
            vex: Valve::exhaust(),
            sin: Seat::intake(),
            sex: Seat::exhaust(),
            cin: Cam::intake(),
            cex: Cam::exhaust(),
            port: Port::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Out {
    pub block: BlockOut,
    pub tract: TractOut,
    pub pulse: PulseOut,
    pub dyno: DynoOut,
    pub vin: ValveOut,
    pub vex: ValveOut,
    pub cin: CamOut,
    pub cex: CamOut,
    pub lsa: Option<f64>,
    pub port: PortOut,
}

impl Proj {
    pub fn run(&self) -> Out {
        let b = &self.block;
        let block = b.run();
        let (bore, stroke) = (b.bore.inch(), b.stroke.inch());
        let pa = area(bore);
        let tract = self.tract.run(pa, stroke * self.tract.rpm / 360.0);
        let pulse = self.pulse.run(tract.len, tract.dh_avg, tract.csa_avg, block.per, tract.mach_avg);
        let eng = Eng { bore, stroke, cid: block.disp, swept_cc: block.per * CC_PER_CID, min_csa: tract.min };
        let dyno = self.dyno.run(&eng, &pulse, self.pulse.gamma, self.pulse.trap);
        let cin = self.cin.run(self.vin.head.inch());
        let cex = self.cex.run(self.vex.head.inch());
        Out {
            lsa: lsa(cin.cl, cex.cl),
            block,
            port: self.port.run(bore, stroke),
            vin: self.vin.run(Side::In),
            vex: self.vex.run(Side::Ex),
            tract,
            pulse,
            dyno,
            cin,
            cex,
        }
    }
}
