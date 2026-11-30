//! #4801 / #4852: the kernel spiral of Offset rings (constant engagement)
//! on the two lobes and a neck of the pathkernel laws (`load_stage.rs`,
//! "two lobes and a neck"; swept as `load_spiral.rs` does: ring step 2,
//! the stock box 80 x 50). The last spiral ends on the seam of the wall
//! ring, so that the join onto the wall ring has no length. At the loads
//! 0.35 and 0.45 it does not (#4852): the two lobes have no joined level,
//! and a stay-down link of 1.4 mm and 1.6 mm goes through the band of the
//! wall ring. The other checks of that sweep are in `camcraft-pathkernel`
//! (`load_spiral`); this pin is here because the gate reads known-fail
//! markers only in the `kernel`, `motion` and `app` crates.

use camcraft_pathkernel::guide::{Curve, Family, GuideChoice, GuidePlanner, RingPlanner, RingRef, RingsChoice};
use camcraft_pathkernel::load::{LoadControl, LoadPlanner, LoadStage, Reach, StockRead};
use camcraft_pathkernel::order::{OrderChoice, OrderPlanner, OrderStage};
use camcraft_pathkernel::{Bounds, Loop, MaterialSide, Point2, Region, Selection, ToolShape, WorkPlane, region};

/// The stock: the material is in the stock box, read point by point.
struct Stock(Region);

impl StockRead for Stock {
    fn material_at(&self, p: Point2) -> Option<bool> {
        Some(self.0.contains(p))
    }
    fn boundary(&self) -> Vec<&Loop> {
        self.0.loops().iter().collect()
    }
}

fn p(x: f64, y: f64) -> Point2 {
    Point2::new(x, y)
}

/// The cuts of the controlled set of the two lobes (two 20 x 20 lobes and
/// a neck 12 x 6, tool radius 2) at the load `load`: the spirals, then the
/// wall ring.
fn lobe_cuts(load: f64) -> Vec<Curve> {
    let outline = vec![
        p(-26.0, -10.0),
        p(-6.0, -10.0),
        p(-6.0, -3.0),
        p(6.0, -3.0),
        p(6.0, -10.0),
        p(26.0, -10.0),
        p(26.0, 10.0),
        p(6.0, 10.0),
        p(6.0, 3.0),
        p(-6.0, 3.0),
        p(-6.0, 10.0),
        p(-26.0, 10.0),
    ];
    let sel = Selection::face(outline, vec![]).unwrap();
    let b = Bounds::new(None, Region::empty(), 0.0, -5.0).unwrap();
    let tool = ToolShape::disc(2.0, 0.0, true, 30.0).unwrap();
    let r = region(&sel, MaterialSide::Inside, &b, WorkPlane::setup_xy(0.0).unwrap(), tool, 0.0).unwrap();
    let g = GuideChoice::Rings(RingsChoice::new(RingRef::Boundary, 0.0, 2.0, None, None).unwrap());
    let set = RingPlanner.guide(&r, &g, 1e-3).unwrap().out().unwrap().clone();
    let ordered = OrderStage.order(set, &r, &OrderChoice::default(), None).unwrap().out().unwrap().clone();
    let stock = Region::new(vec![Loop::new(vec![p(-40.0, -25.0), p(40.0, -25.0), p(40.0, 25.0), p(-40.0, 25.0)]).unwrap()]).unwrap();
    let lc = LoadControl::constant(load, Reach::Rings).unwrap();
    let v = LoadStage::new(load).unwrap().control(ordered, &r, &Stock(stock), &lc, 2.0).unwrap();
    assert!(v.postable(), "two lobes at load {load}: the operation is complete");
    v.out().unwrap().set().curves().to_vec()
}

/// The distance from the end of the last spiral to the seam of the wall
/// ring (the last cut, a closed ring).
fn seam_gap(load: f64) -> f64 {
    let cuts = lobe_cuts(load);
    let (wall, spiral) = cuts.split_last().unwrap();
    assert!(wall.closed() && wall.family() == Family::Ring, "two lobes at load {load}: the last cut is the wall ring");
    let end = spiral.last().unwrap().pts().last().unwrap().at();
    let seam = wall.pts()[0].at();
    let gap = (end.x - seam.x).hypot(end.y - seam.y);
    eprintln!("two lobes at load {load}: {} spiral(s), the end {end:?}, the seam {seam:?}, the gap {gap:.3} mm", spiral.len());
    gap
}

/// At a load with a joined level the last spiral ends on the seam: the
/// same pipeline as the known-fail pin below, read where it holds.
#[test]
fn k3_the_two_lobes_end_on_the_seam_of_the_wall_ring_at_0_4() {
    assert!(seam_gap(0.4) <= 1e-6, "two lobes at load 0.4: the last spiral ends on the seam of the wall ring");
}

#[test]
#[ignore = "known-fail #4852 | kernel_laws | k3_lobe_join::k3_the_two_lobes_end_on_the_seam_of_the_wall_ring_at_0_35_and_0_45 | two lobes: the last spiral ends on the seam of the wall ring"]
fn k3_the_two_lobes_end_on_the_seam_of_the_wall_ring_at_0_35_and_0_45() {
    let gaps: Vec<(f64, f64)> = [0.35, 0.45].into_iter().map(|l| (l, seam_gap(l))).collect();
    // known-fail-assert
    assert!(gaps.iter().all(|(_, g)| *g <= 1e-6), "two lobes: the last spiral ends on the seam of the wall ring (load, gap in mm): {gaps:?}");
}
