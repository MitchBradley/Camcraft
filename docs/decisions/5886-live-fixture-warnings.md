## #5886 - the UI reads the live first-traverse verdicts

**Decided.** `State::live_warnings` is the one warning list of an operation
for the state word, the counts, the status banner, its click targets and the
Issues card checks. It is `first_traverse_effective_warnings`, the same
reading as the post gate and MCP. Each answer is kept until the document
version, the document timeline, the cached path or its cached warnings change.

**Why.** The recheck copies the stock mesh. It must not run on a still frame.

**Dropped.** A fixture and setup revision counter, as the issue suggests: no
such counter exists, and the recheck also reads the tool, the stock, the
heights, the machine and the work offset. A missed input would show a stale
safety verdict. The document version covers them all.

**Cost.** Each edit judges the shown operations again, one time each. A
narrower key can replace the version later if a large document makes this
slow.

**Not changed.** The viewport marks of warned moves and the struck-fixture
lines read the cached warnings, as before.
