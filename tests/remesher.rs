//! Sanity tests for the remesher (no 1:1 counterpart in `demo/tests.cpp`), and output hashes for the smooth/thicken
//! post-processing compared with C++ `meshopt_remesh` (oracle out of repo).

use meshoptimizer::*;

/// Unit cube made of 12 triangles.
fn cube() -> (Vec<f32>, Vec<u32>) {
    let vb: Vec<f32> = (0..8)
        .flat_map(|i| [(i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32])
        .collect();
    #[rustfmt::skip]
    let ib = vec![
        0, 2, 1, 1, 2, 3, // z=0
        4, 5, 6, 5, 7, 6, // z=1
        0, 1, 4, 1, 5, 4, // y=0
        2, 6, 3, 3, 6, 7, // y=1
        0, 4, 2, 2, 4, 6, // x=0
        1, 3, 5, 3, 7, 5, // x=1
    ];
    (vb, ib)
}

/// Double-sided folded sheet (a tent), exactly representable in f32.
fn tent(n: u32) -> (Vec<f32>, Vec<u32>) {
    let mut vb = Vec::new();
    let mut ib = Vec::new();

    for _y in 0..=n {
        for x in 0..=n {
            let fx = x as f32 / n as f32;
            vb.extend([fx, (fx - 0.5).abs() * 0.375, 0.0]);
        }
    }

    for (i, v) in vb.chunks_exact_mut(3).enumerate() {
        v[2] = (i as u32 / (n + 1)) as f32 / n as f32;
    }

    for y in 0..n {
        for x in 0..n {
            let a = y * (n + 1) + x;
            let (b, c) = (a + 1, a + n + 1);
            let d = c + 1;
            ib.extend([a, c, b, b, c, d, a, b, c, b, d, c]);
        }
    }

    (vb, ib)
}

fn remesh_hash(vb: &[f32], ib: &[u32], options: u32) -> Result<(usize, u64)> {
    let vertex_count = vb.len() / 3;
    let bound = remesh(None, 0, ib, ib.len(), vb, vertex_count, 12, 32, options)?;

    let mut out = vec![0.0f32; bound * 9];
    let count = remesh(Some(&mut out), bound, ib, ib.len(), vb, vertex_count, 12, 32, options)?;

    let h = out[..count * 9]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    Ok((count, h))
}

#[test]
fn remesh_smooth_thicken() -> Result<()> {
    let (tb, ti) = tent(16);
    let (cb, ci) = cube();

    let cases: [(&[f32], &[u32], u32, usize, u64); 10] = [
        (&tb, &ti, REMESH_SMOOTH, 3388, 0x28f5ae1e0c8a0515),
        (&tb, &ti, REMESH_THICKEN, 3388, 0x24c84822c725ce2e),
        (&tb, &ti, REMESH_SOLVE | REMESH_SMOOTH | REMESH_THICKEN, 3388, 0xceba869e1d2efd5f),
        (&tb, &ti, REMESH_SHELL | REMESH_THICKEN, 3388, 0x24c84822c725ce2e),
        (&tb, &ti, REMESH_SOLVE | REMESH_SMOOTH, 3388, 0xddf38a5ae67d0f98),
        (&cb, &ci, REMESH_SMOOTH, 10092, 0x603d461f9fc52f3a),
        (&cb, &ci, REMESH_THICKEN, 10092, 0x674e056f39920465),
        (&cb, &ci, REMESH_SOLVE | REMESH_SMOOTH | REMESH_THICKEN, 10092, 0x3505dc0bd5226c3b),
        (&cb, &ci, REMESH_SHELL | REMESH_THICKEN, 19496, 0x6141737141723f33),
        (&cb, &ci, REMESH_SOLVE | REMESH_SMOOTH, 10092, 0x3505dc0bd5226c3b),
    ];

    for (vb, ib, options, count, hash) in cases {
        assert_eq!(remesh_hash(vb, ib, options)?, (count, hash), "options {options}");
    }

    Ok(())
}

#[test]
fn remesh_cube() -> Result<()> {
    let (vb, ib) = cube();

    for options in [0, REMESH_SHELL, REMESH_SOLVE, REMESH_SMOOTH, REMESH_THICKEN] {
        let bound = remesh(None, 0, &ib, ib.len(), &vb, 8, 12, 16, options)?;
        assert!(bound > 0);

        let mut out = vec![0.0f32; bound * 9];
        let count = remesh(Some(&mut out), bound, &ib, ib.len(), &vb, 8, 12, 16, options)?;
        assert!(count <= bound);

        // all output vertices stay close to the unit cube
        for &v in &out[..count * 9] {
            assert!((-0.2..=1.2).contains(&v));
        }
    }

    assert!(remesh(None, 0, &ib, ib.len(), &vb, 8, 12, 3, 0).is_err());
    assert!(remesh(None, 1, &ib, ib.len(), &vb, 8, 12, 16, 0).is_err());
    Ok(())
}
