use crate::block::Block;
use crate::cam::{dur, hermite, Cam};
use crate::dyno::{Dyno, Eng};
use crate::port::Port;
use crate::pulse::Pulse;
use crate::tract::Tract;
use crate::valve::{Side, Valve};

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1e-9), "{a} vs {b}");
}

#[test]
fn block_matches_sheet() {
    let o = Block::default().run();
    near(o.disp / 61.0237441, 8.170129962, 1e-6);
    near(o.cr, 13.0, 1e-6);
    near(o.deck, 6.0, 1e-9);
    near(o.sug.bore, 4.257869722, 1e-6);
    near(o.sug.stroke, 3.212923188, 1e-6);
    near(o.sug.gthk, 0.1018679585, 1e-6);
    near(o.sug.chamber * 16.387064, 57.0, 1e-6);
    assert!((o.sug.piston).abs() < 1e-6);
    near(o.sug.bspace, 4.7, 1e-9);
}

#[test]
fn valves_match_sheet() {
    let i = Valve::intake().run(Side::In);
    near(i.vol, 6472.895766, 1e-5);
    near(i.calc, 29.12803095, 1e-5);
    let e = Valve::exhaust().run(Side::Ex);
    near(e.vol, 13145.92565, 1e-5);
    near(e.calc, 59.15666543, 1e-5);
}

#[test]
fn tract_matches_sheet() {
    let o = Tract::default().run(9.21, 73.82);
    near(o.stns[0].csa, 6.035398163, 1e-8);
    near(o.stns[0].dh, 2.640851936, 1e-8);
    near(o.stns[0].vel, 112.6491048, 1e-8);
    near(o.stns[23].mach, 0.4221971561, 1e-8);
    near(o.net_throat, 2.429154053, 1e-8);
    near(o.min, 1.431415927, 1e-8);
    near(o.choke, 11.5, 1e-9);
    near(o.lifts[0].calc, 16.22581724, 1e-8);
    near(o.lifts[11].calc, 156.1426098, 1e-8);
    near(o.lifts[11].theo, 322.3906918, 1e-8);
}

#[test]
fn pulse_matches_sheet() {
    let t = Tract::default().run(9.21, 73.82);
    let p = Pulse::default().run(t.len, t.dh_avg, t.csa_avg, 27.21, t.mach_avg);
    near(p.c_fts, 1143.985428, 1e-8);
    near(p.leff, 12.53483817, 1e-8);
    near(p.hz, 204.8917744, 1e-8);
    near(p.h_rpm, 6146.753232, 1e-8);
    near(p.h2, 11864.38178, 1e-8);
    near(p.ve, 1.009067972, 1e-8);
}

#[test]
fn dyno_matches_sheet() {
    // the sheet looked up 112.649 (a velocity) as runner csa; feed it back to check the curve math
    let t = Tract::default().run(9.21, 73.82);
    let p = Pulse::default().run(t.len, t.dh_avg, t.csa_avg, 27.21, t.mach_avg);
    let e = Eng { bore: 3.4252, stroke: 2.9528, cid: 326.5, swept_cc: 445.85, min_csa: 112.6491048 };
    let o = Dyno::default().run(&e, &p, 1.4, 0.8);
    assert_eq!(o.rows.len(), 17);
    near(o.rows[0].ve, 0.850018645, 1e-8);
    near(o.rows[0].hp, 129.8609205, 1e-8);
    near(o.rows[8].hp, 402.2750247, 1e-8);
    near(o.rows[12].hp, 434.4397722, 1e-8);
    near(o.rows[16].tq, 204.9379003, 1e-8);
    near(o.rows[16].fuel, 0.04765883266, 1e-8);
}

#[test]
fn cam_math() {
    let c = Cam::intake().run(1.195);
    near(c.max_mm, 0.6, 1e-12);
    near(c.net_mm[13], 0.045, 1e-12);
    // grid points reproduce the table
    for i in 0..72 {
        near(hermite(&c.mm, i as f64 * 5.0) + 1e-12, c.mm[i] + 1e-12, 1e-9);
    }
    assert_eq!(c.cl, Some(85.0));
    let mut e = vec![0.0; 72];
    e[10] = 0.1;
    e[11] = 0.1;
    // opens 47.5, closes 57.5 at 0.05 -> 10 cam deg -> 20 crank
    near(dur(&e, 0.05), 20.0, 1e-9);
}

#[test]
fn port_gas_speed() {
    let o = Port::default().run(3.937, 3.385);
    near(o.mps, 86.50555556, 1e-8);
    near(o.pa, 12.17367565, 1e-8);
    near(o.va, 3.515475533, 1e-8);
}

#[test]
fn versions() {
    use crate::upd::newer;
    assert!(newer("v0.2.0", "0.1.0"));
    assert!(newer("v1.0.0", "0.9.9"));
    assert!(newer("0.10.0", "0.9.0"));
    assert!(!newer("v0.2.0", "0.2.0"));
    assert!(!newer("v0.1.9", "0.2.0"));
    assert!(!newer("", "0.2.0"));
}
