//! Project tree orchestration: synchronizes [`solidcraft_engine::doc::project_model::Project`]
//! with open CAD tabs, DATA workbooks, and future engineering environments (`PCB`, `SIM`, `CAM`,
//! `Fieldcraft`), and handles dynamic hierarchy transitions, document lifecycle, and persistence.

use std::sync::Arc;

use serde_json::json;
use solidcraft_engine::Session;
use solidcraft_engine::doc::project_model::{
    EnvironmentDocumentData, EnvironmentKind, Project, TreePresentationMode,
};
use solidcraft_views::ViewKind;

use crate::SolveApp;
use crate::documents;

/// Synchronize `app.project` with the currently open CAD sessions (`app.session` and
/// `app.docs.slots`), preserving any non-CAD documents (`DATA`, `PCB`, `SIM`, `CAM`, `Fieldcraft`).
pub(crate) fn sync_from_sessions(app: &mut SolveApp) {
    let sessions_info: Vec<(String, String, bool)> = documents::open_sessions(app)
        .into_iter()
        .enumerate()
        .map(|(i, session)| {
            let name = if session.doc.name.trim().is_empty() {
                format!("Model{}", i + 1)
            } else {
                session.doc.name.clone()
            };
            (session.document_id.clone(), name, session.is_dirty())
        })
        .collect();

    // On a fresh launch before the user creates or opens anything, keep the project empty until
    // they leave the home page or modify the blank document.
    if app.project.total_documents() == 0
        && app.home.open
        && app.docs.count() <= 1
        && documents::active_is_blank(app)
    {
        return;
    }

    // Remove any CAD entries whose tabs were closed (unless kept as offline snapshots).
    let open_ids: std::collections::HashSet<&str> =
        sessions_info.iter().map(|(id, _, _)| id.as_str()).collect();
    let stale_cad_ids: Vec<String> = app
        .project
        .environment(EnvironmentKind::Cad)
        .map(|env| {
            env.documents
                .iter()
                .filter(|d| !open_ids.contains(d.id.as_str()))
                .map(|d| d.id.clone())
                .collect()
        })
        .unwrap_or_default();
    for id in stale_cad_ids {
        app.project.remove_document(&id);
    }

    // Register or update every open CAD session.
    for (id, name, dirty) in sessions_info {
        let doc = app.project.register_cad_document(id, name.clone());
        if doc.name != name && !name.trim().is_empty() {
            doc.name = name;
        }
        doc.modified = dirty;
    }

    // Ensure active_document_id is valid.
    let active_valid = app
        .project
        .active_document_id
        .as_deref()
        .is_some_and(|id| app.project.document(id).is_some());
    if !active_valid {
        app.project.active_document_id = Some(app.session.document_id.clone());
    }
}

/// Create a new document in `env` and integrate it into the current project hierarchy.
pub(crate) fn create_document(app: &mut SolveApp, env: EnvironmentKind, name: Option<String>) -> String {
    sync_from_sessions(app);
    match env {
        EnvironmentKind::Cad => {
            let doc_name = name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| app.project.next_document_name(EnvironmentKind::Cad));
            if app.project.total_documents() == 0 && documents::active_is_blank(app) {
                app.home.open = false;
                crate::prefs::apply_new_design(app);
                Arc::make_mut(&mut app.session.doc).name = doc_name.clone();
                let id = app.session.document_id.clone();
                app.project.register_cad_document(id.clone(), doc_name);
                app.project.activate_document(&id);
                if app.docs.views.active().kind == ViewKind::Data {
                    documents::view_open(app, ViewKind::Model, None, true);
                }
                id
            } else {
                app.home.open = false;
                let mut session = Session::default();
                Arc::make_mut(&mut session.doc).name = doc_name.clone();
                let id = session.document_id.clone();
                if let Err(e) = documents::open_tab(app, session) {
                    app.set_status(e, true);
                } else {
                    crate::prefs::apply_new_design(app);
                }
                app.project.register_cad_document(id.clone(), doc_name);
                app.project.activate_document(&id);
                if app.docs.views.active().kind == ViewKind::Data {
                    documents::view_open(app, ViewKind::Model, None, true);
                }
                id
            }
        }
        EnvironmentKind::Data => {
            app.home.open = false;
            let doc_id = app.project.create_document(EnvironmentKind::Data, name, None).id.clone();
            app.project.activate_document(&doc_id);
            // Reset per-view DATA workspace edit state so the new spreadsheet starts clean.
            app.data_workspace_state = None;
            documents::view_open(app, ViewKind::Data, None, true);
            doc_id
        }
        EnvironmentKind::Pcb | EnvironmentKind::Sim | EnvironmentKind::Cam | EnvironmentKind::Fieldcraft => {
            app.home.open = false;
            let doc = app.project.create_document(env, name, None);
            let doc_id = doc.id.clone();
            let doc_name = doc.name.clone();
            app.project.activate_document(&doc_id);
            app.set_status(format!("Created {} document: {doc_name}", env.label()), false);
            doc_id
        }
    }
}

/// Activate a document by its ID, switching the active tab/editor/viewport as needed.
pub(crate) fn activate_document(app: &mut SolveApp, doc_id: &str) -> bool {
    sync_from_sessions(app);
    let Some(env) = app.project.document(doc_id).map(|d| d.environment) else {
        return false;
    };
    app.project.activate_document(doc_id);
    match env {
        EnvironmentKind::Cad => {
            if let Some(idx) = tab_index_for_document_id(app, doc_id) {
                documents::switch(app, idx);
            }
            if app.docs.views.active().kind == ViewKind::Data {
                documents::view_open(app, ViewKind::Model, None, true);
            }
        }
        EnvironmentKind::Data => {
            app.data_workspace_state = None;
            documents::view_open(app, ViewKind::Data, None, true);
        }
        EnvironmentKind::Pcb | EnvironmentKind::Sim | EnvironmentKind::Cam | EnvironmentKind::Fieldcraft => {
            if app.docs.views.active().kind == ViewKind::Data {
                documents::view_open(app, ViewKind::Model, None, true);
            }
        }
    }
    true
}

/// Activate a specific sheet inside a DATA spreadsheet document.
pub(crate) fn activate_data_sheet(app: &mut SolveApp, doc_id: &str, sheet_index: usize) -> bool {
    if !activate_document(app, doc_id) {
        return false;
    }
    if let Some(doc) = app.project.document_mut(doc_id)
        && let Some(wb) = doc.workbook_mut()
        && sheet_index < wb.sheets.len()
    {
        wb.active_sheet.set(sheet_index);
        return true;
    }
    false
}

/// Rename a document in the project (and its underlying CAD `Document` if applicable).
pub(crate) fn rename_document(app: &mut SolveApp, doc_id: &str, new_name: String) -> bool {
    let trimmed = new_name.trim().to_string();
    if trimmed.is_empty() {
        return false;
    }
    if !app.project.rename_document(doc_id, trimmed.clone()) {
        return false;
    }
    if app.session.document_id == doc_id {
        Arc::make_mut(&mut app.session.doc).name = trimmed;
    } else if let Some(idx) = tab_index_for_document_id(app, doc_id) {
        let mut switched = false;
        let prev = app.docs.active;
        if idx != prev {
            documents::switch(app, idx);
            switched = true;
        }
        if app.session.document_id == doc_id {
            Arc::make_mut(&mut app.session.doc).name = trimmed;
        }
        if switched {
            documents::switch(app, prev);
        }
    }
    true
}

/// Delete a document from the project, updating the dynamic hierarchy and active editor.
pub(crate) fn delete_document(app: &mut SolveApp, doc_id: &str) -> bool {
    sync_from_sessions(app);
    let Some(env) = app.project.document(doc_id).map(|d| d.environment) else {
        return false;
    };
    if env == EnvironmentKind::Cad {
        if let Some(idx) = tab_index_for_document_id(app, doc_id)
            && app.docs.count() > 1
        {
            documents::close(app, idx, false);
        }
        app.project.remove_document(doc_id);
        sync_from_sessions(app);
        return true;
    }
    let removed = app.project.remove_document(doc_id).is_some();
    if removed && env == EnvironmentKind::Data {
        let has_more_data = app
            .project
            .environment(EnvironmentKind::Data)
            .is_some_and(|e| !e.documents.is_empty());
        if !has_more_data && app.docs.views.active().kind == ViewKind::Data {
            documents::view_open(app, ViewKind::Model, None, true);
        }
        app.data_workspace_state = None;
    }
    removed
}

/// Duplicate a non-CAD document in the project.
pub(crate) fn duplicate_document(app: &mut SolveApp, doc_id: &str) -> Option<String> {
    let new_id = app.project.duplicate_document(doc_id)?;
    let _ = activate_document(app, &new_id);
    Some(new_id)
}

/// Add a new sheet to a DATA spreadsheet document.
pub(crate) fn add_data_sheet(app: &mut SolveApp, doc_id: &str) -> bool {
    let Some(doc) = app.project.document_mut(doc_id) else {
        return false;
    };
    let Some(wb) = doc.workbook_mut() else {
        return false;
    };
    let mut n = wb.sheets.len() + 1;
    let name = loop {
        let candidate = format!("Sheet{n}");
        if !wb.sheets.iter().any(|s| s.name == candidate) {
            break candidate;
        }
        n += 1;
    };
    wb.sheets.push(Arc::new(gridcraft_model::Sheet::new(&name)));
    wb.active_sheet.set(wb.sheets.len().saturating_sub(1));
    doc.modified = true;
    true
}

/// Snapshot the full multi-environment project onto `app.session.doc.project` before saving.
pub(crate) fn prepare_project_for_save(app: &mut SolveApp) {
    sync_from_sessions(app);
    let mode = app.project.presentation_mode();
    let needs_project_snapshot = matches!(mode, TreePresentationMode::ProjectHierarchy)
        || matches!(mode, TreePresentationMode::SingleDocument { environment, .. } if environment != EnvironmentKind::Cad);
    if !needs_project_snapshot {
        if app.session.doc.project.is_some() {
            Arc::make_mut(&mut app.session.doc).project = None;
        }
        return;
    }
    let mut snapshot = app.project.clone();
    // Embed each open CAD document's full Document into the snapshot (clearing nested `project`
    // inside embedded documents to avoid recursive nesting).
    let cad_docs: Vec<(String, Arc<solidcraft_engine::doc::Document>)> = documents::open_sessions(app)
        .into_iter()
        .map(|s| (s.document_id.clone(), s.doc.clone()))
        .collect();
    for (doc_id, doc_arc) in cad_docs {
        if let Some(proj_doc) = snapshot.document_mut(&doc_id) {
            let mut inner = (*doc_arc).clone();
            inner.project = None;
            proj_doc.data = EnvironmentDocumentData::Cad {
                document: Some(Box::new(inner)),
            };
        }
    }
    Arc::make_mut(&mut app.session.doc).project = Some(Box::new(snapshot));
}

/// Restore `app.project` after opening a design file (supporting both new multi-environment
/// project snapshots and legacy single-document TANIT files).
pub(crate) fn restore_project_after_load(app: &mut SolveApp) {
    if let Some(proj) = app.session.doc.project.clone() {
        let mut restored = (*proj).clone();
        // Open any additional CAD documents saved in the project as background tabs.
        let extra_cad: Vec<(String, solidcraft_engine::doc::Document)> = restored
            .environment(EnvironmentKind::Cad)
            .map(|env| {
                env.documents
                    .iter()
                    .filter(|d| d.id != app.session.document_id)
                    .filter_map(|d| match &d.data {
                        EnvironmentDocumentData::Cad { document: Some(doc) } => Some((d.id.clone(), (**doc).clone())),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        for (id, mut cad_doc) in extra_cad {
            cad_doc.project = None;
            let already_open = tab_index_for_document_id(app, &id).is_some();
            if !already_open {
                let mut session = Session::new(cad_doc);
                session.document_id = id;
                let _ = documents::open_tab_behind(app, session);
            }
        }
        // Clear embedded Document payloads from live memory once restored into tabs.
        if let Some(cad_env) = restored.environments.iter_mut().find(|e| e.kind == EnvironmentKind::Cad) {
            for d in &mut cad_env.documents {
                d.data = EnvironmentDocumentData::Cad { document: None };
            }
        }
        app.project = restored;
    } else {
        app.project = Project::from_legacy_document(&app.session.doc);
    }
    sync_from_sessions(app);
}

fn tab_index_for_document_id(app: &SolveApp, doc_id: &str) -> Option<usize> {
    documents::open_sessions(app)
        .into_iter()
        .position(|s| s.document_id == doc_id)
}

/// Handle a context-menu action on a project tree node (returns `true` if handled).
pub(crate) fn handle_context_action(app: &mut SolveApp, action_id: &str, params: &serde_json::Value) -> bool {
    let doc_id = params.get("doc_id").and_then(serde_json::Value::as_str);
    let env_key = params.get("env").and_then(serde_json::Value::as_str);
    match action_id {
        "proj.new_cad" => {
            create_document(app, EnvironmentKind::Cad, None);
            true
        }
        "proj.new_data" => {
            create_document(app, EnvironmentKind::Data, None);
            true
        }
        "proj.new_pcb" => {
            create_document(app, EnvironmentKind::Pcb, None);
            true
        }
        "proj.new_sim" => {
            create_document(app, EnvironmentKind::Sim, None);
            true
        }
        "proj.new_cam" => {
            create_document(app, EnvironmentKind::Cam, None);
            true
        }
        "proj.new_fieldcraft" => {
            create_document(app, EnvironmentKind::Fieldcraft, None);
            true
        }
        "proj.env.new_doc" => {
            if let Some(env) = env_key.and_then(EnvironmentKind::from_key) {
                create_document(app, env, None);
                return true;
            }
            false
        }
        "proj.doc.activate" => {
            if let Some(id) = doc_id {
                return activate_document(app, id);
            }
            false
        }
        "proj.doc.duplicate" => {
            if let Some(id) = doc_id {
                return duplicate_document(app, id).is_some();
            }
            false
        }
        "proj.doc.delete" => {
            if let Some(id) = doc_id {
                return delete_document(app, id);
            }
            false
        }
        "proj.data.add_sheet" => {
            if let Some(id) = doc_id {
                return add_data_sheet(app, id);
            }
            false
        }
        "proj.doc.rename" => {
            if let Some(id) = doc_id {
                if let Some(new_name) = params.get("name").and_then(serde_json::Value::as_str) {
                    return rename_document(app, id, new_name.to_string());
                }
                let _ = json!(id);
            }
            false
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_and_b_single_cad_then_second_part_transitions_to_project_cad() {
        let mut h = crate::scenario::Harness::new();
        h.app.home.open = true;

        // Test A: New Part -> Model1 displayed directly (no Project/CAD parent)
        crate::new_linked::new_part(&mut h.app);
        assert!(!h.app.home.open);
        assert_eq!(
            h.app.project.presentation_mode(),
            TreePresentationMode::SingleDocument {
                environment: EnvironmentKind::Cad,
                document_id: h.app.session.document_id.clone(),
            }
        );
        let nodes = h.app.project.build_tree_nodes();
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].label, "Model1");

        // Add a feature to Model1
        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
        let model1_id = h.app.session.document_id.clone();

        // Test B: Create second part -> Project -> CAD -> Model1 and Model2
        crate::new_linked::new_part(&mut h.app);
        assert_eq!(h.app.project.presentation_mode(), TreePresentationMode::ProjectHierarchy);
        let nodes = h.app.project.build_tree_nodes();
        assert_eq!(nodes[0].label, "Project");
        assert_eq!(nodes[0].children.len(), 1);
        assert_eq!(nodes[0].children[0].label, "CAD");
        assert_eq!(nodes[0].children[0].icon, "cad");
        assert_eq!(nodes[0].children[0].children.len(), 2);
        assert_eq!(nodes[0].children[0].children[0].label, "Model1");
        assert_eq!(nodes[0].children[0].children[1].label, "Model2");

        // Model2 is independent of Model1
        let model2_id = h.app.session.document_id.clone();
        assert_ne!(model1_id, model2_id);
        assert_eq!(h.app.session.doc.features.len(), 0);
        assert!(activate_document(&mut h.app, &model1_id));
        assert_eq!(h.app.session.doc.features.len(), 1);
    }

    #[test]
    fn test_c_d_e_f_multi_environment_transitions_and_deletions() {
        let mut h = crate::scenario::Harness::new();
        crate::new_linked::new_part(&mut h.app);
        let cad_id = h.app.session.document_id.clone();

        // Test C: 1 CAD + 1 DATA -> Project -> CAD and DATA
        let data1_id = create_document(&mut h.app, EnvironmentKind::Data, None);
        assert_eq!(h.app.project.presentation_mode(), TreePresentationMode::ProjectHierarchy);
        assert_eq!(h.app.docs.views.active().kind, ViewKind::Data);

        // Test D: Add PCB and second DATA spreadsheet
        let pcb_id = create_document(&mut h.app, EnvironmentKind::Pcb, None);
        let data2_id = create_document(&mut h.app, EnvironmentKind::Data, None);
        assert_eq!(h.app.project.environment(EnvironmentKind::Data).unwrap().documents.len(), 2);
        assert_eq!(h.app.project.environment(EnvironmentKind::Pcb).unwrap().documents.len(), 1);

        // Test E: Add SIM, CAM, Fieldcraft
        let sim_id = create_document(&mut h.app, EnvironmentKind::Sim, None);
        let cam_id = create_document(&mut h.app, EnvironmentKind::Cam, None);
        let fc_id = create_document(&mut h.app, EnvironmentKind::Fieldcraft, None);
        assert_eq!(h.app.project.total_documents(), 7);

        // Test I: Module icons match homepage/dropdown
        let nodes = h.app.project.build_tree_nodes();
        let envs = &nodes[0].children;
        let icons: Vec<(&str, &str)> = envs.iter().map(|e| (e.label.as_str(), e.icon)).collect();
        assert!(icons.contains(&("CAD", "cad")));
        assert!(icons.contains(&("DATA", "data")));
        assert!(icons.contains(&("PCB", "pcb")));
        assert!(icons.contains(&("SIM", "sim")));
        assert!(icons.contains(&("CAM", "cam")));
        assert!(icons.contains(&("Fieldcraft", "environment_map")));

        // Test F: Delete documents and verify pruning + return to SingleDocument
        assert!(delete_document(&mut h.app, &fc_id));
        assert!(h.app.project.environment(EnvironmentKind::Fieldcraft).is_none());
        assert!(delete_document(&mut h.app, &cam_id));
        assert!(delete_document(&mut h.app, &sim_id));
        assert!(delete_document(&mut h.app, &pcb_id));
        assert!(delete_document(&mut h.app, &data2_id));
        assert!(delete_document(&mut h.app, &data1_id));
        assert_eq!(
            h.app.project.presentation_mode(),
            TreePresentationMode::SingleDocument {
                environment: EnvironmentKind::Cad,
                document_id: cad_id,
            }
        );
    }

    #[test]
    fn test_g_and_h_save_restore_and_legacy_migration() {
        let mut h = crate::scenario::Harness::new();
        crate::new_linked::new_part(&mut h.app);
        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
        let data_id = create_document(&mut h.app, EnvironmentKind::Data, Some("BOM_RevA".into()));
        assert!(add_data_sheet(&mut h.app, &data_id));
        let pcb_id = create_document(&mut h.app, EnvironmentKind::Pcb, Some("MainBoard".into()));
        assert!(!pcb_id.is_empty());

        // Test G: Save and reopen
        prepare_project_for_save(&mut h.app);
        let bytes = solidcraft_engine::io::write_design_container(&h.app.session.doc).unwrap();
        let loaded_doc = solidcraft_engine::io::read_design(&bytes).unwrap();

        let mut h2 = crate::scenario::Harness::new();
        assert!(crate::documents::adopt(&mut h2.app, Session::new(loaded_doc)));
        assert_eq!(h2.app.project.presentation_mode(), TreePresentationMode::ProjectHierarchy);
        assert_eq!(h2.app.project.total_documents(), 3);
        let data_env = h2.app.project.environment(EnvironmentKind::Data).unwrap();
        assert_eq!(data_env.documents[0].name, "BOM_RevA");
        assert_eq!(data_env.documents[0].workbook().unwrap().sheets.len(), 2);

        // Test H: Legacy project without `project` field
        let mut legacy = solidcraft_engine::doc::Document::new("LegacyPart");
        legacy.ensure_spreadsheet();
        let legacy_bytes = solidcraft_engine::io::write_design_container(&legacy).unwrap();
        let legacy_loaded = solidcraft_engine::io::read_design(&legacy_bytes).unwrap();
        let mut h3 = crate::scenario::Harness::new();
        assert!(crate::documents::adopt(&mut h3.app, Session::new(legacy_loaded)));
        assert_eq!(h3.app.project.total_documents(), 2);
        assert!(h3.app.project.environment(EnvironmentKind::Cad).is_some());
        assert!(h3.app.project.environment(EnvironmentKind::Data).is_some());
    }

    #[test]
    fn test_j_context_menus_and_viewport_sync() {
        let mut h = crate::scenario::Harness::new();
        crate::new_linked::new_part(&mut h.app);
        let cad_id = h.app.session.document_id.clone();
        let data_id = create_document(&mut h.app, EnvironmentKind::Data, None);

        // Viewport synced to DATA
        assert_eq!(h.app.docs.views.active().kind, ViewKind::Data);

        // Context menu on DATA document has DATA actions, never CAD actions
        let data_items = crate::context_menu::items(
            &h.app,
            &crate::context_menu::Target::ProjectDocument {
                doc_id: data_id.clone(),
                env: "data".into(),
            },
        );
        assert!(data_items.iter().any(|i| i.id == "proj.data.add_sheet"));
        assert!(!data_items.iter().any(|i| i.id == "solid.extrude"));

        // Activating CAD document switches viewport back to Model
        assert!(activate_document(&mut h.app, &cad_id));
        assert_eq!(h.app.docs.views.active().kind, ViewKind::Model);
    }
}
