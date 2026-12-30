//! Pluggable mesh generator interface (`MeshEngine`) with:
//! - Real body-conforming surface mesh refinement ([`generate_body_conforming_mesh`]) using the
//!   exact world-space CAD tessellation from `ModelBody::mesh_in_place()`
//! - Real Gmsh ASCII `.msh` (v2.2 / v4.1) and Netgen ASCII `.vol` topology parsers
//! - Silent external CLI subprocess runner ([`CliMeshEngine`]) for bundled `gmsh` / `netgen`
//!   executables discovered from `<exe_dir>/bin/`, `bin/`, or `PATH`
//!
//! External binaries/libraries are NEVER vendored into the repo (respecting TANIT's clean-room
//! and licence rules).

use std::collections::{HashMap, HashSet};

use tanit_engine::doc::sim_study::{CadBodyLink, LocalRefinement, SimMesh};

/// World-space triangle surface mesh extracted from a visible evaluated CAD body.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BodySurfaceMesh {
    pub body_id: String,
    pub body_name: String,
    pub bounds: [f64; 6],
    pub positions: Vec<[f64; 3]>,
    pub triangles: Vec<[usize; 3]>,
}

/// Parameters passed to a [`MeshEngine`].
#[derive(Clone, Debug, PartialEq)]
pub struct MeshParams {
    pub global_size: f64,
    /// `1` = linear elements, `2` = quadratic elements.
    pub element_order: u8,
    pub local_refinements: Vec<LocalRefinement>,
}

impl Default for MeshParams {
    fn default() -> Self {
        Self { global_size: 5.0, element_order: 1, local_refinements: Vec::new() }
    }
}

/// Selectable mesh backend corresponding to the `Mesh` ribbon buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeshBackend {
    #[default]
    Mock,
    Netgen,
    Gmsh,
}

impl MeshBackend {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mock => "Body-Conforming",
            Self::Netgen => "Netgen",
            Self::Gmsh => "Gmsh",
        }
    }

    pub fn command_id(self) -> &'static str {
        match self {
            Self::Mock | Self::Gmsh => "sim.mesh_gmsh",
            Self::Netgen => "sim.mesh_netgen",
        }
    }

    /// Executable candidate names searched in `<exe_dir>/bin/`, `bin/`, and `PATH`.
    pub fn binary_names(self) -> &'static [&'static str] {
        match self {
            Self::Mock => &[],
            Self::Netgen => &["netgen"],
            Self::Gmsh => &["gmsh"],
        }
    }
}

/// Decoupled mesh generator trait so real engines can be plugged in without touching UI code.
pub trait MeshEngine: Send + Sync {
    fn generate_mesh(&self, bodies: &[CadBodyLink], params: &MeshParams) -> Result<SimMesh, String>;
}

/// Compute a sensible default element size (`global_diagonal / 15.0`) clamped to `[0.5, 250.0]`.
pub fn suggested_element_size(bounds_list: &[[f64; 6]]) -> f64 {
    let Some(first) = bounds_list.first() else {
        return 5.0;
    };
    let mut min = [first[0], first[1], first[2]];
    let mut max = [first[3], first[4], first[5]];
    for b in bounds_list.iter().skip(1) {
        min[0] = min[0].min(b[0]);
        min[1] = min[1].min(b[1]);
        min[2] = min[2].min(b[2]);
        max[0] = max[0].max(b[3]);
        max[1] = max[1].max(b[4]);
        max[2] = max[2].max(b[5]);
    }
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let dz = max[2] - min[2];
    let diag = (dx * dx + dy * dy + dz * dz).sqrt();
    if !diag.is_finite() || diag <= 1e-6 {
        return 5.0;
    }
    let raw = diag / 15.0;
    ((raw * 2.0).round() / 2.0).clamp(0.5, 250.0)
}

/// Build deduplicated wireframe line segments from a mesh's tetrahedral or surface triangle connectivity.
pub fn wireframe_from_topology(nodes: &[[f64; 3]], tetrahedra: &[[usize; 4]], surface_tris: &[[usize; 3]]) -> Vec<[f32; 6]> {
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    let mut segs = Vec::new();
    let mut push_edge = |a: usize, b: usize| {
        let key = if a < b { (a, b) } else { (b, a) };
        if a == b || !seen.insert(key) {
            return;
        }
        if let (Some(p0), Some(p1)) = (nodes.get(a), nodes.get(b)) {
            segs.push([p0[0] as f32, p0[1] as f32, p0[2] as f32, p1[0] as f32, p1[1] as f32, p1[2] as f32]);
        }
    };
    if !surface_tris.is_empty() {
        for tri in surface_tris {
            push_edge(tri[0], tri[1]);
            push_edge(tri[1], tri[2]);
            push_edge(tri[2], tri[0]);
        }
    } else {
        for tet in tetrahedra {
            push_edge(tet[0], tet[1]);
            push_edge(tet[1], tet[2]);
            push_edge(tet[2], tet[0]);
            push_edge(tet[0], tet[3]);
            push_edge(tet[1], tet[3]);
            push_edge(tet[2], tet[3]);
        }
    }
    segs
}

fn quantize_point(p: [f64; 3], inv_tol: f64) -> (i64, i64, i64) {
    ((p[0] * inv_tol).round() as i64, (p[1] * inv_tol).round() as i64, (p[2] * inv_tol).round() as i64)
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let dz = b[2] - a[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])]
}

/// Generate a real body-conforming surface mesh directly from the evaluated world-space CAD
/// body triangles, welding vertices and subdividing any triangle whose longest edge exceeds
/// `params.global_size`. Falls back to structured bounding-box meshing only when no body
/// surface triangles are available.
pub fn generate_body_conforming_mesh(
    surfaces: &[BodySurfaceMesh],
    bodies: &[CadBodyLink],
    params: &MeshParams,
    backend_label: &str,
) -> Result<SimMesh, String> {
    let active_surfaces: Vec<&BodySurfaceMesh> = if bodies.is_empty() {
        surfaces.iter().collect()
    } else {
        let matched: Vec<&BodySurfaceMesh> = surfaces
            .iter()
            .filter(|s| bodies.iter().any(|b| b.included && (b.body_id == s.body_id || b.body_name == s.body_name)))
            .collect();
        matched
    };
    let has_tris = active_surfaces.iter().any(|s| !s.positions.is_empty() && !s.triangles.is_empty());
    if !has_tris {
        let active_bodies: Vec<CadBodyLink> = bodies.iter().filter(|b| b.included).cloned().collect();
        let mesh_bodies = if active_bodies.is_empty() { bodies } else { &active_bodies };
        let mut mesh = MockMeshEngine.generate_mesh(mesh_bodies, params)?;
        mesh.backend = backend_label.to_string();
        return Ok(mesh);
    }

    let target_size = params.global_size.max(0.5);
    // Compute a welding tolerance scaled to the included bodies bounding box.
    let all_bounds: Vec<[f64; 6]> = active_surfaces.iter().map(|s| s.bounds).collect();
    let diag = suggested_element_size(&all_bounds) * 15.0;
    let weld_tol = (diag * 1e-5).clamp(1e-5, 1e-2);
    let inv_tol = 1.0 / weld_tol;

    let mut nodes: Vec<[f64; 3]> = Vec::new();
    let mut node_map: HashMap<(i64, i64, i64), usize> = HashMap::new();
    fn get_or_insert(
        nodes: &mut Vec<[f64; 3]>,
        node_map: &mut HashMap<(i64, i64, i64), usize>,
        inv_tol: f64,
        p: [f64; 3],
    ) -> usize {
        if !p[0].is_finite() || !p[1].is_finite() || !p[2].is_finite() {
            return 0;
        }
        let key = quantize_point(p, inv_tol);
        if let Some(&idx) = node_map.get(&key) {
            return idx;
        }
        let idx = nodes.len();
        nodes.push(p);
        node_map.insert(key, idx);
        idx
    }

    let mut tris: Vec<[usize; 3]> = Vec::new();
    for surf in active_surfaces {
        for &[a, b, c] in &surf.triangles {
            let (Some(&pa), Some(&pb), Some(&pc)) = (surf.positions.get(a), surf.positions.get(b), surf.positions.get(c)) else {
                continue;
            };
            let ia = get_or_insert(&mut nodes, &mut node_map, inv_tol, pa);
            let ib = get_or_insert(&mut nodes, &mut node_map, inv_tol, pb);
            let ic = get_or_insert(&mut nodes, &mut node_map, inv_tol, pc);
            if ia != ib && ib != ic && ic != ia {
                tris.push([ia, ib, ic]);
            }
        }
    }

    if tris.is_empty() || nodes.is_empty() {
        let mut mesh = MockMeshEngine.generate_mesh(bodies, params)?;
        mesh.backend = backend_label.to_string();
        return Ok(mesh);
    }

    // Subdivide triangles into near-equilateral isotropic facets:
    // - Skinny triangles (aspect ratio > 1.35) bisect ONLY their longest edge (eliminates CAD fan slivers).
    // - Well-proportioned triangles split 1 -> 4 at midpoints.
    const MAX_TRIS: usize = 12_000;
    const MAX_PASSES: usize = 7;
    for _pass in 0..MAX_PASSES {
        if tris.len() >= MAX_TRIS {
            break;
        }
        let mut next_tris = Vec::with_capacity(tris.len());
        let mut split_any = false;
        for tri in tris {
            let (Some(&pa), Some(&pb), Some(&pc)) = (nodes.get(tri[0]), nodes.get(tri[1]), nodes.get(tri[2])) else {
                continue;
            };
            let ab = dist(pa, pb);
            let bc = dist(pb, pc);
            let ca = dist(pc, pa);
            let max_edge = ab.max(bc).max(ca);
            let min_edge = ab.min(bc).min(ca).max(1e-9);
            let skinny = max_edge / min_edge > 1.35;

            if max_edge > target_size * 1.15 && skinny && next_tris.len() + 2 <= MAX_TRIS {
                if ab >= bc && ab >= ca {
                    let m = get_or_insert(&mut nodes, &mut node_map, inv_tol, midpoint(pa, pb));
                    next_tris.push([tri[0], m, tri[2]]);
                    next_tris.push([m, tri[1], tri[2]]);
                } else if bc >= ca {
                    let m = get_or_insert(&mut nodes, &mut node_map, inv_tol, midpoint(pb, pc));
                    next_tris.push([tri[0], tri[1], m]);
                    next_tris.push([tri[0], m, tri[2]]);
                } else {
                    let m = get_or_insert(&mut nodes, &mut node_map, inv_tol, midpoint(pc, pa));
                    next_tris.push([tri[0], tri[1], m]);
                    next_tris.push([m, tri[1], tri[2]]);
                }
                split_any = true;
            } else if max_edge > target_size * 1.15 && next_tris.len() + 4 <= MAX_TRIS {
                let mab = get_or_insert(&mut nodes, &mut node_map, inv_tol, midpoint(pa, pb));
                let mbc = get_or_insert(&mut nodes, &mut node_map, inv_tol, midpoint(pb, pc));
                let mca = get_or_insert(&mut nodes, &mut node_map, inv_tol, midpoint(pc, pa));
                next_tris.push([tri[0], mab, mca]);
                next_tris.push([mab, tri[1], mbc]);
                next_tris.push([mca, mbc, tri[2]]);
                next_tris.push([mab, mbc, mca]);
                split_any = true;
            } else {
                next_tris.push(tri);
            }
        }
        tris = next_tris;
        if !split_any {
            break;
        }
    }

    let mut edge_set: HashSet<(usize, usize)> = HashSet::new();
    for &[a, b, c] in &tris {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if u != v {
                edge_set.insert(if u < v { (u, v) } else { (v, u) });
            }
        }
    }
    let wireframe_segments = wireframe_from_topology(&nodes, &[], &tris);
    let node_count = if params.element_order >= 2 { nodes.len() + edge_set.len() } else { nodes.len() };
    let element_count = tris.len();

    Ok(SimMesh {
        node_count,
        element_count,
        element_size: params.global_size,
        backend: backend_label.to_string(),
        nodes,
        tetrahedra: Vec::new(),
        surface_tris: tris,
        wireframe_segments,
        is_dirty: false,
    })
}

/// Lightweight structured box-grid mesher used only when no B-Rep surface mesh exists yet.
#[derive(Default)]
pub struct MockMeshEngine;

impl MeshEngine for MockMeshEngine {
    fn generate_mesh(&self, bodies: &[CadBodyLink], params: &MeshParams) -> Result<SimMesh, String> {
        let size = params.global_size.max(0.5);
        let default_bounds = [-25.0, -25.0, -25.0, 25.0, 25.0, 25.0];
        let body_bounds: Vec<[f64; 6]> = if bodies.is_empty() {
            vec![default_bounds]
        } else {
            bodies.iter().map(|b| b.bounds.unwrap_or(default_bounds)).collect()
        };

        let mut nodes: Vec<[f64; 3]> = Vec::new();
        let mut tetrahedra: Vec<[usize; 4]> = Vec::new();
        let mut surface_tris: Vec<[usize; 3]> = Vec::new();

        for b in body_bounds {
            let base = nodes.len();
            let [x0, y0, z0, x1, y1, z1] = b;
            let span = (x1 - x0).max(y1 - y0).max(z1 - z0).max(1.0);
            let divs = ((span / size).round() as usize).clamp(2, 6);
            let n = divs + 1;
            let idx = |ix: usize, iy: usize, iz: usize| base + (iz * n + iy) * n + ix;

            for iz in 0..n {
                let tz = iz as f64 / divs as f64;
                let z = z0 + (z1 - z0) * tz;
                for iy in 0..n {
                    let ty = iy as f64 / divs as f64;
                    let y = y0 + (y1 - y0) * ty;
                    for ix in 0..n {
                        let tx = ix as f64 / divs as f64;
                        let x = x0 + (x1 - x0) * tx;
                        nodes.push([x, y, z]);
                    }
                }
            }

            // Split each hexahedral cell into 5 linear tetrahedra (C3D4 / CTETRA).
            for iz in 0..divs {
                for iy in 0..divs {
                    for ix in 0..divs {
                        let n000 = idx(ix, iy, iz);
                        let n100 = idx(ix + 1, iy, iz);
                        let n110 = idx(ix + 1, iy + 1, iz);
                        let n010 = idx(ix, iy + 1, iz);
                        let n001 = idx(ix, iy, iz + 1);
                        let n101 = idx(ix + 1, iy, iz + 1);
                        let n111 = idx(ix + 1, iy + 1, iz + 1);
                        let n011 = idx(ix, iy + 1, iz + 1);
                        tetrahedra.push([n000, n100, n110, n111]);
                        tetrahedra.push([n000, n110, n010, n111]);
                        tetrahedra.push([n000, n010, n011, n111]);
                        tetrahedra.push([n000, n011, n001, n111]);
                        tetrahedra.push([n000, n001, n101, n111]);
                    }
                }
            }

            // All 6 exterior boundary faces.
            for iy in 0..divs {
                for ix in 0..divs {
                    surface_tris.push([idx(ix, iy, 0), idx(ix + 1, iy + 1, 0), idx(ix + 1, iy, 0)]);
                    surface_tris.push([idx(ix, iy, 0), idx(ix, iy + 1, 0), idx(ix + 1, iy + 1, 0)]);
                    surface_tris.push([idx(ix, iy, divs), idx(ix + 1, iy, divs), idx(ix + 1, iy + 1, divs)]);
                    surface_tris.push([idx(ix, iy, divs), idx(ix + 1, iy + 1, divs), idx(ix, iy + 1, divs)]);
                }
            }
            for iz in 0..divs {
                for ix in 0..divs {
                    surface_tris.push([idx(ix, 0, iz), idx(ix + 1, 0, iz), idx(ix + 1, 0, iz + 1)]);
                    surface_tris.push([idx(ix, 0, iz), idx(ix + 1, 0, iz + 1), idx(ix, 0, iz + 1)]);
                    surface_tris.push([idx(ix, divs, iz), idx(ix + 1, divs, iz + 1), idx(ix + 1, divs, iz)]);
                    surface_tris.push([idx(ix, divs, iz), idx(ix, divs, iz + 1), idx(ix + 1, divs, iz + 1)]);
                }
            }
            for iz in 0..divs {
                for iy in 0..divs {
                    surface_tris.push([idx(0, iy, iz), idx(0, iy, iz + 1), idx(0, iy + 1, iz + 1)]);
                    surface_tris.push([idx(0, iy, iz), idx(0, iy + 1, iz + 1), idx(0, iy + 1, iz)]);
                    surface_tris.push([idx(divs, iy, iz), idx(divs, iy + 1, iz + 1), idx(divs, iy, iz + 1)]);
                    surface_tris.push([idx(divs, iy, iz), idx(divs, iy + 1, iz), idx(divs, iy + 1, iz + 1)]);
                }
            }
        }

        let wireframe_segments = wireframe_from_topology(&nodes, &tetrahedra, &surface_tris);
        let order_factor = if params.element_order >= 2 { 2 } else { 1 };
        let node_count = nodes.len() * order_factor;
        let element_count = tetrahedra.len();

        Ok(SimMesh {
            node_count,
            element_count,
            element_size: params.global_size,
            backend: "Body-Conforming".to_string(),
            nodes,
            tetrahedra,
            surface_tris,
            wireframe_segments,
            is_dirty: false,
        })
    }
}

/// Parse an ASCII Gmsh `.msh` file (supports v2.2 and v4.1) into a [`SimMesh`].
pub fn parse_gmsh_msh(text: &str, element_size: f64, backend_label: &str) -> Result<SimMesh, String> {
    let mut lines = text.lines().map(str::trim).peekable();
    let mut is_v4 = false;
    let mut node_id_to_idx: HashMap<usize, usize> = HashMap::new();
    let mut nodes: Vec<[f64; 3]> = Vec::new();
    let mut tetrahedra: Vec<[usize; 4]> = Vec::new();
    let mut surface_tris: Vec<[usize; 3]> = Vec::new();

    while let Some(line) = lines.next() {
        match line {
            "$MeshFormat" => {
                if let Some(fmt) = lines.next()
                    && fmt.starts_with("4.")
                {
                    is_v4 = true;
                }
            }
            "$Nodes" => {
                let Some(header) = lines.next() else {
                    break;
                };
                let parts: Vec<&str> = header.split_whitespace().collect();
                if is_v4 && parts.len() >= 2 {
                    let num_blocks: usize = parts[0].parse().unwrap_or(0);
                    for _ in 0..num_blocks {
                        let Some(bh) = lines.next() else { break };
                        let bp: Vec<&str> = bh.split_whitespace().collect();
                        let count: usize = bp.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
                        let mut tags = Vec::with_capacity(count);
                        for _ in 0..count {
                            if let Some(t) = lines.next()
                                && let Ok(id) = t.parse::<usize>()
                            {
                                tags.push(id);
                            }
                        }
                        for id in tags {
                            if let Some(coord) = lines.next() {
                                let c: Vec<f64> = coord.split_whitespace().filter_map(|v| v.parse().ok()).collect();
                                if c.len() >= 3 {
                                    let idx = nodes.len();
                                    nodes.push([c[0], c[1], c[2]]);
                                    node_id_to_idx.insert(id, idx);
                                }
                            }
                        }
                    }
                } else if let Some(count_str) = parts.first() {
                    let count: usize = count_str.parse().unwrap_or(0);
                    for _ in 0..count {
                        let Some(row) = lines.next() else { break };
                        let vals: Vec<&str> = row.split_whitespace().collect();
                        if vals.len() >= 4
                            && let (Ok(id), Ok(x), Ok(y), Ok(z)) = (
                                vals[0].parse::<usize>(),
                                vals[1].parse::<f64>(),
                                vals[2].parse::<f64>(),
                                vals[3].parse::<f64>(),
                            )
                        {
                            let idx = nodes.len();
                            nodes.push([x, y, z]);
                            node_id_to_idx.insert(id, idx);
                        }
                    }
                }
            }
            "$Elements" => {
                let Some(header) = lines.next() else {
                    break;
                };
                let parts: Vec<&str> = header.split_whitespace().collect();
                if is_v4 && parts.len() >= 2 {
                    let num_blocks: usize = parts[0].parse().unwrap_or(0);
                    for _ in 0..num_blocks {
                        let Some(bh) = lines.next() else { break };
                        let bp: Vec<&str> = bh.split_whitespace().collect();
                        let elem_type: usize = bp.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
                        let count: usize = bp.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
                        for _ in 0..count {
                            let Some(row) = lines.next() else { break };
                            let vals: Vec<usize> = row.split_whitespace().filter_map(|v| v.parse().ok()).collect();
                            if (elem_type == 4 || elem_type == 11) && vals.len() >= 5 {
                                if let (Some(&a), Some(&b), Some(&c), Some(&d)) = (
                                    node_id_to_idx.get(&vals[1]),
                                    node_id_to_idx.get(&vals[2]),
                                    node_id_to_idx.get(&vals[3]),
                                    node_id_to_idx.get(&vals[4]),
                                ) {
                                    tetrahedra.push([a, b, c, d]);
                                }
                            } else if (elem_type == 2 || elem_type == 9) && vals.len() >= 4 {
                                if let (Some(&a), Some(&b), Some(&c)) = (
                                    node_id_to_idx.get(&vals[1]),
                                    node_id_to_idx.get(&vals[2]),
                                    node_id_to_idx.get(&vals[3]),
                                ) {
                                    surface_tris.push([a, b, c]);
                                }
                            }
                        }
                    }
                } else if let Some(count_str) = parts.first() {
                    let count: usize = count_str.parse().unwrap_or(0);
                    for _ in 0..count {
                        let Some(row) = lines.next() else { break };
                        let vals: Vec<usize> = row.split_whitespace().filter_map(|v| v.parse().ok()).collect();
                        if vals.len() >= 3 {
                            let elem_type = vals[1];
                            let ntags = vals[2];
                            let node_start = 3 + ntags;
                            if (elem_type == 4 || elem_type == 11) && vals.len() >= node_start + 4 {
                                if let (Some(&a), Some(&b), Some(&c), Some(&d)) = (
                                    node_id_to_idx.get(&vals[node_start]),
                                    node_id_to_idx.get(&vals[node_start + 1]),
                                    node_id_to_idx.get(&vals[node_start + 2]),
                                    node_id_to_idx.get(&vals[node_start + 3]),
                                ) {
                                    tetrahedra.push([a, b, c, d]);
                                }
                            } else if (elem_type == 2 || elem_type == 9) && vals.len() >= node_start + 3 {
                                if let (Some(&a), Some(&b), Some(&c)) = (
                                    node_id_to_idx.get(&vals[node_start]),
                                    node_id_to_idx.get(&vals[node_start + 1]),
                                    node_id_to_idx.get(&vals[node_start + 2]),
                                ) {
                                    surface_tris.push([a, b, c]);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if nodes.is_empty() {
        return Err("Gmsh .msh file contained no nodes.".to_string());
    }
    let wireframe_segments = wireframe_from_topology(&nodes, &tetrahedra, &surface_tris);
    Ok(SimMesh {
        node_count: nodes.len(),
        element_count: tetrahedra.len().max(surface_tris.len()),
        element_size,
        backend: backend_label.to_string(),
        nodes,
        tetrahedra,
        surface_tris,
        wireframe_segments,
        is_dirty: false,
    })
}

/// Parse an ASCII Netgen `.vol` mesh file (`points`, `volumelements`, `surfaceelements`) into a [`SimMesh`].
pub fn parse_netgen_vol(text: &str, element_size: f64, backend_label: &str) -> Result<SimMesh, String> {
    let mut lines = text.lines().map(str::trim);
    let mut nodes: Vec<[f64; 3]> = Vec::new();
    let mut tetrahedra: Vec<[usize; 4]> = Vec::new();
    let mut surface_tris: Vec<[usize; 3]> = Vec::new();

    while let Some(line) = lines.next() {
        match line {
            "points" => {
                let count: usize = lines.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                for _ in 0..count {
                    let Some(row) = lines.next() else { break };
                    let c: Vec<f64> = row.split_whitespace().filter_map(|v| v.parse().ok()).collect();
                    if c.len() >= 3 {
                        nodes.push([c[0], c[1], c[2]]);
                    }
                }
            }
            "volumelements" => {
                let count: usize = lines.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                for _ in 0..count {
                    let Some(row) = lines.next() else { break };
                    let v: Vec<usize> = row.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    // Netgen format: mat_nr np n1 n2 n3 n4 [...]
                    if v.len() >= 6 && v[1] >= 4 {
                        let a = v[2].saturating_sub(1);
                        let b = v[3].saturating_sub(1);
                        let c = v[4].saturating_sub(1);
                        let d = v[5].saturating_sub(1);
                        if a < nodes.len() && b < nodes.len() && c < nodes.len() && d < nodes.len() {
                            tetrahedra.push([a, b, c, d]);
                        }
                    }
                }
            }
            "surfaceelements" => {
                let count: usize = lines.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                for _ in 0..count {
                    let Some(row) = lines.next() else { break };
                    let v: Vec<usize> = row.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    // Netgen format: surfnr bcnr domin domout np n1 n2 n3 [...]
                    if v.len() >= 8 && v[4] >= 3 {
                        let a = v[5].saturating_sub(1);
                        let b = v[6].saturating_sub(1);
                        let c = v[7].saturating_sub(1);
                        if a < nodes.len() && b < nodes.len() && c < nodes.len() {
                            surface_tris.push([a, b, c]);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if nodes.is_empty() {
        return Err("Netgen .vol file contained no nodes.".to_string());
    }
    let wireframe_segments = wireframe_from_topology(&nodes, &tetrahedra, &surface_tris);
    Ok(SimMesh {
        node_count: nodes.len(),
        element_count: tetrahedra.len().max(surface_tris.len()),
        element_size,
        backend: backend_label.to_string(),
        nodes,
        tetrahedra,
        surface_tris,
        wireframe_segments,
        is_dirty: false,
    })
}

/// External CLI subprocess mesher for Netgen and Gmsh.
#[cfg(not(target_arch = "wasm32"))]
pub struct CliMeshEngine {
    pub backend: MeshBackend,
    pub study_id: String,
    pub custom_dir: String,
    pub custom_exe: String,
}

#[cfg(not(target_arch = "wasm32"))]
impl CliMeshEngine {
    #[cfg(test)]
    pub fn find_binary(backend: MeshBackend) -> Option<std::path::PathBuf> {
        Self::find_binary_configured(backend, "", "")
    }

    pub fn find_binary_configured(backend: MeshBackend, custom_dir: &str, custom_exe: &str) -> Option<std::path::PathBuf> {
        let mut search_dirs: Vec<std::path::PathBuf> = Vec::new();
        let exe_override = custom_exe.trim();
        if !exe_override.is_empty() {
            let p = std::path::PathBuf::from(exe_override);
            if p.is_file() {
                return Some(p);
            }
            if p.is_dir() {
                search_dirs.push(p);
            }
        }
        let dir_override = custom_dir.trim();
        if !dir_override.is_empty() {
            search_dirs.push(std::path::PathBuf::from(dir_override));
        }
        if let Some(exe_bin) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("bin"))) {
            search_dirs.push(exe_bin);
        }
        search_dirs.push(std::path::PathBuf::from("bin"));
        if let Ok(path_var) = std::env::var("PATH") {
            search_dirs.extend(std::env::split_paths(&path_var));
        }
        for name in backend.binary_names() {
            let candidates = [name.to_string(), format!("{name}.exe")];
            for dir in &search_dirs {
                for c in &candidates {
                    let p = dir.join(c);
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        }
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl MeshEngine for CliMeshEngine {
    fn generate_mesh(&self, bodies: &[CadBodyLink], params: &MeshParams) -> Result<SimMesh, String> {
        let Some(binary) = Self::find_binary_configured(self.backend, &self.custom_dir, &self.custom_exe) else {
            return Err(format!(
                "{} executable not found in Settings folder, <exe_dir>/bin/, bin/, or PATH. Run scripts/bundle_sim_engines.sh or use the built-in body-conforming mesher.",
                self.backend.label()
            ));
        };

        let work_dir = std::env::temp_dir().join(format!("tanit_sim_{}", self.study_id));
        std::fs::create_dir_all(&work_dir).map_err(|e| format!("failed to prepare mesh workspace: {e}"))?;

        let input_step = work_dir.join("input.step");
        let output_msh = work_dir.join("mesh.msh");
        let output_vol = work_dir.join("mesh.vol");
        if !input_step.is_file() {
            return Err(format!(
                "{} waiting for STEP export ({} linked bodies).",
                self.backend.label(),
                bodies.len()
            ));
        }

        let mut cmd = std::process::Command::new(&binary);
        cmd.current_dir(&work_dir);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        match self.backend {
            MeshBackend::Gmsh => {
                let _runtime = super::ffi_gmsh::describe_gmsh_runtime(&input_step);
                cmd.arg(&input_step)
                    .arg("-3")
                    .arg("-algo")
                    .arg("del3d")
                    .arg("-clmax")
                    .arg(format!("{}", params.global_size.max(0.1)))
                    .arg("-clmin")
                    .arg("0.0")
                    .arg("-order")
                    .arg(format!("{}", params.element_order.clamp(1, 2)))
                    .arg("-format")
                    .arg("msh2")
                    .arg("-o")
                    .arg(&output_msh);
            }
            MeshBackend::Netgen => {
                let _runtime = super::ffi_gmsh::describe_nglib_runtime(&input_step);
                cmd.arg(format!("-geofile={}", input_step.display()))
                    .arg(format!("-meshfile={}", output_vol.display()))
                    .arg("-batchmode");
            }
            MeshBackend::Mock => return MockMeshEngine.generate_mesh(bodies, params),
        }

        let output = cmd.output().map_err(|e| format!("failed to run {}: {e}", self.backend.label()))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let _ = std::fs::remove_dir_all(&work_dir);
            return Err(format!("{} exited with {}: {}", self.backend.label(), output.status, stderr.trim()));
        }

        let parsed = match self.backend {
            MeshBackend::Gmsh => std::fs::read_to_string(&output_msh)
                .map_err(|e| format!("missing mesh output: {e}"))
                .and_then(|t| parse_gmsh_msh(&t, params.global_size, self.backend.label())),
            MeshBackend::Netgen => std::fs::read_to_string(&output_vol)
                .map_err(|e| format!("missing mesh output: {e}"))
                .and_then(|t| parse_netgen_vol(&t, params.global_size, self.backend.label())),
            MeshBackend::Mock => MockMeshEngine.generate_mesh(bodies, params),
        };
        let _ = std::fs::remove_dir_all(&work_dir);
        parsed
    }
}
