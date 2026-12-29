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
}
