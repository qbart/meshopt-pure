# 19 — Voxel remesher (`src/remesher.cpp`, experimental)

| C | Rust |
|---|---|
| `meshopt_RemeshShell`, `meshopt_RemeshSolve` | `REMESH_SHELL`, `REMESH_SOLVE` |
| `meshopt_RemeshSmooth`, `meshopt_RemeshThicken` (post-1.3 `master`, `c7d40a1`) | `REMESH_SMOOTH`, `REMESH_THICKEN` |
| `meshopt_RemeshInternalDebug` | `REMESH_INTERNAL_DEBUG` (`#[doc(hidden)]`) |
| `meshopt_remesh` | `remesh(destination: Option<&mut [f32]>, max_triangle_count, indices, index_count, positions, vertex_count, stride, resolution, options) -> Result<usize>` |

- Static-initialized triangle tables (`buildRemeshTables`) → lazily built once via `std::sync::OnceLock` (safe, thread-safe).
- Grid/rowmap/voxel arrays live in a `Grid` struct; `voxel_index` replaces the C `rowmap[row] + grid[idx] - 1` lookups.
- `NULL` destination → `None` (counting mode, `max_triangle_count` must be 0).
- Smooth/thicken: `polygonize` also records the voxel of each output corner (`ids`, only allocated for these options);
  `smooth` and `thicken` use a `Patch` scratch array per voxel, as in C++. `emitVertex` returns the voxel index; when
  C++ would assert (no voxel at the corner), the Rust version returns 0.
- No C tests; sanity test in `tests/remesher.rs`; diff-tested bit-identical (resolutions 4/16/64/129 × all options, full and truncated output).
  Smooth/thicken at `c7d40a1`: 960 cases bit-identical (pirate, wavy grid, double-sided sheets, triangle soups;
  resolutions 8/16/33/64/128; all 16 option combinations; full and truncated output); golden hashes for a
  double-sided tent and a cube in `tests/remesher.rs`.
