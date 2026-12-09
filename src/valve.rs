use crate::units::{Dim, Len};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mat {
    Ti,
    Inconel,
    Stainless,
}

impl Mat {
    pub const ALL: [Mat; 3] = [Mat::Ti, Mat::Inconel, Mat::Stainless];

    // g/mm³
    pub fn rho(self) -> f64 {
        match self {
            Mat::Ti => 0.0045,
            Mat::Inconel => 0.0082,
            Mat::Stainless => 0.0079,
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Mat::Ti => "Titanium",
            Mat::Inconel => "Inconel",
            Mat::Stainless => "Stainless",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Valve {
    pub oal: Dim,
    pub head: Dim,
    pub stem: Dim,
    pub tip: Dim,
    pub groove: Dim,
    pub cutl: Dim,
    pub cutd: Dim,
    pub dishd: Dim,
    pub dishh: Dim,
    pub rad: Dim,
    pub margin: Dim,
    pub seatw: Dim,
    pub backw: Dim,
    pub seat_a: f64,
    pub back_a: f64,
    pub back_a2: f64,
    pub mat: Mat,
    pub ret: f64,
    pub locks: f64,
    pub ovr: f64,
    pub use_ovr: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    In,
    Ex,
}

#[derive(Clone, Debug, Default)]
pub struct Part {
    pub name: &'static str,
    pub add: bool,
    pub v: f64,
}

#[derive(Clone, Debug, Default)]
pub struct ValveOut {
    pub parts: Vec<Part>,
    pub vol: f64,
    pub calc: f64,
    pub mass: f64,
    pub total: f64,
}

impl Valve {
    pub fn intake() -> Self {
        let i = |v| Dim::new(v, Len::In);
        Self {
            oal: i(3.916),
            head: i(1.195),
            stem: i(0.215),
            tip: i(5.0),
            groove: i(0.035),
            cutl: i(2.8),
            cutd: i(0.234),
            dishd: i(0.515),
            dishh: i(0.03),
            rad: i(0.25),
            margin: i(0.08),
            seatw: i(0.115),
            backw: i(0.0),
            seat_a: 45.0,
            back_a: 30.0,
            back_a2: 30.0,
            mat: Mat::Ti,
            ret: 5.0,
            locks: 5.0,
            ovr: 136.4,
            use_ovr: false,
        }
    }

    pub fn exhaust() -> Self {
        let m = |v| Dim::new(v, Len::Mm);
        let i = |v| Dim::new(v, Len::In);
        Self {
            oal: m(180.0),
            head: m(45.0),
            stem: m(5.5),
            tip: m(5.0),
            groove: m(1.0),
            cutl: m(20.0),
            cutd: m(5.0),
            dishd: m(32.0),
            dishh: m(3.0),
            rad: i(0.25),
            margin: m(2.0),
            seatw: i(0.04),
            backw: i(0.06),
            seat_a: 45.0,
            back_a: 30.0,
            back_a2: 10.0,
            mat: Mat::Ti,
            ret: 5.0,
            locks: 5.0,
            ovr: 44.0,
            use_ovr: false,
        }
    }

    pub fn run(&self, side: Side) -> ValveOut {
        let parts = match side {
            Side::In => self.parts_in(),
            Side::Ex => self.parts_ex(),
        };
        let vol: f64 = parts.iter().map(|p| if p.add { p.v } else { -p.v }).sum();
        let calc = vol * self.mat.rho();
        let mass = if self.use_ovr { self.ovr } else { calc };
        ValveOut { parts, vol, calc, mass, total: mass + self.ret + self.locks }
    }

    fn parts_in(&self) -> Vec<Part> {
        let (head, margin, sw, bw) = (self.head.mm(), self.margin.mm(), self.seatw.mm(), self.backw.mm());
        let (stem, r, oal) = (self.stem.mm(), self.rad.mm(), self.oal.mm());
        let (cl, cd, g) = (self.cutl.mm(), self.cutd.mm(), self.groove.mm());
        let (a1, a2) = (self.back_a.to_radians(), self.back_a2.to_radians());
        let (c45, s45) = (45f64.to_radians().cos(), 45f64.to_radians().sin());

        let ds = head - 2.0 * sw * c45;
        let db = ds - 2.0 * bw * a1.cos();
        let dt = stem + 2.0 * r * (1.0 - a2.sin());
        let frust = |h: f64, a: f64, b: f64| PI * h / 12.0 * (a * a + a * b + b * b);
        let h2 = (db - dt) / 2.0 * a2.tan();
        let r0 = stem / 2.0 + r;
        // cad stackup calibration
        let stem_l = oal - (margin + sw * s45 + bw * a1.sin() + h2 + r * a2.cos() + cl + 1.00605728);

        vec![
            Part { name: "Margin rim", add: true, v: PI * (head / 2.0).powi(2) * margin },
            Part { name: "45° seat", add: true, v: frust(sw * s45, head, ds) },
            Part { name: "Back cut 1", add: true, v: frust(bw * a1.sin(), ds, db) },
            Part { name: "Back cut 2", add: true, v: frust(h2, db, dt) },
            Part {
                name: "Underhead fillet",
                add: true,
                v: PI * (r0 * r0 * (r * a2.cos()) - r0 * r * r * (PI / 2.0 - a2 + a2.sin() * a2.cos())
                    + r.powi(3) * a2.cos() * (1.0 - a2.cos().powi(2) / 3.0)),
            },
            Part { name: "Dish", add: false, v: self.dish() },
            Part { name: "Stem", add: true, v: PI * (stem / 2.0).powi(2) * stem_l },
            Part { name: "Keeper tip", add: true, v: PI * (cd / 2.0).powi(2) * cl },
            Part {
                name: "Lock groove",
                add: false,
                v: 2.0 * PI * (cd / 2.0 - 4.0 * g / (3.0 * PI)) * (PI * g * g / 2.0),
            },
            Part { name: "Edge breaks", add: false, v: 0.0 },
        ]
    }

    fn parts_ex(&self) -> Vec<Part> {
        let (head, margin, sw) = (self.head.mm(), self.margin.mm(), self.seatw.mm());
        let (stem, oal) = (self.stem.mm(), self.oal.mm());
        let (cl, cd, g) = (self.cutl.mm(), self.cutd.mm(), self.groove.mm());
        let a1 = self.back_a.to_radians();
        let (c45, s45) = (45f64.to_radians().cos(), 45f64.to_radians().sin());

        let ds = head - 2.0 * sw * c45;
        let hb = (ds - stem) / 2.0 * a1.tan();
        let frust = |h: f64, a: f64, b: f64| PI * h / 12.0 * (a * a + a * b + b * b);
        let stem_l = oal - (margin + sw * s45 + hb) - cl;

        vec![
            Part { name: "Margin rim", add: true, v: PI * (head / 2.0).powi(2) * margin },
            Part { name: "45° seat", add: true, v: frust(sw * s45, head, ds) },
            Part { name: "Back cut", add: true, v: frust(hb, ds, stem) },
            Part { name: "Dish", add: false, v: self.dish() },
            Part { name: "Stem", add: true, v: PI * (stem / 2.0).powi(2) * stem_l },
            Part { name: "Keeper tip", add: true, v: PI * (cd / 2.0).powi(2) * cl },
            Part { name: "Lock groove", add: false, v: (PI * g * g / 2.0) * (PI * cd) },
        ]
    }

    fn dish(&self) -> f64 {
        let (h, d) = (self.dishh.mm(), self.dishd.mm());
        PI * h / 6.0 * (3.0 * (d / 2.0).powi(2) + h * h)
    }

    pub fn fusion(&self) -> String {
        let rows: [(&str, &str, f64, &str); 16] = [
            ("oal", "mm", self.oal.mm(), "Overall valve length"),
            ("head_dia", "mm", self.head.mm(), "Valve head diameter"),
            ("margin", "mm", self.margin.mm(), "Valve margin thickness"),
            ("tip_length", "mm", self.tip.mm(), "Stem tip length"),
            ("radius", "mm", self.rad.mm(), "Underhead fillet radius"),
            ("seat_angle", "deg", self.seat_a, "Valve seat face angle"),
            ("back_angle", "deg", self.back_a, "Valve back cut angle"),
            ("back_angle_2", "deg", self.back_a2, "Valve secondary back angle"),
            ("seat_width", "mm", self.seatw.mm(), "Valve seat width"),
            ("back_width", "mm", self.backw.mm(), "Valve back cut width"),
            ("dish_dia", "mm", self.dishd.mm(), "Combustion face dish diameter"),
            ("dish_depth", "mm", self.dishh.mm(), "Combustion face dish depth"),
            ("groove_radius", "mm", self.groove.mm(), "Keeper groove radius"),
            ("cut_length", "mm", self.cutl.mm(), "Tip cut length"),
            ("cut_dia", "mm", self.cutd.mm(), "Tip cut diameter"),
            ("stem_dia", "mm", self.stem.mm(), "Valve stem guide diameter"),
        ];
        let mut s = String::from("Name,Unit,Expression,Value,Comments,Favorite\n");
        for (n, u, v, c) in rows {
            let x = format!("{:.6}", v);
            let x = x.trim_end_matches('0').trim_end_matches('.');
            s += &format!("{n},{u},{x} {u},{x},{c},false\n");
        }
        s
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Seat {
    pub oal: Dim,
    pub head: Dim,
    pub margin: Dim,
    pub tip: Dim,
    pub rad: Dim,
    pub seat_a: f64,
    pub back_a: f64,
    pub back_a2: f64,
    pub seatw: Dim,
    pub backw: Dim,
    pub dishd: Dim,
    pub dishh: Dim,
    pub groove: Dim,
    pub cutl: Dim,
    pub cutd: Dim,
    pub stem: Dim,
    pub mat: Mat,
}

impl Seat {
    pub fn intake() -> Self {
        let i = |v| Dim::new(v, Len::In);
        Self {
            oal: i(4.875),
            head: i(2.0),
            margin: i(0.03),
            tip: Dim::new(5.0, Len::Mm),
            rad: i(0.25),
            seat_a: 45.0,
            back_a: 30.0,
            back_a2: 15.0,
            seatw: i(0.08),
            backw: i(0.075),
            dishd: i(1.8),
            dishh: i(0.075),
            groove: i(0.085),
            cutl: i(0.125),
            cutd: i(0.33),
            stem: i(0.311),
            mat: Mat::Stainless,
        }
    }

    pub fn exhaust() -> Self {
        let m = |v| Dim::new(v, Len::Mm);
        let i = |v| Dim::new(v, Len::In);
        Self {
            oal: m(180.0),
            head: m(45.0),
            margin: m(2.0),
            tip: m(5.0),
            rad: i(0.25),
            seat_a: 45.0,
            back_a: 30.0,
            back_a2: 10.0,
            seatw: i(0.04),
            backw: i(0.06),
            dishd: m(32.0),
            dishh: m(3.0),
            groove: m(1.0),
            cutl: m(20.0),
            cutd: m(5.0),
            stem: m(5.5),
            mat: Mat::Ti,
        }
    }
}
