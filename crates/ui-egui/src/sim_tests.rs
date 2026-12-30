#[cfg(test)]
mod tests {
    use crate::context_menu::{self, Target};
    use crate::workspace::{SimWorkspace, enter, sim_active, visible_tabs};

    #[test]
    fn sim_workspaces_have_exact_keys_titles_and_descriptions() {
        assert_eq!(SimWorkspace::ALL.len(), 6);

        let structural = SimWorkspace::Structural;
        assert_eq!(structural.key(), "structural");
        assert_eq!(structural.title(), "Structural (FEM)");
        assert_eq!(structural.badge(), "Current");
        assert_eq!(structural.description(), "Solid mechanics, stress, deformation, contact and beams/shells");
        assert_eq!(structural.default_tab(), "SIM MODEL");
        assert_eq!(
            structural.tabs(),
            &["SIM MODEL", "SIM CONSTRAINTS", "SIM LOADS", "SIM MESH", "SIM SOLVE", "SIM RESULTS", "SIM MANAGE"]
        );

        let cfd = SimWorkspace::Cfd;
        assert_eq!(cfd.key(), "cfd");
        assert_eq!(cfd.title(), "CFD (Fluid)");
        assert_eq!(cfd.description(), "Flow velocity, pressure, 1D fluid sections and flux");

        let thermal = SimWorkspace::Thermal;
        assert_eq!(thermal.key(), "thermal");
        assert_eq!(thermal.title(), "Thermal");

        let em = SimWorkspace::Em;
        assert_eq!(em.key(), "em");
        assert_eq!(em.title(), "EM (Electromagnetic)");

        let multiphysics = SimWorkspace::Multiphysics;
        assert_eq!(multiphysics.key(), "multiphysics");
        assert_eq!(multiphysics.title(), "Multiphysics / Coupled");

        let post = SimWorkspace::Post;
        assert_eq!(post.key(), "post");
        assert_eq!(post.title(), "Post / Results & Mesh Utilities");
    }

    #[test]
    fn sim_workspace_from_key_lookup() {
        for ws in SimWorkspace::ALL {
            assert_eq!(SimWorkspace::from_key(ws.key()), Some(ws));
        }
        assert_eq!(SimWorkspace::from_key("unknown"), None);
    }

    #[test]
    fn sim_workspace_entering_and_tab_visibility() {
        let mut h = crate::scenario::Harness::new();
        assert_eq!(h.app.sim_workspace, SimWorkspace::Structural);

        enter(&mut h.app, "sim:cfd").expect("enter sim:cfd");
        assert!(sim_active(&h.app));
        assert_eq!(h.app.sim_workspace, SimWorkspace::Cfd);
        assert_eq!(h.app.ui.tab, "SIM MODEL");

        let tabs = visible_tabs(&h.app);
        assert_eq!(
            tabs,
            vec!["SIM MODEL", "SIM FLOW BCS", "SIM MESH", "SIM SOLVE", "SIM RESULTS", "SIM MANAGE"]
        );

        enter(&mut h.app, "sim:multiphysics").expect("enter sim:multiphysics");
        assert_eq!(h.app.sim_workspace, SimWorkspace::Multiphysics);
        assert_eq!(h.app.ui.tab, "SIM EQUATIONS");

        let tabs = visible_tabs(&h.app);
        assert_eq!(tabs, vec!["SIM EQUATIONS", "SIM SOLVERS", "SIM JOB", "SIM MONITOR"]);
    }

    #[test]
    fn sim_commands_are_registered_and_searchable() {
        let h = crate::scenario::Harness::new();
        for cmd_id in [
            "sim.new_analysis",
            "sim.solid_material",
            "sim.fixed_bc",
            "sim.force_load",
            "sim.mesh_netgen",
            "sim.solver_elmer",
            "sim.show_result",
            "sim.purge_results",
            "sim.initial_flow_velocity",
            "sim.initial_temperature",
            "sim.em_bc",
            "sim.warp_filter",
        ] {
            assert!(tanit_engine::find_command(cmd_id).is_some(), "missing SIM command spec: {cmd_id}");
        }
        assert_eq!(h.app.sim_workspace.key(), "structural");
    }

    #[test]
    fn sim_workspace_menu_isolation() {
        let mut h = crate::scenario::Harness::new();

        // In Design mode: workspace menu contains top-level SIM item, but not the 6 sub-workspaces
        let items_design = context_menu::items(&h.app, &Target::Workspace);
        assert!(items_design.iter().any(|i| i.label == "SIM"));
        assert!(!items_design.iter().any(|i| i.label == "Structural (FEM)"));
        assert!(!items_design.iter().any(|i| i.label == "CFD (Fluid)"));

        // Switch to SIM mode
        enter(&mut h.app, "sim:structural").expect("enter sim");

        // In SIM mode: workspace menu contains exclusively the 6 SIM physics workspaces and Design
        let items_sim = context_menu::items(&h.app, &Target::Workspace);
        assert!(items_sim.iter().any(|i| i.label == "Structural (FEM)"));
        assert!(items_sim.iter().any(|i| i.label == "CFD (Fluid)"));
        assert!(items_sim.iter().any(|i| i.label == "Thermal"));
        assert!(items_sim.iter().any(|i| i.label == "EM (Electromagnetic)"));
        assert!(items_sim.iter().any(|i| i.label == "Multiphysics / Coupled"));
        assert!(items_sim.iter().any(|i| i.label == "Post / Results & Mesh Utilities"));
        assert!(items_sim.iter().any(|i| i.label == "Design"));
        assert!(!items_sim.iter().any(|i| i.label == "SIM"));
    }

    #[test]
    fn sim_icons_render_without_placeholders() {
        for cmd_id in [
            "sim.new_analysis",
            "sim.solid_material",
            "sim.fixed_bc",
            "sim.force_load",
            "sim.mesh_netgen",
            "sim.solver_elmer",
            "sim.show_result",
            "sim.purge_results",
            "sim.initial_flow_velocity",
            "sim.initial_temperature",
            "sim.em_bc",
            "sim.warp_filter",
        ] {
            let spec = tanit_engine::find_command(cmd_id).expect(cmd_id);
            let icon_name = spec.icon;
            let resolved = crate::icon_svg::resolve(icon_name);
            assert!(
                !resolved.placeholder,
                "Command {cmd_id} with icon '{icon_name}' resolved to placeholder!"
            );
            assert!(
                crate::icon_svg::raw_svg_for(resolved.master).is_some(),
                "Command {cmd_id} master '{master}' has no raw SVG source!",
                master = resolved.master
            );
        }
    }

    #[test]
    fn sim_ribbon_panels_are_not_empty() {
        let mut h = crate::scenario::Harness::new();
        enter(&mut h.app, "sim:structural").expect("enter sim structural");

        let specs = tanit_engine_app::command_specs();
        let sim_spec = specs.iter().find(|c| c.id == "sim.new_analysis");
        assert!(sim_spec.is_some(), "sim.new_analysis in command_specs");

        let raw_panels = crate::workspace::panels("SIM MODEL");
        assert_eq!(raw_panels, vec!["ANALYSIS", "MATERIALS", "GEOMETRY", "FEATURES"]);

        let layout = crate::workspace::layout_for("SIM MODEL", "ANALYSIS", &specs, false);
        assert!(layout.is_some(), "layout_for SIM MODEL ANALYSIS");
        let (cmds, _) = layout.unwrap();
        assert!(!cmds.is_empty(), "cmds in layout_for SIM MODEL ANALYSIS");

        let visible_tabs = crate::workspace::visible_tabs(&h.app);
        assert!(!visible_tabs.is_empty());

        for tab in visible_tabs {
            let panels = crate::toolbar_custom::shared_panel_lists(tab, false);
            assert!(
                !panels.is_empty(),
                "Tab '{tab}' has 0 panels in shared_panel_lists!"
            );
            for (panel, cmds, _) in panels.iter() {
                assert!(
                    !cmds.is_empty(),
                    "Tab '{tab}' Panel '{panel}' has 0 commands!"
                );
                let buttons = crate::toolbar_custom::buttons(&h.app, tab, panel, cmds, 4);
                assert!(
                    !buttons.is_empty(),
                    "Tab '{tab}' Panel '{panel}' returned 0 buttons!"
                );
            }
        }
    }

    #[test]
    fn sim_workspace_icons_render_without_placeholders() {
        for ws in crate::workspace::SimWorkspace::ALL {
            let slug = ws.icon_slug();
            let resolved = crate::icon_svg::resolve(slug);
            assert!(
                !resolved.placeholder,
                "Sim workspace icon '{slug}' resolved to placeholder!"
            );
            assert!(
                crate::icon_svg::raw_svg_for(resolved.master).is_some(),
                "Sim workspace icon '{slug}' master '{master}' has no raw SVG source!",
                master = resolved.master
            );
        }
    }

    #[test]
    fn sim_container_starts_empty_without_legacy_mockup_nodes() {
        let mut proj = tanit_engine::doc::project_model::Project::new("Project");
        proj.create_document(tanit_engine::doc::project_model::EnvironmentKind::Cad, Some("Model1".into()), None);
        proj.create_document(tanit_engine::doc::project_model::EnvironmentKind::Sim, Some("SIM".into()), None);

        let nodes = proj.build_tree_nodes();
        let sim_env = nodes[0]
            .children
            .iter()
            .find(|n| n.label == "SIM")
            .expect("SIM environment node");
        let sim_doc = &sim_env.children[0];
        assert!(sim_doc.children.is_empty(), "SIM container must start empty without legacy mockup folders");
    }

    #[test]
    fn new_analysis_creates_workspace_specific_studies_and_switches_context() {
        use tanit_engine::doc::project_model::{EnvironmentDocumentData, EnvironmentKind};
        use tanit_engine::doc::sim_study::SimWorkspace as DocSimWorkspace;

        let mut h = crate::scenario::Harness::new();
        let id1 = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);
        let id2 = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::CFD, None);

        let doc_id = h.app.sim.active_doc_id.clone().expect("sim doc id");
        let sim_doc = match &h.app.project.document(&doc_id).expect("doc").data {
            EnvironmentDocumentData::Sim(s) => s.clone(),
            other => panic!("expected Sim document, got {other:?}"),
        };
        assert_eq!(sim_doc.studies.len(), 2);
        assert_eq!(sim_doc.studies[0].name, "SIM1");
        assert!(!sim_doc.studies[0].is_active, "SIM1 should be deactivated when SIM2 is created");
        assert_eq!(sim_doc.studies[1].name, "SIM2");
        assert!(sim_doc.studies[1].is_active, "SIM2 should be active");
        assert_eq!(h.app.sim_workspace, SimWorkspace::Cfd);

        // Verify StructuralFEM tree schema (no legacy Sets / Loads & BCs / Fluid Domains / Interactions)
        let fem_labels: Vec<String> = sim_doc.studies[0]
            .build_tree_children(&doc_id, 2)
            .into_iter()
            .map(|n| n.label)
            .collect();
        assert_eq!(fem_labels, vec!["Geometry", "Materials", "Mesh", "Constraints", "Loads", "Step 1: Static", "Results"]);

        // Verify CFD tree schema
        let cfd_labels: Vec<String> = sim_doc.studies[1]
            .build_tree_children(&doc_id, 2)
            .into_iter()
            .map(|n| n.label)
            .collect();
        assert_eq!(cfd_labels, vec!["Fluid Domain", "Fluid Properties", "Mesh", "Flow BCs", "Solver", "Results"]);

        // Clicking back to SIM1 swaps active status and workspace context
        assert!(crate::sim::switch_active_study(&mut h.app, &doc_id, &id1));
        assert_eq!(h.app.sim_workspace, SimWorkspace::Structural);
        assert!(h.app.project.environment(EnvironmentKind::Sim).is_some());
        assert_eq!(h.app.sim.active_study_id.as_deref(), Some(id1.as_str()));
        assert_ne!(id1, id2);
    }

    #[test]
    fn end_to_end_mock_workflow_validates_meshes_solves_and_invalidates_on_cad_edit() {
        use tanit_engine::doc::project_model::EnvironmentDocumentData;
        use tanit_engine::doc::sim_study::{ConstraintKind, LoadKind, SimWorkspace as DocSimWorkspace};

        let mut h = crate::scenario::Harness::new();
        let _id1 = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);

        // Solver rejects missing prerequisites
        let err = crate::sim::run_solver(&mut h.app, crate::sim::SolverBackend::Mock).expect_err("must reject empty study");
        assert!(err.contains("material"));

        // Assign material
        assert!(crate::sim::assign_solid_material(&mut h.app, "Steel (Structural)"));
        let err = crate::sim::run_solver(&mut h.app, crate::sim::SolverBackend::Mock).expect_err("must reject unmeshed study");
        assert!(err.contains("mesh"));

        // Generate mock mesh
        crate::sim::generate_mesh(&mut h.app, crate::sim::MeshBackend::Mock).expect("mock mesh");
        assert!(h.app.sim.show_mesh_wireframe);
        let err = crate::sim::run_solver(&mut h.app, crate::sim::SolverBackend::Mock).expect_err("must reject unconstrained study");
        assert!(err.contains("boundary condition"));

        // Add constraint and load
        assert!(crate::sim::add_constraint(&mut h.app, ConstraintKind::Fixed, "Fixed Support"));
        assert!(crate::sim::add_load(&mut h.app, LoadKind::Force, "Force", 1500.0, "N"));
        assert!(h.app.sim.show_bc_glyphs);

        // Solve
        crate::sim::run_solver(&mut h.app, crate::sim::SolverBackend::Mock).expect("mock solve");
        assert!(h.app.sim.show_results_contour);
        assert_eq!(h.app.ui.tab, "SIM RESULTS");
        assert_eq!(h.app.sim.active_result_field.as_deref(), Some("Von Mises Stress"));

        // Invalidate on CAD change preserves materials/constraints/loads while marking mesh & results dirty
        crate::sim::invalidate_cad_dependent_studies(&mut h.app, &[]);
        let doc_id = h.app.sim.active_doc_id.clone().expect("sim doc id");
        let sim_doc = match &h.app.project.document(&doc_id).expect("doc").data {
            EnvironmentDocumentData::Sim(s) => s,
            other => panic!("expected Sim document, got {other:?}"),
        };
        let study = &sim_doc.studies[0];
        assert_eq!(study.status, tanit_engine::doc::sim_study::StudyStatus::DirtyGeometry);
        assert!(!study.materials.is_empty());
        assert!(!study.constraints.is_empty());
        assert!(!study.loads.is_empty());
        assert!(study.mesh_data.as_ref().is_some_and(|m| m.is_dirty));
        assert!(study.results.as_ref().is_some_and(|r| r.is_dirty));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn cli_backends_fail_gracefully_without_installed_binaries() {
        use crate::sim::mesher::{CliMeshEngine, MeshBackend, MeshEngine, MeshParams};
        use crate::sim::solver::{CliPhysicsSolver, PhysicsSolver, SolverBackend};
        use tanit_engine::doc::sim_study::{BoundaryCondition, ConstraintKind, MaterialAssignment, SimMesh, SimWorkspace, SimulationStudy};

        let mut study = SimulationStudy::new_for_workspace("sim_cli_test".into(), "SIM1".into(), SimWorkspace::StructuralFEM, None, Vec::new());
        study.assign_material(MaterialAssignment {
            id: "m1".into(),
            name: "Steel".into(),
            youngs_modulus_mpa: 210_000.0,
            poissons_ratio: 0.3,
            density_kg_m3: 7850.0,
            target_body_ids: Vec::new(),
            ..Default::default()
        });
        study.mesh_data = Some(SimMesh { node_count: 10, element_count: 5, ..Default::default() });
        study.constraints.push(BoundaryCondition {
            id: "bc1".into(),
            name: "Fixed".into(),
            kind: ConstraintKind::Fixed,
            target_ref: None,
            refs: Vec::new(),
            glyph_pos: None,
            glyph_normal: None,
            displacement: None,
            stiffness: None,
        });

        for mesher in [MeshBackend::Netgen, MeshBackend::Gmsh] {
            if CliMeshEngine::find_binary(mesher).is_none() {
                let engine = CliMeshEngine { backend: mesher, study_id: study.id.clone(), custom_dir: String::new(), custom_exe: String::new() };
                let err = engine.generate_mesh(&[], &MeshParams::default()).expect_err("expected missing binary error");
                assert!(err.contains("not found"), "unexpected error: {err}");
            }
        }
        for solver in [SolverBackend::Calculix, SolverBackend::Mystran, SolverBackend::Z88, SolverBackend::Elmer] {
            if CliPhysicsSolver::find_binary(solver).is_none() {
                let engine = CliPhysicsSolver { backend: solver, pid_slot: Default::default(), custom_dir: String::new(), custom_exe: String::new() };
                let err = engine.solve(&study, Box::new(|_, _| {})).expect_err("expected missing binary error");
                assert!(err.contains("not found"), "unexpected error: {err}");
            }
        }
    }

    #[test]
    fn gmsh_msh_v2_and_v4_parsers_extract_topology() {
        let msh_v2 = "\
$MeshFormat
2.2 0 8
$EndMeshFormat
$Nodes
4
1 0.0 0.0 0.0
2 10.0 0.0 0.0
3 0.0 10.0 0.0
4 0.0 0.0 10.0
$EndNodes
$Elements
2
1 2 2 0 1 1 2 3
2 4 2 0 1 1 2 3 4
$EndElements
";
        let mesh = crate::sim::mesher::parse_gmsh_msh(msh_v2, 5.0, "Gmsh").expect("parse v2");
        assert_eq!(mesh.nodes.len(), 4);
        assert_eq!(mesh.tetrahedra.len(), 1);
        assert_eq!(mesh.surface_tris.len(), 1);
        assert!(!mesh.wireframe_segments.is_empty());

        let msh_v4 = "\
$MeshFormat
4.1 0 8
$EndMeshFormat
$Nodes
1 4 1 4
3 1 0 4
1
2
3
4
0.0 0.0 0.0
10.0 0.0 0.0
0.0 10.0 0.0
0.0 0.0 10.0
$EndNodes
$Elements
1 1 1 1
3 1 4 1
1 1 2 3 4
$EndElements
";
        let mesh4 = crate::sim::mesher::parse_gmsh_msh(msh_v4, 5.0, "Gmsh").expect("parse v4");
        assert_eq!(mesh4.nodes.len(), 4);
        assert_eq!(mesh4.tetrahedra.len(), 1);
    }

    #[test]
    fn solver_writers_and_parsers_roundtrip_all_four_engines() {
        use crate::sim::mesher::{MeshEngine, MeshParams, MockMeshEngine};
        use crate::sim::solver::{
            parse_calculix_frd, parse_elmer_vtu, parse_mystran_f06, parse_z88_outputs, von_mises_stress,
            write_calculix_inp, write_elmer_deck, write_mystran_bdf, write_z88_deck,
        };
        use tanit_engine::doc::sim_study::{LoadCondition, LoadKind, MaterialAssignment, SimWorkspace, SimulationStudy};

        let mut study = SimulationStudy::new_for_workspace("sim_w".into(), "SIM1".into(), SimWorkspace::StructuralFEM, None, Vec::new());
        study.assign_material(MaterialAssignment {
            id: "m1".into(),
            name: "Steel S235".into(),
            youngs_modulus_mpa: 210_000.0,
            poissons_ratio: 0.3,
            density_kg_m3: 7850.0,
            target_body_ids: Vec::new(),
            ..Default::default()
        });
        study.mesh_data = Some(MockMeshEngine.generate_mesh(&[], &MeshParams { global_size: 10.0, ..Default::default() }).expect("mesh"));
        study.loads.push(LoadCondition {
            id: "l1".into(),
            name: "Force".into(),
            kind: LoadKind::Force,
            magnitude: 1000.0,
            unit: "N".into(),
            target_ref: None,
            refs: Vec::new(),
            direction: [0.0, -1.0, 0.0],
            reversed: false,
            glyph_pos: None,
        });

        let inp = write_calculix_inp(&study);
        assert!(inp.contains("*ELEMENT, TYPE=C3D4"));
        assert!(inp.contains("*BOUNDARY"));
        assert!(inp.contains("*CLOAD"));

        let bdf = write_mystran_bdf(&study);
        assert!(bdf.contains("GRID,"));
        assert!(bdf.contains("CTETRA,"));
        assert!(bdf.contains("MAT1,1,"));
        assert!(bdf.contains("SPC1,1,123,"));
        assert!(bdf.contains("FORCE,1,"));

        let (z1, z2) = write_z88_deck(&study);
        assert!(!z1.is_empty() && !z2.is_empty());

        let (sif, hdr, nodes, elems, bnd) = write_elmer_deck(&study);
        assert!(sif.contains("Linear elasticity"));
        assert!(hdr.contains("504"));
        assert!(!nodes.is_empty() && !elems.is_empty() && !bnd.is_empty());

        // Exact uniaxial Von Mises stress check: sqrt(0.5*(100^2 + 0 + 100^2)) == 100.0
        assert!((von_mises_stress(100.0, 0.0, 0.0, 0.0, 0.0, 0.0) - 100.0).abs() < 1e-9);

        let frd = "\
-4  DISP        4    1
-1         1 0.00000E+00 0.00000E+00 0.00000E+00
-1         2 1.00000E-02 2.00000E-02 0.00000E+00
-3
-4  STRESS      6    1
-1         1 1.00000E+02 0.00000E+00 0.00000E+00 0.00000E+00 0.00000E+00 0.00000E+00
-1         2 2.00000E+02 0.00000E+00 0.00000E+00 0.00000E+00 0.00000E+00 0.00000E+00
-3
";
        let ccx_res = parse_calculix_frd(frd, "Step 1: Static").expect("parse frd");
        assert!((ccx_res.max_val - 200.0).abs() < 1e-6);
        assert_eq!(ccx_res.deformed_offsets.len(), 2);

        let frd_concat = "\
-4  DISP        4    1
 -1         1 0.00000E+00 0.00000E+00 0.00000E+00
 -1         2 1.25000E-01-2.50000E-01-5.00000E-02
-3
-4  STRESS      6    1
 -1         1 1.00000E+02-2.00000E+01 5.00000E+00 1.00000E+01-5.00000E+00 2.00000E+00
 -1         2-1.50000E+02 4.00000E+01-1.00000E+01-2.50000E+01 0.00000E+00-5.00000E+00
-3
";
        let ccx_concat = parse_calculix_frd(frd_concat, "Step 1: Static").expect("parse concat frd");
        let disp_field = ccx_concat.fields.iter().find(|f| f.name == "Total Displacement").expect("disp field");
        assert!(disp_field.max_val > 0.2, "negative concatenated floats must parse non-zero displacement: {}", disp_field.max_val);
        assert!(ccx_concat.fields.iter().any(|f| f.name == "Von Mises Stress"));
        assert!(ccx_concat.fields.iter().any(|f| f.name == "Max Principal Stress"));

        let vtu = r#"
<VTKFile>
  <PointData>
    <DataArray type="Float64" Name="vonmises" NumberOfComponents="1">10.0 55.0 120.0</DataArray>
    <DataArray type="Float64" Name="displacement" NumberOfComponents="3">0 0 0 0.1 0.2 0 0.3 0.4 0</DataArray>
  </PointData>
</VTKFile>
"#;
        let elmer_res = parse_elmer_vtu(vtu, "Step 1: Static").expect("parse vtu");
        assert_eq!(elmer_res.fields.len(), 2);
        assert!((elmer_res.max_val - 120.0).abs() < 1e-6);

        let f06 = "\
    DISPLACEMENT VECTOR
      1 G  0.000000E+00  0.000000E+00  0.000000E+00
      2 G  1.000000E-01  0.000000E+00  0.000000E+00
1   END
";
        let mystran_res = parse_mystran_f06(f06, "Step 1: Static").expect("parse f06");
        assert!((mystran_res.max_val - 0.1).abs() < 1e-6);

        let z88_o2 = "1 0.0 0.0 0.0\n2 0.3 0.4 0.0\n";
        let z88_o3 = "1 12.5\n2 42.0\n";
        let z88_res = parse_z88_outputs(z88_o2, Some(z88_o3), "Step 1: Static").expect("parse z88");
        assert_eq!(z88_res.fields.len(), 2);
        assert!((z88_res.max_val - 42.0).abs() < 1e-6);
    }

    #[test]
    fn ffi_library_detection_and_overlay_jet_color_are_safe() {
        let _ = crate::sim::ffi_gmsh::detect_gmsh_library();
        let _ = crate::sim::ffi_gmsh::detect_nglib_library();
        let c0 = crate::sim::overlay::jet_color(0.0);
        let c1 = crate::sim::overlay::jet_color(1.0);
        assert!(c0.b() > c0.r());
        assert!(c1.r() > c1.b());
    }

    #[test]
    fn sim_task_panel_opens_for_mesh_and_solver_commands() {
        use tanit_engine::doc::sim_study::SimWorkspace as DocSimWorkspace;
        let mut h = crate::scenario::Harness::new();
        let _ = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);

        assert!(crate::sim::handle_command(&mut h.app, "sim.mesh_gmsh"));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::Mesher));

        assert!(crate::sim::handle_command(&mut h.app, "sim.solver_calculix"));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::Solver));
    }

    #[test]
    fn body_conforming_mesh_preserves_world_position_and_refines_by_element_size() {
        use crate::sim::mesher::{BodySurfaceMesh, MeshParams, generate_body_conforming_mesh, suggested_element_size};

        // Offset body far from the origin: [100..140, 200..220, 50..70]
        let surf = BodySurfaceMesh {
            body_id: "OffsetBody".into(),
            body_name: "OffsetBody".into(),
            bounds: [100.0, 200.0, 50.0, 140.0, 220.0, 70.0],
            positions: vec![
                [100.0, 200.0, 50.0],
                [140.0, 200.0, 50.0],
                [140.0, 220.0, 50.0],
                [100.0, 220.0, 50.0],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
        };

        let suggested = suggested_element_size(&[surf.bounds]);
        assert!(suggested > 2.0 && suggested < 6.0, "expected diag/15 around 3.3mm, got {suggested}");

        let coarse = generate_body_conforming_mesh(&[surf.clone()], &[], &MeshParams { global_size: 40.0, ..Default::default() }, "Gmsh")
            .expect("coarse mesh");
        let fine = generate_body_conforming_mesh(&[surf], &[], &MeshParams { global_size: 10.0, ..Default::default() }, "Gmsh")
            .expect("fine mesh");

        assert!(fine.element_count > coarse.element_count, "finer element size must subdivide triangles");
        for node in &fine.nodes {
            assert!(node[0] >= 100.0 - 1e-6 && node[0] <= 140.0 + 1e-6, "mesh x drifted from body: {}", node[0]);
            assert!(node[1] >= 200.0 - 1e-6 && node[1] <= 220.0 + 1e-6, "mesh y drifted from body: {}", node[1]);
            assert!((node[2] - 50.0).abs() < 1e-6, "mesh z drifted from body: {}", node[2]);
        }
    }

    #[test]
    fn netgen_vol_parser_extracts_nodes_tetrahedra_and_surface_tris() {
        let vol = "\
mesh3d
dimension
3
points
4
0.0 0.0 0.0
10.0 0.0 0.0
0.0 10.0 0.0
0.0 0.0 10.0
volumelements
1
1 4 1 2 3 4
surfaceelements
1
1 0 1 0 3 1 2 3
";
        let mesh = crate::sim::mesher::parse_netgen_vol(vol, 5.0, "Netgen").expect("parse netgen vol");
        assert_eq!(mesh.nodes.len(), 4);
        assert_eq!(mesh.tetrahedra.len(), 1);
        assert_eq!(mesh.surface_tris.len(), 1);
        assert!(!mesh.wireframe_segments.is_empty());
    }

    #[test]
    fn preview_solver_uses_real_anchor_positions_and_material_stiffness() {
        use crate::sim::mesher::{MeshEngine, MeshParams, MockMeshEngine};
        use crate::sim::solver::{MockPhysicsSolver, PhysicsSolver};
        use tanit_engine::doc::sim_study::{BoundaryCondition, CadBodyLink, ConstraintKind, LoadCondition, LoadKind, MaterialAssignment, SimWorkspace, SimulationStudy};

        let link = CadBodyLink {
            body_id: "Part1".into(),
            body_name: "Part1".into(),
            material_id: Some("m1".into()),
            is_dirty: false,
            bounds: Some([50.0, 50.0, 0.0, 100.0, 100.0, 100.0]),
        };
        let mut study = SimulationStudy::new_for_workspace("sim_p".into(), "SIM1".into(), SimWorkspace::StructuralFEM, None, vec![link.clone()]);
        study.assign_material(MaterialAssignment {
            id: "m1".into(),
            name: "Steel".into(),
            youngs_modulus_mpa: 210_000.0,
            poissons_ratio: 0.3,
            density_kg_m3: 7850.0,
            target_body_ids: vec!["Part1".into()],
            ..Default::default()
        });
        study.mesh_data = Some(MockMeshEngine.generate_mesh(&[link], &MeshParams { global_size: 25.0, ..Default::default() }).expect("mesh"));
        study.constraints.push(BoundaryCondition {
            id: "bc1".into(),
            name: "Fixed".into(),
            kind: ConstraintKind::Fixed,
            target_ref: Some("Part1".into()),
            refs: Vec::new(),
            glyph_pos: Some([75.0, 75.0, 0.0]),
            glyph_normal: None,
            displacement: None,
            stiffness: None,
        });
        study.loads.push(LoadCondition {
            id: "l1".into(),
            name: "Force".into(),
            kind: LoadKind::Force,
            magnitude: 2000.0,
            unit: "N".into(),
            target_ref: Some("Part1".into()),
            refs: Vec::new(),
            direction: [0.0, 0.0, -1.0],
            reversed: false,
            glyph_pos: Some([75.0, 75.0, 100.0]),
        });

        let res = MockPhysicsSolver.solve(&study, Box::new(|_, _| {})).expect("solve");
        assert_eq!(res.fields.len(), 9);
        assert_eq!(res.deformed_offsets.len(), study.mesh_data.as_ref().unwrap().nodes.len());
        assert_eq!(res.fields[0].normalized_values.len(), study.mesh_data.as_ref().unwrap().nodes.len());
        assert!(res.max_val > res.min_val);
    }

    #[test]
    fn constraint_and_load_panels_support_multiple_items_and_reverse_direction() {
        use tanit_engine::doc::sim_study::{SimGeomKind, SimGeomRef, SimWorkspace as DocSimWorkspace};

        let mut h = crate::scenario::Harness::new();
        let _ = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);

        // Opening Fixed BC opens Constraint panel
        assert!(crate::sim::handle_command(&mut h.app, "sim.fixed_bc"));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::Constraint));
        h.app.sim.constraint_draft.refs.push(SimGeomRef {
            kind: SimGeomKind::Face,
            body_name: "Body1".into(),
            index: 0,
            label: "Body1:Face1".into(),
            point: [0.0, 0.0, 0.0],
            normal: [0.0, 0.0, -1.0],
            samples: vec![[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]],
            support_tris: Vec::new(),
            support_polyline: Vec::new(),
        });
        assert!(crate::sim::commit_constraint_draft(&mut h.app));
        // Second constraint via Apply action adds and keeps panel open; OK closes without adding
        assert!(crate::sim::panels::apply_task_panel_action(&mut h.app, crate::sim::panels::SimTaskPanel::Constraint, crate::ui_kit::Action::Apply));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::Constraint));
        assert!(crate::sim::panels::apply_task_panel_action(&mut h.app, crate::sim::panels::SimTaskPanel::Constraint, crate::ui_kit::Action::Ok));
        assert_eq!(h.app.sim.open_panel, None);
        let bc_names: Vec<String> = crate::sim::overlay::active_study(&h.app)
            .unwrap()
            .constraints
            .iter()
            .map(|c| c.name.clone())
            .collect();
        assert_eq!(bc_names, vec!["Fixed", "Fixed001"]);

        // Opening Force Load opens Load panel with value + reverse direction
        assert!(crate::sim::handle_command(&mut h.app, "sim.force_load"));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::Load));
        h.app.sim.load_draft.magnitude = 2500.0;
        let forward = h.app.sim.load_draft.resolved_direction();
        h.app.sim.load_draft.reversed = true;
        let backward = h.app.sim.load_draft.resolved_direction();
        assert!((forward[0] + backward[0]).abs() < 1e-5);
        assert!((forward[1] + backward[1]).abs() < 1e-5);
        assert!((forward[2] + backward[2]).abs() < 1e-5);

        assert!(crate::sim::panels::apply_task_panel_action(&mut h.app, crate::sim::panels::SimTaskPanel::Load, crate::ui_kit::Action::Apply));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::Load));
        assert!(crate::sim::panels::apply_task_panel_action(&mut h.app, crate::sim::panels::SimTaskPanel::Load, crate::ui_kit::Action::Apply));
        // OK closes the Load panel without adding a 3rd load
        assert!(crate::sim::panels::apply_task_panel_action(&mut h.app, crate::sim::panels::SimTaskPanel::Load, crate::ui_kit::Action::Ok));
        assert_eq!(h.app.sim.open_panel, None);
        let loads = &crate::sim::overlay::active_study(&h.app).unwrap().loads;
        assert_eq!(loads.len(), 2);
        assert_eq!(loads[0].name, "Force");
        assert_eq!(loads[1].name, "Force001");
        assert_eq!(loads[0].magnitude, 2500.0);
        assert!(loads[0].reversed);
        assert_eq!(tanit_theme::Tokens::get().sim_constraint, egui::Color32::from_rgb(0xCF, 0x22, 0x2E));
    }

    #[test]
    fn results_tree_panels_and_user_equation_work_end_to_end() {
        use tanit_engine::doc::sim_study::SimWorkspace as DocSimWorkspace;
        use crate::sim::solver::SolverBackend;

        let mut h = crate::scenario::Harness::new();
        let _ = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);
        assert!(crate::sim::assign_solid_material(&mut h.app, "Steel"));
        assert!(crate::sim::add_constraint(&mut h.app, tanit_engine::doc::sim_study::ConstraintKind::Fixed, "Fixed"));
        assert!(crate::sim::add_load(&mut h.app, tanit_engine::doc::sim_study::LoadKind::Force, "Force", 1500.0, "N"));
        crate::sim::generate_mesh(&mut h.app, crate::sim::mesher::MeshBackend::Mock).expect("mesh");
        crate::sim::run_solver(&mut h.app, SolverBackend::Mock).expect("solve");

        let study = crate::sim::overlay::active_study(&h.app).unwrap();
        let tree = study.build_tree_children("sim_doc", 2);
        let res_folder = tree.iter().find(|n| n.label == "Results").expect("Results folder");
        let labels: Vec<&str> = res_folder.children.iter().map(|c| c.label.as_str()).collect();
        assert!(labels.iter().any(|l| l.starts_with("Pipeline_")), "missing Pipeline node: {labels:?}");
        assert!(labels.iter().any(|l| l.ends_with("_Results")), "missing Results node: {labels:?}");
        assert!(labels.iter().any(|l| l.ends_with("_dat_file")), "missing dat_file node: {labels:?}");

        assert!(crate::sim::handle_command(&mut h.app, "sim.show_result"));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::ShowResult));

        assert!(crate::sim::handle_command(&mut h.app, "sim.warp_filter"));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::ResultPipeline));
        assert!(h.app.sim.warp_enabled);

        h.app.sim.user_equation = "P1 - P3".to_string();
        crate::sim::evaluate_user_equation(&mut h.app).expect("evaluate equation");
        assert!(h.app.sim.active_result_field.as_deref() == Some("Custom: P1 - P3"));

        assert!(!h.app.sim.show_solver_data_window);
        h.app.sim.show_solver_data_window = true;
        assert!(h.app.sim.show_solver_data_window);
        h.app.sim.clear_overlays();
        assert!(!h.app.sim.show_solver_data_window);
    }

    #[test]
    fn material_library_loads_all_52_entries_and_opens_picker_panel() {
        let cat = crate::sim::materials::catalog();
        assert_eq!(cat.len(), 52, "expected all 52 materials from tanit_sim_materials.json");
        assert!(crate::sim::materials::match_cad_material("Aluminum").is_some());
        assert!(crate::sim::materials::match_cad_material("Steel").is_some());

        let mut h = crate::scenario::Harness::new();
        assert!(crate::sim::handle_command(&mut h.app, "sim.solid_material"));
        assert_eq!(h.app.sim.open_panel, Some(crate::sim::panels::SimTaskPanel::Material));
    }

    #[test]
    fn sim_tree_context_menus_are_situation_aware() {
        use crate::context_menu::{self, Target};
        use tanit_engine::doc::sim_study::SimWorkspace as DocSimWorkspace;

        let mut h = crate::scenario::Harness::new();
        let study_id = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);
        let doc_id = h.app.sim.active_doc_id.clone().expect("sim doc id");

        let env_items = context_menu::items(&h.app, &Target::ProjectEnvironment { kind: "sim".into() });
        assert!(env_items.iter().any(|i| i.id == "sim.ctx.new_structural"));
        assert!(env_items.iter().any(|i| i.id == "sim.ctx.new_cfd"));

        let study_items = context_menu::items(&h.app, &Target::SimStudy { doc_id: doc_id.clone(), study_id: study_id.clone() });
        assert!(study_items.iter().any(|i| i.id == "sim.ctx.duplicate_study"));
        assert!(study_items.iter().any(|i| i.id == "sim.ctx.delete_study"));

        let mesh_items = context_menu::items(&h.app, &Target::SimFolder { doc_id: doc_id.clone(), study_id: study_id.clone(), folder_key: "mesh".into() });
        assert!(mesh_items.iter().any(|i| i.id == "sim.ctx.toggle_solid_mesh"));
        assert!(mesh_items.iter().any(|i| i.id == "sim.mesh_gmsh"));

        let res_items = context_menu::items(&h.app, &Target::SimFolder { doc_id, study_id, folder_key: "results".into() });
        assert!(res_items.iter().any(|i| i.id == "sim.ctx.reset_legend"));
        assert!(res_items.iter().any(|i| i.id == "sim.purge_results"));
    }

    #[test]
    fn all_structural_fem_commands_are_handled_and_legend_ticks_scale() {
        let mut h = crate::scenario::Harness::new();
        assert!(h.app.sim.show_constraints && h.app.sim.show_loads && h.app.sim.show_contacts);

        let structural_cmds = [
            "sim.new_analysis",
            "sim.solid_material",
            "sim.non_linear_mechanical_material",
            "sim.reinforced_material",
            "sim.material_editor",
            "sim.fluid_material",
            "sim.beam_cross_section",
            "sim.beam_rotation",
            "sim.shell_plate_thickness",
            "sim.fluid_section_1d",
            "sim.plane_mpc",
            "sim.section_print_feature",
            "sim.local_coordinate_system",
            "sim.fixed_bc",
            "sim.displacement_bc",
            "sim.rigid_body_constraint",
            "sim.contact_constraint",
            "sim.tie_constraint",
            "sim.spring_bc",
            "sim.force_load",
            "sim.pressure_load",
            "sim.centrifugal_load",
            "sim.gravity_load",
            "sim.mesh_netgen",
            "sim.mesh_gmsh",
            "sim.mesh_refinement",
            "sim.mesh_group",
            "sim.gmsh_refinements",
            "sim.refine_distance",
            "sim.refine_2d_boundary_layer",
            "sim.refine_shape",
            "sim.refine_manipulate",
            "sim.refine_advanced",
            "sim.refine_transfinite_curve",
            "sim.refine_transfinite_surface",
            "sim.refine_transfinite_volume",
            "sim.erase_elements",
            "sim.fem_mesh_to_mesh",
            "sim.elasticity_equation",
            "sim.deformation_equation",
            "sim.solver_calculix",
            "sim.solver_mystran",
            "sim.solver_z88",
            "sim.solver_elmer",
            "sim.solver_job_control",
            "sim.run_solver",
            "sim.purge_results",
            "sim.show_result",
            "sim.post_pipeline_from_result",
            "sim.pipeline_branch",
            "sim.warp_filter",
            "sim.scalar_clip_filter",
            "sim.region_clip_filter",
            "sim.contours_filter",
            "sim.stress_linearization_plot",
            "sim.data_at_point_clip_filter",
            "sim.function_cut_filter",
            "sim.line_clip_filter",
            "sim.calculator_filter",
            "sim.glyph_filter",
            "sim.clipping_plane_on_face",
            "sim.remove_all_clipping_planes",
            "sim.clear_fem_mesh",
            "sim.clear_mesh_groups",
            "sim.display_mesh_info",
            "sim.fem_examples",
        ];
        for cmd in structural_cmds {
            assert!(crate::sim::handle_command(&mut h.app, cmd), "unhandled Structural (FEM) command: {cmd}");
        }

        // Dynamic tick label count grows cleanly as the legend stretches vertically.
        assert!(crate::sim::overlay::legend_tick_count(160.0) < crate::sim::overlay::legend_tick_count(420.0));
        assert!(crate::sim::overlay::legend_tick_count(420.0) < crate::sim::overlay::legend_tick_count(800.0));
    }

    #[test]
    fn plus_menu_reflects_active_module_and_tabs_stay_isolated() {
        use tanit_engine::doc::sim_study::SimWorkspace as DocSimWorkspace;

        let mut h = crate::scenario::Harness::new();
        let cad_plus = crate::design_view_ui::plus_menu(Some(&h.app), true);
        assert!(cad_plus.iter().any(|i| i.id == "plus.model"));
        assert!(!cad_plus.iter().any(|i| i.id.starts_with("plus.sim:")));

        // Tab 0 enters SIM and creates SIM1
        let _ = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);
        let sim_plus = crate::design_view_ui::plus_menu(Some(&h.app), true);
        assert!(sim_plus.iter().any(|i| i.id == "plus.sim:structural"));
        assert!(sim_plus.iter().any(|i| i.id == "plus.sim:cfd"));
        assert!(!sim_plus.iter().any(|i| i.id == "plus.model"));

        // Open Tab 1 as a fresh CAD design: it must NOT see Tab 0's SIM study
        crate::documents::open_tab(&mut h.app, tanit_engine::Session::default()).expect("open tab");
        assert!(crate::sim::overlay::active_study(&h.app).is_none());
        let tab1_plus = crate::design_view_ui::plus_menu(Some(&h.app), true);
        assert!(tab1_plus.iter().any(|i| i.id == "plus.model"));

        // Switch back to Tab 0: its SIM study and SIM module context come back intact
        crate::documents::switch(&mut h.app, 0);
        assert!(crate::sim::overlay::active_study(&h.app).is_some());
        assert!(crate::workspace::sim_active(&h.app));

        // Seamless transition out of SIM back to Design/Assembly/DATA and back into SIM
        crate::workspace::enter(&mut h.app, "design").expect("enter design");
        assert!(!crate::workspace::sim_active(&h.app));
        crate::workspace::enter(&mut h.app, "sim:thermal").expect("enter sim thermal");
        assert!(crate::workspace::sim_active(&h.app));
        assert_eq!(h.app.sim_workspace, crate::workspace::SimWorkspace::Thermal);
    }

    #[test]
    fn solver_data_csv_vtk_and_data_spreadsheet_export_work() {
        use tanit_engine::doc::sim_study::SimWorkspace as DocSimWorkspace;
        use crate::sim::solver::SolverBackend;

        let mut h = crate::scenario::Harness::new();
        let _ = crate::sim::create_new_analysis(&mut h.app, DocSimWorkspace::StructuralFEM, None);
        assert!(crate::sim::assign_solid_material(&mut h.app, "Steel"));
        assert!(crate::sim::add_constraint(&mut h.app, tanit_engine::doc::sim_study::ConstraintKind::Fixed, "Fixed"));
        assert!(crate::sim::add_load(&mut h.app, tanit_engine::doc::sim_study::LoadKind::Force, "Force", 1200.0, "N"));
        crate::sim::generate_mesh(&mut h.app, crate::sim::mesher::MeshBackend::Mock).expect("mesh");
        crate::sim::run_solver(&mut h.app, SolverBackend::Mock).expect("solve");

        let study = crate::sim::overlay::active_study(&h.app).unwrap().clone();
        let inp = crate::sim::solver::write_calculix_inp(&study);
        assert!(inp.contains("*NODE PRINT"));
        assert!(inp.contains("*EL PRINT"));

        let csv = crate::sim::build_results_csv(&study);
        assert!(csv.starts_with("Node,X (mm),Y (mm),Z (mm),Von Mises Stress (MPa)"));
        assert!(csv.lines().count() > 5);

        let vtk = crate::sim::build_results_vtk(&study);
        assert!(vtk.contains("DATASET UNSTRUCTURED_GRID"));
        assert!(vtk.contains("SCALARS Von_Mises_Stress float 1"));

        let data_doc_id = crate::sim::copy_results_to_data_spreadsheet(&mut h.app).expect("copy to DATA");
        assert!(h.app.project.document(&data_doc_id).is_some());
        assert_eq!(h.app.docs.views.active().kind, tanit_views::ViewKind::Data);
    }
}
