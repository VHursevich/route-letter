# Route letter

A walker faces north. `R8, R4, R4, R8` ends at (4, 4) and passes through (4, 0) twice. Checking just the turns misses that second visit.

```rust
use route_letter::walk;
let trip = walk("R8, R4, R4, R8").unwrap();
assert_eq!(trip.repeat, Some((4, 0)));
```

Each token turns left or right before advancing an unsigned number of unit blocks. East is positive x. The origin counts as visited. A million-step budget bounds the set of recorded positions. Run `cargo test`.
