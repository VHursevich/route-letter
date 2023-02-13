# Route letter

You start at the white circle, facing north. Follow the [turns](examples/block.txt) to the black square. Which block do you pass twice first?

![Measured route with a 24-block loop in orange](examples/block.svg)

    $ cargo run --quiet -- trace < examples/block.txt
    72 blocks, finish (6, -2), 8 blocks from home
    first return (2, 2) at step 64, first seen at 40, loop 24 blocks

Neither visit happens at a corner. The [turn sheet](examples/legs.tsv) shows that the walker crosses (2, 2) one block into leg 9 and again five blocks into leg 12. The map circles the crossing and marks the loop in orange.

## Write a route

    printf 'R8, R4, R4, R8\n' | cargo run --quiet
    cargo run --quiet -- legs < examples/block.txt
    cargo run --quiet -- map < examples/block.txt > route.svg

Each comma-separated instruction turns left or right, then travels the given number of blocks. East is positive x, north is positive y. The origin is visited at step zero. A zero-length instruction only turns. In `R8,R0,R8`, the walker turns twice and immediately retraces the street, so the first return is at step 9.

The CLI accepts up to 4,096 instructions and 10¹⁵ blocks in 256 KiB of input. It reports argument or input errors on stderr with status 2. Distances are grid distances. The map changes grid spacing for long routes, where distinct blocks may share a pixel.

## Two ways to detect the crossing

The original `route_letter::walk` visits each block and stores a hash set. It accepts up to a million steps. The CLI uses `route_letter::survey::survey`, which keeps one segment per instruction instead.

For each new segment, skip the departure point, intersect the remaining integer interval with each earlier street and select the nearest hit in travel order. On overlapping streets the first common block depends on the direction of travel. If several old segments contain that block, take the earliest visit. Once the first return is known, subsequent instructions only extend the route.

The segment method costs quadratic time in the number of turns in the worst case and linear storage. A trillion-block straightaway occupies one segment. `cargo test --locked` compares the result with a block-by-block simulation for 7,776 short routes and reproduces both checked-in exports.
