## #4801 - The spiral sweep checks the seam and the wall join on the two lobes

**Decided.** The lobe sweeps of `crates/pathkernel/tests/laws/load_spiral.rs`
get all the checks of the other shapes: the last spiral ends on the seam of
the wall ring, and the join onto it is a stay-down link of no length. The
`Spiral::Lobes` kind, which skipped these two checks, is removed; the lobes
use `Spiral::Chains`. The checks hold at the loads 0.1, 0.15, 0.2, 0.25,
0.3, 0.4 and 0.5. At 0.35 and 0.45 they fail: the two lobes have no joined
level, and the join is a stay link of 1.4 mm and 1.6 mm through the band of
the wall ring. That breach is filed as #4852 and pinned by
`k3_two_lobes_join_the_wall_ring_with_a_link_at_0_35_and_0_45`, which
asserts the breach and fails when it is fixed.

**Why.** The skip hid the breach. A test that asserts the breach keeps it
visible in each debug gate, and it tells the fixer what to change.

**Dropped.**
- A `known-fail` marker: `xtask` reads markers only in the `kernel`,
  `motion` and `app` crates (`HEAVY_CRATES`), so a marker in
  `camcraft-pathkernel` is never checked, and its ignored test never runs.
  To add `pathkernel` there is a process change outside this issue.
- A fix of the spiral in this PR: it is a change of the spiral algorithm,
  not a one-line bug.
- To keep the lobes out of the seam check with a comment: the check
  applies, and it finds a real breach.

**Cost to change.** When #4852 is fixed, remove the pin and move 0.35 and
0.45 into `LOBE_LOADS`.
