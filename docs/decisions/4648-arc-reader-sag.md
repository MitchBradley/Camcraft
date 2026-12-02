## #4648 - The move comparison reads an arc move by a sagitta limit

**Decided.** The motion-level move comparison
(`crates/motion/tests/kernel_laws/move_compare.rs`) reads an arc move
as chords whose sagitta is at most `TOL / 10` (0.001 mm). Before, it
used one chord for each 10 degrees, at any radius.

**Why.** The place gap of the island pocket with Auto was 0.0456 mm,
over `TOL` (0.01 mm). The kernel cuts the ring round the island
(radius 12 mm) as two arcs. The old planner cuts it as one arc and fine
polygon chords. The two cuts are on the same circle. The gap was the
sagitta of a 10-degree chord at radius 12 mm: 12 x (1 - cos 5 degrees)
= 0.0457 mm. The reader measured its own chords, not the cuts. With
the sagitta limit, the gap is 0.0017 mm. So the issue's "place gap of
the same ring" (chord points or start point) was a reader artifact,
not a kernel defect. No kernel code changes.

**Considered and dropped.**
- Raise `TOL` for rings with arcs. Dropped: it loosens the law for all
  rings and hides a true chord error of the same size.
- Make the kernel chord its arcs like the old planner. Dropped: the
  kernel output is nearer to the true circle than the old output.
- A smaller fixed angle step. Dropped: the error still grows with the
  radius. A sagitta limit holds at each radius.

**Cost to change later.** One constant (`ARC_SAG`) in the test reader.
A finer reader can only make a gap smaller where the two cuts are on
the same curve. It makes a true difference more exact, not smaller.

**Open on #4648.** Round a part (disc, dog bone), the kernel rings stop
at the stock edge, and the old rings run on into the air as whole
rings. The known-fail test keeps its marker for these cases.
