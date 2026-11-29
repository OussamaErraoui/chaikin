# Chaikin Curve Animator

An interactive demo of the [Chaikin subdivision algorithm](https://www.cs.unc.edu/~dm/UNC/COMP258/LECTURES/Chaikin.pdf) built with Rust and [macroquad](https://macroquad.rs).

Click to place control points, then watch them smooth into a curve through 7 iterations of corner-cutting.

## Controls

| Key / Action | Effect |
|---|---|
| **Left click** | Place a control point |
| **Enter** | Start the animation (requires ≥ 3 points) |
| **R** | Reset — clear all points |
| **Escape** | Quit |

## How it works

Each animation step applies one round of Chaikin's corner-cutting: every segment is replaced by two new points at the ¼ and ¾ positions, progressively smoothing the polyline into a quadratic B-spline. All 8 steps (original + 7 subdivisions) are precomputed upfront and replayed at 0.5 s per frame.

## Run

```bash
cargo run
```

## Project layout

```
src/
├── main.rs       # entry point, event loop
├── points.rs     # Point type
├── algo.rs       # chaikin() and generate_steps()
├── animation.rs  # Animator — lifecycle, update, playback
├── input.rs      # mouse input handling
├── rendere.rs    # drawing helpers (macroquad)
└── test.rs       # unit tests for algo + animator
```
