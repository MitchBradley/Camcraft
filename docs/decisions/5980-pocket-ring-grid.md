## #5980 - 2D Pocket: a dense ring family no longer costs rings squared

**What was decided.** The slow step of the fuzz case is the waterline ring
plan (`waterscan::waterline_passes`) and the arc crossing law
(`arc_cross::crossing_arcs`), not a hang. Optimal load 0.4 % of a 0.1 mm
tool is a 0.4 um step. On the 40 mm pocket of the case that gives about
21 000 ring loops and 1.28 km of feed (181 021 moves). Phase 2 of the ring
chain tested each join chord against every segment of every ring and
against every chord of its own chain, so its cost grew with the square of
the ring count (8.3 s of 12 s in a release build). The crossing law binned
each feed chord by its bounding box, so each long diagonal ring edge filled
a rectangle of cells that every arc chord in it had to test (3.5 s).

The fix is a broad phase only, `machining2d/seg_grid.rs`. A uniform grid
bins each segment column by column. Join chords are tested against the
rings and the chain's own chords through it. The candidate scan reads only
the contiguous run of neighbouring offsets, and the cross-chain sweep skips
a chain's own run. `crossing_arcs` bins with the same column cover. Each
candidate is still judged by the old predicate, so the output is the same
to the bit: move hashes before and after are equal for loads 0.004 and 0.04
(Offset rings) and 0.3 (Adaptive). The case runs in 1.7 s instead of
11.4-12 s (release, loaded host).

**Why.** This is the smallest change that removes the quadratic terms and
leaves no output to re-prove. The pin is a work count, not a wall clock: a
`cfg(test)` counter of the segments that `chord_crosses_path` judges. A
600-ring family takes under 40 tests per segment with the grid, and
1 437 965 for 3 620 segments (about 400 per segment) without it.

**Dropped.** A minimum absolute step (refuse a step below the 1 um posting
lattice). That would change which inputs post, and it needs its own issue
and review. A finer cell size for `crossing_arcs`: tried, slower. A
sparse grid: not needed at this size.

**Left.** The rest is still superlinear, about 3.3x per halving of the
step, because the rings stay denser than the grid's cells in
`crossing_arcs`. The output itself also grows as the inverse of the step.
Cost to change later: none, because the grid is internal and has no output
effect.
