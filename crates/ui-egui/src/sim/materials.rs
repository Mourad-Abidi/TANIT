//! Embedded TANIT SIM engineering material library loaded from `tanit_sim_materials.json`.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use tanit_engine::doc::sim_study::MaterialAssignment;

const MATERIALS_JSON: &str = include_str!("tanit_sim_materials.json");

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MechanicalProps {
    pub youngs_modulus_gpa: f64,
    pub poissons_ratio: f64,
    #[serde(default)]
    pub shear_modulus_gpa: f64,
    #[serde(default)]
    pub yield_strength_mpa: f64,
    #[serde(default)]
    pub ultimate_tensile_strength_mpa: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ThermalProps {
    pub thermal_conductivity_w_mk: f64,
    pub expansion_coefficient_um_mk: f64,
    pub reference_temperature_k: f64,
    pub specific_heat_capacity_j_kgk: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SimMaterialEntry {
    pub id: String,
    pub name: String,
    pub category: String,
    pub density_kg_m3: f64,
    pub mechanical: MechanicalProps,
    pub thermal: ThermalProps,
}

impl SimMaterialEntry {
    /// Convert this catalog entry into a [`MaterialAssignment`] for the active study.
    pub fn to_assignment(&self, target_body_ids: Vec<String>) -> MaterialAssignment {
        MaterialAssignment {
            id: self.id.clone(),
            name: self.name.clone(),
            youngs_modulus_mpa: self.mechanical.youngs_modulus_gpa * 1000.0,
            poissons_ratio: self.mechanical.poissons_ratio,
            density_kg_m3: self.density_kg_m3,
            yield_strength_mpa: self.mechanical.yield_strength_mpa,
            thermal_conductivity_w_mk: self.thermal.thermal_conductivity_w_mk,
            expansion_coefficient_um_mk: self.thermal.expansion_coefficient_um_mk,
            reference_temperature_k: self.thermal.reference_temperature_k,
            specific_heat_capacity_j_kgk: self.thermal.specific_heat_capacity_j_kgk,
            target_body_ids,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
struct MaterialLibraryFile {
    materials: Vec<SimMaterialEntry>,
}

/// Return the embedded engineering material catalog (parsed once per process).
pub fn catalog() -> &'static [SimMaterialEntry] {
    static LIB: OnceLock<Vec<SimMaterialEntry>> = OnceLock::new();
    LIB.get_or_init(|| {
        serde_json::from_str::<MaterialLibraryFile>(MATERIALS_JSON)
            .map(|f| f.materials)
            .unwrap_or_default()
    })
}

/// Return distinct sorted material categories in catalog order.
pub fn categories() -> Vec<&'static str> {
    let mut cats = Vec::new();
    for m in catalog() {
        if !cats.contains(&m.category.as_str()) {
            cats.push(m.category.as_str());
        }
    }
    cats
}

/// Fuzzy-match a CAD material name (from `doc.materials`) to the closest entry in the SIM library.
pub fn match_cad_material(cad_name: &str) -> Option<&'static SimMaterialEntry> {
    let q = cad_name.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    catalog()
        .iter()
        .find(|m| m.name.to_ascii_lowercase() == q || m.id.to_ascii_lowercase() == q)
        .or_else(|| catalog().iter().find(|m| m.name.to_ascii_lowercase().contains(&q) || q.contains(&m.name.to_ascii_lowercase())))
        .or_else(|| {
            // Common CAD shorthand matching (e.g. "Steel", "Aluminum", "Brass", "Copper", "Titanium").
            for token in q.split(|c: char| !c.is_alphanumeric()).filter(|t| t.len() >= 3) {
                if let Some(found) = catalog().iter().find(|m| m.name.to_ascii_lowercase().contains(token)) {
                    return Some(found);
                }
            }
            None
        })
}
