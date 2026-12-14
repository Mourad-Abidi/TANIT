//! OpenVSP Component commands (vsp.add, vsp.fuselage).

use super::CommandSpec;
use crate::schema::features::FeatureResult;
use crate::schema::output_schema_for;
use crate::{Result, Session};
use serde_json::{Value, json};

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec::new("vsp.add", "Add VSP Component", add_vsp_component)
        .at("VSP", "ADD")
        .icon("vsp_fuselage")
        .output(output_schema_for::<FeatureResult>),
    CommandSpec::new("vsp.fuselage", "Fuselage", fuselage).at("VSP", "FUSELAGE").icon("vsp_fuselage").output(output_schema_for::<FeatureResult>),
];

fn add_vsp_component(s: &mut Session, p: &Value) -> Result<Value> {
    let comp_type = p.get("component_type").and_then(|v| v.as_str()).unwrap_or("FUSELAGE");
    let name_default = format!("{comp_type}Geom");
    let name = p.get("name").and_then(|v| v.as_str()).unwrap_or(&name_default);
    let length = p.get("length").and_then(|v| v.as_f64()).unwrap_or(30.0);
    let radius = p.get("radius").and_then(|v| v.as_f64()).or_else(|| p.get("width").and_then(|v| v.as_f64()).map(|w| w * 0.5)).unwrap_or(2.5);
    let x_loc = p.get("x_loc").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let y_loc = p.get("y_loc").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let z_loc = p.get("z_loc").and_then(|v| v.as_f64()).unwrap_or(0.0);

    let radius_expr = format!("{radius} mm").into();
    let height_expr = format!("{length} mm").into();
    let base = [format!("{x_loc} mm").into(), format!("{y_loc} mm").into(), format!("{z_loc} mm").into()];
    let axis = solidcraft_doc::dir_expr(cad_values::Vec3::X);

    let mut param = p.clone();
    if param.get("name").is_none() {
        param["name"] = json!(name);
    }
    if param.get("body_name").is_none() {
        param["body_name"] = json!(name);
    }

    let kind = solidcraft_doc::FeatureKind::Cylinder {
        base,
        axis,
        radius: radius_expr,
        height: height_expr,
        operation: solidcraft_doc::Operation::NewBody,
        references: Vec::new(),
    };

    if let Some(f_id) = s.doc.find_feature(name).map(|f| f.id) {
        if let Some(f) = s.doc_mut().feature_mut(f_id) {
            f.kind = kind;
        }
        s.doc_mut().name_feature_inputs(f_id);
        s.evaluate_in_place();
        Ok(json!({
            "feature": name,
            "bodies": [name],
            "updated": true
        }))
    } else {
        super::features::add_feature(s, &param, kind)
    }
}

fn fuselage(s: &mut Session, p: &Value) -> Result<Value> {
    let mut param = p.clone();
    if param.get("component_type").is_none() {
        param["component_type"] = json!("FUSELAGE");
    }
    add_vsp_component(s, &param)
}

#[cfg(test)]
mod tests {
    use crate::Session;
    use serde_json::json;

    #[test]
    fn test_vsp_fuselage_command_adds_and_updates_solid_geometry() {
        let mut s = Session::default();
        let res = s
            .execute(
                "vsp.fuselage",
                &json!({
                    "name": "FuselageGeom",
                    "length": 40.0,
                    "radius": 5.0,
                    "x_loc": 10.0,
                    "y_loc": 0.0,
                    "z_loc": 0.0
                }),
            )
            .unwrap();

        assert_eq!(res["feature"], "FuselageGeom");
        assert!(s.doc.find_feature("FuselageGeom").is_some());
        assert_eq!(s.doc.find_feature("FuselageGeom").unwrap().body_names[0], "FuselageGeom");

        // Update parameters
        let res2 = s
            .execute(
                "vsp.fuselage",
                &json!({
                    "name": "FuselageGeom",
                    "length": 60.0,
                    "radius": 10.0
                }),
            )
            .unwrap();
        assert_eq!(res2["updated"], true);

        // Delete feature from timeline
        s.execute("timeline.delete", &json!({ "feature": "FuselageGeom" })).unwrap();
        assert!(s.doc.find_feature("FuselageGeom").is_none());
    }

    #[test]
    fn test_vsp_add_command_supports_generic_vsp_components() {
        let mut s = Session::default();
        let res = s
            .execute(
                "vsp.add",
                &json!({
                    "component_type": "WING",
                    "name": "WingGeom",
                    "length": 50.0,
                    "radius": 2.0
                }),
            )
            .unwrap();

        assert_eq!(res["feature"], "WingGeom");
        assert!(s.doc.find_feature("WingGeom").is_some());
    }
}
