//! Product module containing the `Product` struct and its implementations.
//! Represents a chemical or related product with various attributes and metadata.

use std::fmt;

use crate::unittype::UnitType;
use crate::{
    casnumber::CasNumber, category::Category, cenumber::CeNumber, classofcompound::ClassOfCompound,
    empiricalformula::EmpiricalFormula, entity::Entity, error::ValidationError,
    hazardstatement::HazardStatement, linearformula::LinearFormula, name::Name, person::Person,
    physicalstate::PhysicalState, precautionarystatement::PrecautionaryStatement,
    producerref::ProducerRef, productcanonicalsmiles, productconcentration, productdisposalcomment,
    productinchi, productinchikey, productmolecularweight, productmsds, productnumberperbag,
    productnumberpercarton, productremark, productsheet, productspecificity, producttemperature,
    productthreedformula, producttwodformula, producttype::ProductType, signalword::SignalWord,
    supplierref::SupplierRef, symbol::Symbol, tag::Tag, unit::Unit,
};
use serde::{Deserialize, Serialize};

/// Main `Product` structure representing a chemical or related product.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Product {
    /// Unique identifier for the product.
    pub product_id: Option<u64>,
    /// Type of product (chemical, consumable, biological).
    pub product_type: ProductType,
    /// International Chemical Identifier. (chem)
    pub product_inchi: Option<String>,
    /// `InChIKey` identifier. (chem)
    pub product_inchikey: Option<String>,
    /// Canonical SMILES representation. (chem)
    pub product_canonical_smiles: Option<String>,
    /// Specificity information about the product. (chem)
    pub product_specificity: Option<String>,
    /// Material Safety Data Sheet reference. (all)
    pub product_msds: Option<String>,
    /// Flag indicating if product is restricted. (chem, bio, cons)
    #[serde(default)]
    pub product_restricted: bool,
    /// Flag indicating if product is radioactive. (chem)
    #[serde(default)]
    pub product_radioactive: bool,
    /// 2D chemical formula representation picture. (chem)
    pub product_twod_formula: Option<String>,
    /// 3D chemical formula representation link. (chem)
    pub product_threed_formula: Option<String>,
    /// Disposal instructions/comments. (all)
    pub product_disposal_comment: Option<String>,
    /// Additional remarks about the product. (all)
    pub product_remark: Option<String>,
    /// Molecular weight of the product. (chem)
    pub product_molecular_weight: Option<f64>,
    /// Temperature specification. (bio)
    pub product_temperature: Option<f64>,
    /// Concentration. (chem)
    pub product_concentration: Option<f64>,
    /// Product specification sheet reference. (chem, bio, cons)
    pub product_sheet: Option<String>,
    /// Number of products per carton. (cons)
    pub product_number_per_carton: Option<i64>,
    /// Number of products per bag. (cons)
    pub product_number_per_bag: Option<i64>,

    /// Person who last saved the product, set from the request headers.
    #[serde(default)]
    pub person: Person,
    /// Product name information. (all)
    pub name: Name,

    /// Empirical formula of the product. (chem)
    pub empirical_formula: Option<EmpiricalFormula>,
    /// Linear formula representation. (chem)
    pub linear_formula: Option<LinearFormula>,
    /// Physical state of the product. (chem, bio)
    pub physical_state: Option<PhysicalState>,
    /// Signal word for hazard communication. (chem, bio)
    pub signal_word: Option<SignalWord>,
    /// CAS registry number. (chem)
    pub cas_number: Option<CasNumber>,
    /// CE number (European Community number). (chem)
    pub ce_number: Option<CeNumber>,
    /// Reference to the producer, required. (bio, cons)
    pub producer_ref: Option<ProducerRef>,
    /// Product category. (all)
    pub category: Option<Category>,
    /// Unit for temperature measurement. (bio)
    pub unit_temperature: Option<Unit>,
    /// Unit for molecular weight measurement. (chem)
    pub unit_molecular_weight: Option<Unit>,
    /// Unit for the concentration. (chem)
    pub unit_concentration: Option<Unit>,

    /// Classes of compounds this product belongs to. (chem, bio)
    pub classes_of_compound: Option<Vec<ClassOfCompound>>,
    /// Alternative names/synonyms for the product. (all)
    pub synonyms: Option<Vec<Name>>,
    /// Hazard symbols associated with the product. (chem, bio)
    pub symbols: Option<Vec<Symbol>>,
    /// Hazard statements describing risks. (chem, bio)
    pub hazard_statements: Option<Vec<HazardStatement>>,
    /// Precautionary statements providing safety measures. (chem, bio)
    pub precautionary_statements: Option<Vec<PrecautionaryStatement>>,
    /// References to suppliers. (bio, cons)
    pub supplier_refs: Option<Vec<SupplierRef>>,
    /// Tags/categories for the product. (all)
    pub tags: Option<Vec<Tag>>,

    /// Flag indicating if the product is bookmarked by the logged-in user.
    #[serde(default)]
    pub product_has_bookmark: bool,
    /// Archived storage count in the logged-in user's entities.
    pub product_asc: Option<u64>,
    /// Storage count in the logged-in user's entities.
    pub product_sc: Option<u64>,
    /// Total storage count across all entities.
    pub product_tsc: Option<u64>,
    /// Concatenated CMR (Carcinogenic, Mutagenic, Reproductive toxic) hazard statements.
    pub product_hs_cmr: Option<String>,
    /// Barcodes of the product's storages the logged-in user can see, without
    /// their `.N` suffix, each listed once and followed by a space.
    pub product_sl: Option<String>,
    /// Availability of the product in different entities.
    pub product_availability: Option<Vec<Entity>>,
}

/// Display implementation for `Product` to provide a human-readable representation.
impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Product {{ product_id: {:?}, name: {}, cas_number: {} }}",
            self.product_id,
            self.name.name_label,
            self.cas_number
                .as_ref()
                .map_or("None".to_string(), |cas| cas.cas_number_label.clone())
        )
    }
}

/// Methods for `Product` validation and sanitization.
impl Product {
    /// Validates and sanitizes all fields of the `Product`.
    ///
    /// Ensures all nested structures are properly validated: the name, CAS and CE
    /// numbers, category, formulas, producer reference, supplier references,
    /// synonyms, classes of compounds and tags. Only new entries (without an id)
    /// are validated; existing ones are left unchanged.
    ///
    /// Optional text fields are cleaned; an empty value becomes `None`. The
    /// `InChI`, `InChIKey` and SMILES must be valid. The molecular weight must be greater
    /// than 0, the temperature a finite number, the concentration 0 or more, each
    /// with its unit, and the numbers per carton and per bag greater than 0.
    /// Biological products and consumables need a producer reference. The name
    /// is required by the type itself.
    ///
    /// # Returns
    ///
    /// `Ok(())` if validation succeeds, or an error if validation fails.
    pub fn sanitize_and_validate(&mut self) -> Result<(), ValidationError> {
        // Fields without a type of their own: each module cleans and checks
        // one field, an empty text becoming `None`.
        productinchi::sanitize_and_validate(&mut self.product_inchi)?;
        productinchikey::sanitize_and_validate(&mut self.product_inchikey)?;
        productcanonicalsmiles::sanitize_and_validate(&mut self.product_canonical_smiles)?;
        productspecificity::sanitize_and_validate(&mut self.product_specificity)?;
        productmsds::sanitize_and_validate(&mut self.product_msds)?;
        productsheet::sanitize_and_validate(&mut self.product_sheet)?;
        producttwodformula::sanitize_and_validate(&mut self.product_twod_formula)?;
        productthreedformula::sanitize_and_validate(&mut self.product_threed_formula)?;
        productdisposalcomment::sanitize_and_validate(&mut self.product_disposal_comment)?;
        productremark::sanitize_and_validate(&mut self.product_remark)?;

        // Numbers must be in range, and a molecular weight, a temperature or
        // a concentration needs a unit.
        productmolecularweight::sanitize_and_validate(self.product_molecular_weight)?;
        producttemperature::sanitize_and_validate(self.product_temperature)?;
        if self.product_molecular_weight.is_some() && self.unit_molecular_weight.is_none() {
            return Err(ValidationError::Required {
                field: "unit_molecular_weight",
                reason: "when product_molecular_weight is set",
            });
        }
        if self.product_temperature.is_some() && self.unit_temperature.is_none() {
            return Err(ValidationError::Required {
                field: "unit_temperature",
                reason: "when product_temperature is set",
            });
        }
        productconcentration::sanitize_and_validate(self.product_concentration)?;
        if self.product_concentration.is_some() && self.unit_concentration.is_none() {
            return Err(ValidationError::Required {
                field: "unit_concentration",
                reason: "when product_concentration is set",
            });
        }
        productnumberpercarton::sanitize_and_validate(self.product_number_per_carton)?;
        productnumberperbag::sanitize_and_validate(self.product_number_per_bag)?;

        // Biological products and consumables need a producer reference, which
        // holds its producer.
        if matches!(self.product_type, ProductType::Bio | ProductType::Cons)
            && self.producer_ref.is_none()
        {
            return Err(ValidationError::Required {
                field: "producer_ref",
                reason: "for biological products and consumables",
            });
        }

        // New related records (without id) are validated too; existing ones
        // are already in the database.
        if let Some(ref mut cas_number) = self.cas_number
            && cas_number.cas_number_id.is_none()
        {
            cas_number.sanitize_and_validate()?;
        }

        if let Some(ref mut ce_number) = self.ce_number
            && ce_number.ce_number_id.is_none()
        {
            ce_number.sanitize_and_validate()?;
        }

        if let Some(ref mut category) = self.category
            && category.category_id.is_none()
        {
            category.sanitize_and_validate()?;
        }

        if let Some(ref mut empirical_formula) = self.empirical_formula
            && empirical_formula.empirical_formula_id.is_none()
        {
            empirical_formula.sanitize_and_validate()?;
        }

        if let Some(ref mut linear_formula) = self.linear_formula
            && linear_formula.linear_formula_id.is_none()
        {
            linear_formula.sanitize_and_validate()?;
        }

        if self.name.name_id.is_none() {
            self.name.sanitize_and_validate()?;
        }

        if let Some(ref mut producer_ref) = self.producer_ref
            && producer_ref.producer_ref_id.is_none()
        {
            producer_ref.sanitize_and_validate()?;
        }

        if let Some(supplier_refs) = self.supplier_refs.as_mut() {
            for supplier_ref in supplier_refs {
                if supplier_ref.supplier_ref_id.is_none() {
                    supplier_ref.sanitize_and_validate()?;
                }
            }
        }

        if let Some(synonyms) = self.synonyms.as_mut() {
            for synonym in synonyms {
                if synonym.name_id.is_none() {
                    synonym.sanitize_and_validate()?;
                }
            }
        }

        if let Some(classes_of_compound) = self.classes_of_compound.as_mut() {
            for class_of_compound in classes_of_compound {
                if class_of_compound.class_of_compound_id.is_none() {
                    class_of_compound.sanitize_and_validate()?;
                }
            }
        }

        if let Some(tags) = self.tags.as_mut() {
            for tag in tags {
                if tag.tag_id.is_none() {
                    tag.sanitize_and_validate()?;
                }
            }
        }

        Ok(())
    }

    /// Checks that `unit_temperature` is a temperature unit,
    /// `unit_molecular_weight` a molecular weight unit and `unit_concentration` a
    /// concentration unit.
    ///
    /// The unit type is looked up from the unit id with `unit_type_of`, not
    /// read from the request: a client may send only the unit id, in which case
    /// `unit_type` holds its default value. Call it after `sanitize_and_validate`,
    /// with the unit types from the database.
    ///
    /// # Errors
    ///
    /// Returns `ValidationError::InvalidUnit` for a unit of the wrong type, or a
    /// unit without an id or with an unknown id.
    pub fn validate_unit_types(
        &self,
        unit_type_of: impl Fn(u64) -> Option<UnitType>,
    ) -> Result<(), ValidationError> {
        UnitType::Temperature.check_unit(
            self.unit_temperature.as_ref(),
            "unit_temperature",
            &unit_type_of,
        )?;
        UnitType::MolecularWeight.check_unit(
            self.unit_molecular_weight.as_ref(),
            "unit_molecular_weight",
            &unit_type_of,
        )?;
        UnitType::Concentration.check_unit(
            self.unit_concentration.as_ref(),
            "unit_concentration",
            &unit_type_of,
        )
    }
}

#[cfg(test)]
#[path = "product_tests.rs"]
mod product_tests;
