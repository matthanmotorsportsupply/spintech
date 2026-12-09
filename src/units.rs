use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Len {
    In,
    Mm,
    Cm,
    Ft,
}

impl Len {
    pub const ALL: [Len; 4] = [Len::In, Len::Mm, Len::Cm, Len::Ft];

    pub fn per_in(self) -> f64 {
        match self {
            Len::In => 1.0,
            Len::Mm => 25.4,
            Len::Cm => 2.54,
            Len::Ft => 1.0 / 12.0,
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Len::In => "in",
            Len::Mm => "mm",
            Len::Cm => "cm",
            Len::Ft => "ft",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Vol {
    Cid,
    Cc,
    L,
}

pub const CC_PER_CID: f64 = 16.387064;

impl Vol {
    pub const ALL: [Vol; 3] = [Vol::Cid, Vol::Cc, Vol::L];

    pub fn per_cid(self) -> f64 {
        match self {
            Vol::Cid => 1.0,
            Vol::Cc => CC_PER_CID,
            Vol::L => CC_PER_CID / 1000.0,
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Vol::Cid => "ci",
            Vol::Cc => "cc",
            Vol::L => "L",
        }
    }
}

pub fn len(v: f64, a: Len, b: Len) -> f64 {
    v / a.per_in() * b.per_in()
}

pub fn vol(v: f64, a: Vol, b: Vol) -> f64 {
    v / a.per_cid() * b.per_cid()
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Dim {
    pub v: f64,
    pub u: Len,
}

impl Dim {
    pub fn new(v: f64, u: Len) -> Self {
        Self { v, u }
    }
    pub fn inch(&self) -> f64 {
        len(self.v, self.u, Len::In)
    }
    pub fn mm(&self) -> f64 {
        len(self.v, self.u, Len::Mm)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Cap {
    pub v: f64,
    pub u: Vol,
}

impl Cap {
    pub fn new(v: f64, u: Vol) -> Self {
        Self { v, u }
    }
    pub fn cid(&self) -> f64 {
        vol(self.v, self.u, Vol::Cid)
    }
}
