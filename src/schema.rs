//! Data models for Standard Information Block (SIB) types.
//!
//! This module contains Rust structs that mirror the SIB YAML schema definitions.
//! Each block type has a corresponding URN constant (e.g., [`PRODUCT_BASE_BLOCK_URN`])
//! that identifies the block type when querying SIB endpoints.
//!
//! The schemas are defined in the upstream `sib` repository.
//!
//! # Block Categories
//!
//! - **Product blocks**: Core product data (base, brand, texts, attributes, features, images, documents)
//! - **Relations block**: Product relationships (successors, spare parts, accessories, components)
//! - **Logistics block**: Packaging, shipping, and dangerous goods information
//! - **Regulations block**: Compliance data (WEEE, REACH, CLP, ERP, battery, German UBA)
//! - **Maintenance blocks**: FAQ, maintenance schedules, and life cycle assessment (experimental)
//! - **Links block**: Entity linking for external system integration

use crate::BlockDescriptor;
use jiff::civil::Date;
use rust_decimal::Decimal;
use serde::Deserialize;

/// A file or image asset with URLs for different sizes.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    /// The asset ID as filename (e.g., "9256438534JHASGDF.jpg").
    /// Used for deduplication across different URL variants of the same asset.
    pub asset_filename: Option<String>,
    /// File size in bytes.
    #[serde(rename = "contentSize")]
    pub content_size: u64,
    /// Human-readable file size (e.g., "1.2 MB").
    pub content_size_string: Option<String>,
    /// File extension (e.g., "pdf", "jpg").
    #[serde(rename = "extension")]
    pub extension: Option<String>,
    /// Original filename.
    pub filename: Option<String>,
    /// URL to large thumbnail image.
    #[serde(rename = "largeThumbnail")]
    pub large_thumbnail: Option<String>,
    /// URL to medium thumbnail image.
    #[serde(rename = "mediumThumbnail")]
    pub medium_thumbnail: Option<String>,
    /// URL to small thumbnail image.
    pub small_thumbnail: Option<String>,
    /// URL to the original file.
    pub url: Option<String>,
}

impl Asset {
    /// Canonical asset id — the filename without its extension.
    ///
    /// This is the id the asset is stored and vector-indexed under
    /// (`<tenant>/<asset_id>.pdf`). Query-time consumers must derive the id the
    /// same way the indexer does — from `asset_filename`, **not** by parsing it
    /// out of `url` — or the two keys drift apart and lookups silently miss.
    /// Returns `None` when the asset has no filename.
    pub fn asset_id(&self) -> Option<String> {
        let name = self.asset_filename.as_ref()?;
        let stem = name
            .rsplit_once('.')
            .map_or(name.as_str(), |(base, _ext)| base);
        if stem.is_empty() {
            return None;
        }
        Some(stem.to_string())
    }
}

// =============================================================================
// urn:sib:product-base-1 - Core product identification
// =============================================================================

/// URN for the product base block containing core identification and availability data.
pub const PRODUCT_BASE_BLOCK_URN: &str = "urn:sib:product-base-1";

/// Core product identification and availability information.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductBaseBlock {
    /// Unique product identifier.
    pub item_number: Option<String>,
    /// Model number.
    pub model: Option<String>,
    /// Global Trade Item Number (EAN/UPC barcode).
    pub gtin: Option<String>,
    /// Concise product description (may be translated).
    pub short_description: Option<String>,
    /// Main product image.
    pub main_image: Option<Asset>,
    /// Whether the product is discontinued.
    #[serde(default)]
    pub discontinued: bool,
    /// Expected date when stock will no longer be available.
    #[serde(default, deserialize_with = "crate::dates::optional")]
    pub expected_availability_end: Option<Date>,
    /// ISO 3166-1 alpha-2 country code of origin.
    pub country_of_origin: Option<String>,
    /// Identifier for grouping product variants.
    pub variant_group: Option<String>,
}

impl BlockDescriptor for ProductBaseBlock {
    fn urn() -> &'static str {
        PRODUCT_BASE_BLOCK_URN
    }
}

// =============================================================================
// urn:sib:item-base-1 - Physical item-specific data (Experimental)
// =============================================================================

/// URN for the item base block containing physical item instance data (experimental).
pub const ITEM_BASE_BLOCK_URN: &str = "urn:sib:item-base-1";

/// Physical item-specific data for individual product instances.
///
/// Contains identification data specific to a single physical item, as opposed to
/// product-level data that applies to all items of the same type.
///
/// The fields correspond to the IDTA 02006-3-0-1 Digital Nameplate submodel template.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ItemBaseBlock {
    /// Serial number of the individual item.
    pub serial_number: Option<String>,
    /// Unique identifier of the production batch.
    /// Semantic ID: 0112/2///61360_7#ABB002#001
    pub batch_number: Option<String>,
    /// Manufacturing date.
    /// Semantic ID: 0173-1#02-AAR972#002
    #[serde(default, deserialize_with = "crate::dates::optional")]
    pub manufactured_at: Option<Date>,
    /// Version of the hardware supplied with the device.
    /// Semantic ID: 0173-1#02-AAN270#002
    pub hardware_version: Option<String>,
    /// Version of the firmware installed on the device.
    /// Semantic ID: 0173-1#02-AAM985#002
    pub firmware_version: Option<String>,
    /// Version of the software installed on the device.
    /// Semantic ID: 0173-1#02-AAM737#002
    pub software_version: Option<String>,
    /// Identification of the manufacturing facility or production site.
    pub facility_marking: Option<String>,
}

impl BlockDescriptor for ItemBaseBlock {
    fn urn() -> &'static str {
        ITEM_BASE_BLOCK_URN
    }
}

// =============================================================================
// urn:sib:product-brand-1 - Brand and manufacturer information
// =============================================================================

/// URN for the product brand block containing brand and manufacturer information.
pub const PRODUCT_BRAND_BLOCK_URN: &str = "urn:sib:product-brand-1";

/// Brand and manufacturer information.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductBrandBlock {
    /// Brand name.
    pub brand_name: Option<String>,
    /// Brand logo image.
    pub brand_logo: Option<Asset>,
    /// Brand slogan (may be translated).
    pub slogan: Option<String>,
    /// Brand website URL (may be translated for different regions).
    pub website: Option<String>,
    /// Manufacturer information.
    pub manufacturer: Option<CompanyInfo>,
    /// Distributor information.
    pub distributor: Option<CompanyInfo>,
}

impl BlockDescriptor for ProductBrandBlock {
    fn urn() -> &'static str {
        PRODUCT_BRAND_BLOCK_URN
    }
}

/// Company contact information for manufacturer or distributor.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CompanyInfo {
    /// Company name (may be translated).
    pub name: Option<String>,
    /// Postal address.
    pub postal_address: Option<String>,
    /// Electronic address (email).
    pub electronic_address: Option<String>,
}

// =============================================================================
// urn:sib:product-texts-1 - Extended text descriptions
// =============================================================================

/// URN for the product texts block containing extended descriptions.
pub const PRODUCT_TEXTS_BLOCK_URN: &str = "urn:sib:product-texts-1";

/// Extended text descriptions for the product.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductTextsBlock {
    /// Plain text description (may be translated).
    pub description: Option<String>,
    /// HTML-formatted description (may be translated).
    pub description_html: Option<String>,
    /// Plain text usage notes (may be translated).
    pub usage_note: Option<String>,
    /// HTML-formatted usage notes (may be translated).
    pub usage_note_html: Option<String>,
}

impl BlockDescriptor for ProductTextsBlock {
    fn urn() -> &'static str {
        PRODUCT_TEXTS_BLOCK_URN
    }
}

// =============================================================================
// urn:sib:product-attributes-1 - Custom product attributes
// =============================================================================

/// URN for the product attributes block containing custom key-value attributes.
pub const PRODUCT_ATTRIBUTES_BLOCK_URN: &str = "urn:sib:product-attributes-1";

/// Custom (non-standardized) product attributes.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductAttributesBlock {
    /// List of custom attributes.
    #[serde(default)]
    pub attributes: Vec<ProductAttribute>,
}

impl BlockDescriptor for ProductAttributesBlock {
    fn urn() -> &'static str {
        PRODUCT_ATTRIBUTES_BLOCK_URN
    }
}

/// A custom product attribute with label and value.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductAttribute {
    /// Attribute label (may be translated).
    pub label: String,
    /// Attribute value (may be translated).
    pub value: String,
}

// =============================================================================
// urn:sib:product-features-1 - Standardized technical features
// =============================================================================

/// URN for the product features block containing classification system features (ETIM, ECLASS).
pub const PRODUCT_FEATURES_BLOCK_URN: &str = "urn:sib:product-features-1";

/// Standardized technical features from classification systems (e.g., ETIM, ECLASS).
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductFeaturesBlock {
    /// List of classification systems with their features.
    #[serde(default)]
    pub systems: Vec<FeatureSystem>,
}

impl BlockDescriptor for ProductFeaturesBlock {
    fn urn() -> &'static str {
        PRODUCT_FEATURES_BLOCK_URN
    }
}

/// A classification system with its features.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FeatureSystem {
    /// Name of the classification system (e.g., "ETIM", "ECLASS").
    pub system_name: String,
    /// Version of the classification system.
    pub system_version: String,
    /// Classification identifier within the system.
    pub classification: String,
    /// List of features in this classification.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// A single technical feature.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Feature {
    /// Feature name.
    pub name: String,
    /// Feature value.
    pub value: String,
    /// Second value for ranges.
    pub value2: Option<String>,
    /// Unit of measurement.
    pub unit: Option<String>,
}

// =============================================================================
// urn:sib:product-images-1 - Product images
// =============================================================================

/// URN for the product images block containing multiple product images.
pub const PRODUCT_IMAGES_BLOCK_URN: &str = "urn:sib:product-images-1";

/// Multiple product images.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductImagesBlock {
    /// List of product images.
    #[serde(default)]
    pub images: Vec<ProductImage>,
}

impl BlockDescriptor for ProductImagesBlock {
    fn urn() -> &'static str {
        PRODUCT_IMAGES_BLOCK_URN
    }
}

/// A product image with metadata.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductImage {
    /// Image label (may be translated).
    pub label: Option<String>,
    /// Image type identifier.
    #[serde(rename = "type")]
    pub image_type: String,
    /// The image asset.
    pub image: Asset,
    /// ISO 639-1 language codes for text in the image.
    #[serde(default)]
    pub content_languages: Vec<String>,
}

/// Image type: Product image, color (DQR: B_, BMDG: P01).
pub const IMAGE_TYPE_COLORED_IMAGE: &str = "COLORED_IMAGE";
/// Image type: Product image, black & white (DQR: S_).
pub const IMAGE_TYPE_BW_IMAGE: &str = "BW_IMAGE";
/// Image type: Dimensioned drawing (DQR: V_, BMDG: P08).
pub const IMAGE_TYPE_MEASURED_DRAWING: &str = "MEASURED_DRAWING";
/// Image type: Exploded drawing (DQR: X_, BMDG: P10).
pub const IMAGE_TYPE_EXPLODED_DRAWING: &str = "EXPLODED_DRAWING";
/// Image type: Line drawing (DQR: U_, BMDG: P07).
pub const IMAGE_TYPE_DRAWING: &str = "DRAWING";
/// Image type: Detailed view (DQR: DT, BMDG: P13).
pub const IMAGE_TYPE_DETAILED_IMAGE: &str = "DETAILED_IMAGE";
/// Image type: Logo (DQR: LO, BMDG: P05).
pub const IMAGE_TYPE_LOGO: &str = "LOGO";
/// Image type: Pictogram/icon.
pub const IMAGE_TYPE_ICON: &str = "ICON";
/// Image type: Energy icon.
pub const IMAGE_TYPE_ERP_ICON: &str = "ERP_ICON";
/// Image type: Seal of approval.
pub const IMAGE_TYPE_SEAL_OF_APPROVAL: &str = "SEAL_OF_APPROVAL";

// =============================================================================
// urn:sib:product-relations-1 - Product relationships
// =============================================================================

/// URN for the product relations block containing successors, spare parts, accessories, and components.
pub const PRODUCT_RELATIONS_BLOCK_URN: &str = "urn:sib:product-relations-1";

/// Product relationships: successors, spare parts, accessories, and components.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductRelationsBlock {
    /// Successor products (replacements).
    #[serde(default)]
    pub successors: Vec<Successor>,
    /// Spare parts organized by modules.
    #[serde(default)]
    pub spareparts: Vec<SparepartsModule>,
    /// Accessories for the product.
    #[serde(default)]
    pub accessories: Vec<Accessory>,
    /// Components that make up this product.
    #[serde(default)]
    pub components: Vec<Component>,
}

impl BlockDescriptor for ProductRelationsBlock {
    fn urn() -> &'static str {
        PRODUCT_RELATIONS_BLOCK_URN
    }
}

/// A successor/replacement product.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Successor {
    /// Item number of the successor product.
    pub item_number: String,
    /// Description of the successor (may be translated).
    pub short_description: Option<String>,
    /// Type of replacement: "DIRECT_REPLACEMENT" or "SIMILAR_PRODUCT".
    #[serde(rename = "type")]
    pub successor_type: String,
}

/// A module containing spare parts.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SparepartsModule {
    /// Module name (may be translated).
    pub module: Option<String>,
    /// Drawings showing part locations.
    #[serde(default)]
    pub drawings: Vec<SparepartsDrawing>,
    /// List of spare parts in this module.
    #[serde(default)]
    pub parts: Vec<Sparepart>,
}

/// A drawing showing spare part locations.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SparepartsDrawing {
    /// Drawing label (may be translated).
    pub label: Option<String>,
    /// The drawing image.
    pub image: Asset,
}

/// A spare part.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Sparepart {
    /// Position number in drawing.
    pub number: Option<String>,
    /// Item number of the spare part. May be left blank for text-only descriptions.
    pub item_number: Option<String>,
    /// Description (may be translated).
    pub short_description: Option<String>,
}

/// An accessory for the product.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Accessory {
    /// Item number of the accessory.
    pub item_number: String,
    /// Description (may be translated).
    pub short_description: Option<String>,
    /// Recommended quantity.
    pub recommended_quantity: Option<Decimal>,
    /// Accessory group (may be translated).
    pub group: Option<String>,
    /// "optional" or "mandatory".
    #[serde(rename = "type")]
    pub accessory_type: Option<String>,
}

/// A component of the product.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    /// Item number of the component.
    pub item_number: String,
    /// Description (may be translated).
    pub short_description: Option<String>,
    /// Quantity of this component in the product.
    pub quantity: Decimal,
}

// =============================================================================
// urn:sib:product-documents-1 - Product documentation
// =============================================================================

/// URN for the product documents block containing documentation files.
pub const PRODUCT_DOCUMENTS_BLOCK_URN: &str = "urn:sib:product-documents-1";

/// Product documentation files.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductDocumentsBlock {
    /// List of product documents.
    #[serde(default)]
    pub documents: Vec<Document>,
}

impl BlockDescriptor for ProductDocumentsBlock {
    fn urn() -> &'static str {
        PRODUCT_DOCUMENTS_BLOCK_URN
    }
}

/// A product document with metadata.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    /// Document label (may be translated).
    pub label: Option<String>,
    /// Document type identifier.
    #[serde(rename = "type")]
    pub document_type: String,
    /// The document file. Either `document` or `url` should be provided; the asset is preferred.
    pub document: Option<Asset>,
    /// URL fallback when no document asset is available. Asset is preferred when both are set.
    pub url: Option<String>,
    /// ISO 639-1 language codes for the document content.
    #[serde(default)]
    pub content_languages: Vec<String>,
}

impl Document {
    /// The uploaded asset backing this document, if any.
    ///
    /// A `Document` carries *either* an uploaded `document` asset — hosted by
    /// us under `/asset/v1/...` and the only kind we thumbnail, deep-link and
    /// vector-index — *or* only an external `url` fallback. Consumers that need
    /// a real, hosted file should go through this method rather than reading
    /// `url` directly. Mirrors the `isAsset = !!doc.document` check in the UIs.
    pub fn asset(&self) -> Option<&Asset> {
        self.document.as_ref()
    }

    /// Whether this document is backed by an uploaded asset (as opposed to
    /// carrying only an external `url`). See [`Document::asset`].
    pub fn is_asset_backed(&self) -> bool {
        self.document.is_some()
    }
}

/// Document type: Safety data sheet (DQR: GG, BMDG: S02).
pub const DOCUMENT_TYPE_MSDS: &str = "MSDS";
/// Document type: Product data sheet (DQR: DB).
pub const DOCUMENT_TYPE_ITEM_DATASHEET: &str = "ITEM_DATASHEET";
/// Document type: Technical data sheet (BMDG: S01).
pub const DOCUMENT_TYPE_TECHNICAL_DATASHEET: &str = "TECHNICAL_DATASHEET";
/// Document type: Wiring diagram (BMDG: P12).
pub const DOCUMENT_TYPE_WIRING_DIAGRAM: &str = "WIRING_DIAGRAM";
/// Document type: Circuit diagram (DQR: SB).
pub const DOCUMENT_TYPE_CIRCUIT_DIAGRAM: &str = "CIRCUIT_DIAGRAM";
/// Document type: Technical drawing (DQR: TZ).
pub const DOCUMENT_TYPE_TECHNICAL_DRAWING: &str = "TECHNICAL_DRAWING";
/// Document type: Declaration of performance (DQR: LE, BMDG: D03).
pub const DOCUMENT_TYPE_DOP: &str = "DOP";
/// Document type: RoHS declaration (BMDG: D01).
pub const DOCUMENT_TYPE_ROHS: &str = "ROHS";
/// Document type: Declaration of Conformity (BMDG: D02).
pub const DOCUMENT_TYPE_COC: &str = "COC";
/// Document type: Declaration of conformity CE (DQR: CE, BMDG: D04).
pub const DOCUMENT_TYPE_DOC: &str = "DOC";
/// Document type: Warranty statement (BMDG: D05).
pub const DOCUMENT_TYPE_WARRANTY: &str = "WARRANTY";
/// Document type: REACH declaration (BMDG: D06).
pub const DOCUMENT_TYPE_REACH: &str = "REACH";
/// Document type: WEEE declaration (BMDG: D07).
pub const DOCUMENT_TYPE_WEEE: &str = "WEEE";
/// Document type: Approval (DQR: ZL).
pub const DOCUMENT_TYPE_APPROVAL: &str = "APPROVAL";
/// Document type: Luminaire data.
pub const DOCUMENT_TYPE_LUMINAIRE_DATA: &str = "LUMINAIRE_DATA";
/// Document type: Light cone diagram.
pub const DOCUMENT_TYPE_LIGHT_CONE_DIAGRAM: &str = "LIGHT_CONE_DIAGRAM";
/// Document type: Light distribution curve.
pub const DOCUMENT_TYPE_LIGHT_DISTRIBUTION_CURVE: &str = "LIGHT_DISTRIBUTION_CURVE";
/// Document type: Installation manual (DQR: MA, BMDG: M01).
pub const DOCUMENT_TYPE_INSTALLATION_MANUAL: &str = "INSTALLATION_MANUAL";
/// Document type: Planning instructions (DQR: PA).
pub const DOCUMENT_TYPE_PLANNING: &str = "PLANNING";
/// Document type: User manual (DQR: IS, BMDG: M02).
pub const DOCUMENT_TYPE_USER_MANUAL: &str = "USER_MANUAL";
/// Document type: Maintenance manual (DQR: WA, BMDG: M03).
pub const DOCUMENT_TYPE_MAINTENANCE_MANUAL: &str = "MAINTENANCE_MANUAL";
/// Document type: Maintenance instructions (DQR: PF).
pub const DOCUMENT_TYPE_MAINTENANCE_INSTRUCTION: &str = "MAINTENANCE_INSTRUCTION";
/// Document type: Other manual (BMDG: M04).
pub const DOCUMENT_TYPE_OTHER_MANUAL: &str = "OTHER_MANUAL";
/// Document type: Spare parts list.
pub const DOCUMENT_TYPE_SPARE_PARTS_LIST: &str = "SPARE_PARTS_LIST";
/// Document type: IE motor efficiency (BMDG: L02).
pub const DOCUMENT_TYPE_MOTOR_EFFICIENCY: &str = "MOTOR_EFFICIENCY";
/// Document type: ECO Label (BMDG: L03).
pub const DOCUMENT_TYPE_ECO_LABEL: &str = "ECO_LABEL";
/// Document type: UBA list (DQR: UP).
pub const DOCUMENT_TYPE_UBA_LIST: &str = "UBA_LIST";
/// Document type: Approval for drinking water (BMDG: A01).
pub const DOCUMENT_TYPE_ACS: &str = "ACS";
/// Document type: Approval for Ex classification (DQR: EX, BMDG: A02).
pub const DOCUMENT_TYPE_EXPLOSION_PROTECTION: &str = "EXPLOSION_PROTECTION";
/// Document type: Other approval/certificate (BMDG: A03).
pub const DOCUMENT_TYPE_CERTIFICATE: &str = "CERTIFICATE";
/// Document type: Certificate of sustainability (DQR: NZ).
pub const DOCUMENT_TYPE_CERTIFICATE_SUSTAINABILITY: &str = "CERTIFICATE_SUSTAINABILITY";
/// Document type: WELL label (DQR: WL).
pub const DOCUMENT_TYPE_WELL_LABEL: &str = "WELL_LABEL";
/// Document type: Fire protection (DQR: BS).
pub const DOCUMENT_TYPE_FIRE_PROTECTION: &str = "FIRE_PROTECTION";
/// Document type: Corrosion protection (DQR: KS).
pub const DOCUMENT_TYPE_CORROSION_PROTECTION: &str = "CORROSION_PROTECTION";
/// Document type: VdS approval (DQR: VD).
pub const DOCUMENT_TYPE_VDS_APPROVAL: &str = "VDS_APPROVAL";
/// Document type: Noise protection verification (DQR: SS).
pub const DOCUMENT_TYPE_NOISE_PROTECTION_VERIFICATION: &str = "NOISE_PROTECTION_VERIFICATION";
/// Document type: Test report lithium batteries (DQR: PL, BMDG: S03).
pub const DOCUMENT_TYPE_TEST_REPORT_LITHIUM_BATTERY: &str = "TEST_REPORT_LITHIUM_BATTERY";
/// Document type: Environmental product declaration / EPD (DQR: EPD).
pub const DOCUMENT_TYPE_ENVIRONMENTAL_PRODUCT_DECLARATION: &str =
    "ENVIRONMENTAL_PRODUCT_DECLARATION";
/// Document type: Environmental code of practice (ECOP).
pub const DOCUMENT_TYPE_ENVIRONMENTAL_CODE_OF_PRACTICE: &str = "ENVIRONMENTAL_CODE_OF_PRACTICE";
/// Document type: German sustainable building quality seal (DQR: QNG).
pub const DOCUMENT_TYPE_SUSTAINABLE_BUILDING_QUALITY_SEAL: &str =
    "SUSTAINABLE_BUILDING_QUALITY_SEAL";
/// Document type: EU Data Act.
pub const DOCUMENT_TYPE_EU_DATA_ACT: &str = "EU_DATA_ACT";

impl ProductDocumentsBlock {
    /// Find a document by its type identifier.
    pub fn find_document_by_type(&self, document_type: &str) -> Option<&Document> {
        self.documents
            .iter()
            .find(|doc| doc.document_type == document_type)
    }
}

// =============================================================================
// urn:sib:product-logistics-1 - Logistics and dangerous goods
// =============================================================================

/// URN for the product logistics block containing packaging and dangerous goods data.
pub const PRODUCT_LOGISTICS_BLOCK_URN: &str = "urn:sib:product-logistics-1";

/// Transportation, storage, and dangerous goods information.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductLogisticsBlock {
    /// Shelf life in months.
    pub shelf_life: Option<Decimal>,
    /// Number of packages.
    pub number_of_packages: Option<Decimal>,
    /// Base package dimensions and weight.
    pub base_package: Option<BasePackage>,
    /// Dangerous goods information.
    pub dangerous_goods: Option<DangerousGoods>,
}

impl BlockDescriptor for ProductLogisticsBlock {
    fn urn() -> &'static str {
        PRODUCT_LOGISTICS_BLOCK_URN
    }
}

/// Package dimensions and weight.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BasePackage {
    /// Length in millimeters.
    pub length: Option<Decimal>,
    /// Width in millimeters.
    pub width: Option<Decimal>,
    /// Height in millimeters.
    pub height: Option<Decimal>,
    /// Weight in kilograms.
    pub weight: Option<Decimal>,
}

/// Dangerous goods information for transportation.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DangerousGoods {
    /// Whether the product contains dangerous goods.
    #[serde(default)]
    pub contains_dangerous_goods: bool,
    /// UN numbers (4-digit codes).
    #[serde(default)]
    pub un_numbers: Vec<String>,
    /// ADR hazard class, e.g. "3" for flammable liquids or "2.1" for flammable gases.
    pub hazard_class: Option<String>,
    /// Transport category (0-4).
    pub transport_category: Option<String>,
    /// Hazard identification number (Kemler code).
    pub hazard_identification_number: Option<String>,
    /// Packing group (I, II, or III).
    pub packing_group: Option<String>,
    /// Proper shipping name (may be translated).
    pub proper_shipping_name: Option<String>,
    /// Technical name (may be translated).
    pub technical_name: Option<String>,
    /// Hazard label codes.
    #[serde(default)]
    pub hazard_labels: Vec<String>,
    /// ADR tunnel restriction code.
    pub tunnel_restriction_code: Option<String>,
    /// German water hazard class (nwg, awg, WGK 1, WGK 2, WGK 3).
    pub water_hazard_class: Option<String>,
    /// Whether limited quantity rules apply.
    #[serde(default)]
    pub limited_quantity: bool,
    /// Package description.
    pub package_description: Option<String>,
    /// Number of packages for dangerous goods shipment.
    pub number_of_packages: Option<Decimal>,
    /// Battery weight in kilograms.
    pub battery_weight: Option<Decimal>,
}

// =============================================================================
// urn:sib:product-regulations-1 - Regulatory compliance
// =============================================================================

/// URN for the product regulations block containing compliance data (WEEE, REACH, CLP, ERP, battery).
pub const PRODUCT_REGULATIONS_BLOCK_URN: &str = "urn:sib:product-regulations-1";

/// Regulatory compliance information for various jurisdictions and regulations.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductRegulationsBlock {
    /// German-specific regulations (UBA).
    pub germany: Option<GermanRegulations>,
    /// WEEE (Waste Electrical and Electronic Equipment) compliance.
    pub weee: Option<WeeeRegulations>,
    /// REACH (Registration, Evaluation, Authorisation and Restriction of Chemicals).
    pub reach: Option<ReachRegulations>,
    /// CLP (Classification, Labelling and Packaging) regulation.
    pub clp: Option<ClpRegulations>,
    /// Battery regulations.
    pub battery: Option<BatteryRegulations>,
    /// ERP (Energy-related Products) regulations.
    pub erp: Option<ErpRegulations>,
}

impl BlockDescriptor for ProductRegulationsBlock {
    fn urn() -> &'static str {
        PRODUCT_REGULATIONS_BLOCK_URN
    }
}

/// German UBA (Umweltbundesamt) regulations.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GermanRegulations {
    /// Whether the product is relevant for UBA registration.
    pub uba_relevant: Option<bool>,
    /// Whether the product is compliant with UBA requirements.
    pub uba_compliant: Option<bool>,
}

/// WEEE (Waste Electrical and Electronic Equipment) compliance.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WeeeRegulations {
    /// WEEE registration number.
    pub weee_number: Option<String>,
    /// WEEE category (temperatureExchangeEquipment, screensAndMonitors, lamps,
    /// largeEquipment, smallEquipment, smallITAndTelecommunicationEquipment).
    pub weee_category: Option<String>,
}

/// REACH (Registration, Evaluation, Authorisation and Restriction of Chemicals).
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReachRegulations {
    /// Whether the product is subject to REACH regulation.
    #[serde(default)]
    pub is_subject_to_reach: bool,
    /// Date of last REACH compliance check.
    #[serde(default, deserialize_with = "crate::dates::optional")]
    pub last_check: Option<Date>,
    /// SCIP database number.
    pub scip_number: Option<String>,
    /// Substances of Very High Concern (SVHC) present in the product.
    #[serde(default)]
    pub svhc_contents: Vec<SvhcContent>,
}

/// A Substance of Very High Concern (SVHC) contained in the product.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SvhcContent {
    /// Name of the substance.
    pub substance_name: String,
    /// CAS (Chemical Abstracts Service) registry number.
    pub cas_number: Option<String>,
    /// Concentration of the substance.
    pub concentration: Option<String>,
}

/// CLP (Classification, Labelling and Packaging) regulation.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ClpRegulations {
    /// Whether the product is classified as hazardous.
    #[serde(default)]
    pub is_hazardous: bool,
    /// Whether the "Warning" signal word applies.
    #[serde(default)]
    pub signal_word_warning: bool,
    /// Whether the "Danger" signal word applies.
    #[serde(default)]
    pub signal_word_danger: bool,
    /// H-statements (hazard statements).
    #[serde(default)]
    pub hazard_statements: Vec<String>,
    /// P-statements (precautionary statements).
    #[serde(default)]
    pub precautionary_statements: Vec<String>,
    /// GHS pictogram codes.
    #[serde(default)]
    pub pictograms: Vec<String>,
    /// Trade name of the product.
    pub trade_name: Option<String>,
    /// Supplemental hazard information.
    pub supplemental_information: Option<String>,
    /// Storage class.
    pub storage_class: Option<String>,
    /// Whether the product is restricted to B2B sales only.
    #[serde(default)]
    pub b2b_only: bool,
}

/// Battery regulations.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BatteryRegulations {
    /// Whether the product contains a battery.
    #[serde(default)]
    pub contains_battery: bool,
    /// List of batteries in the product.
    #[serde(default)]
    pub batteries: Vec<Battery>,
}

/// Information about a battery in the product.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    /// Battery identifier.
    pub id: Option<String>,
    /// Battery type description.
    pub battery_type: Option<String>,
    /// IEC battery code (e.g., "CR2032").
    pub battery_iec_code: Option<String>,
    /// Battery symbol/pictogram identifier.
    pub battery_pictogram: Option<String>,
    /// Battery location: BATTERY, INTERNAL, or SEPARATELY_ENCLOSED.
    pub battery_location: Option<String>,
    /// Number of batteries of this type.
    pub quantity: Option<Decimal>,
    /// Battery weight in kilograms.
    pub weight: Option<Decimal>,
    /// Battery capacity in ampere-hours.
    pub capacity: Option<Decimal>,
    /// Battery voltage.
    pub voltage: Option<Decimal>,
}

/// ERP (Energy-related Products) regulations.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ErpRegulations {
    /// EU energy label images (multiple for different markets/variants).
    #[serde(default)]
    pub erp_label: Vec<Asset>,
    /// Product datasheets for energy labeling (multiple for different markets/variants).
    #[serde(default)]
    pub erp_datasheet: Vec<Asset>,
    /// Energy efficiency classifications.
    #[serde(default)]
    pub classifications: Vec<ErpClassification>,
}

/// An energy efficiency classification.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ErpClassification {
    /// Category of energy efficiency (e.g., "seasonalSpaceHeating", "waterHeating").
    pub category: String,
    /// Energy efficiency class (A+++, A++, A+, A, B, C, D, E, F, G, or IE1-IE5).
    pub class: String,
}

// =============================================================================
// urn:sib:product-faq-1 - Frequently asked questions (Experimental)
// =============================================================================

/// URN for the product FAQ block containing frequently asked questions (experimental).
pub const PRODUCT_FAQ_BLOCK_URN: &str = "urn:sib:product-faq-1";

/// Frequently asked questions about the product.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductFaqBlock {
    /// List of FAQ entries.
    #[serde(default)]
    pub faqs: Vec<FaqEntry>,
}

impl BlockDescriptor for ProductFaqBlock {
    fn urn() -> &'static str {
        PRODUCT_FAQ_BLOCK_URN
    }
}

/// A frequently asked question with answer.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FaqEntry {
    /// The question (may be translated).
    pub question: String,
    /// The answer (may be translated).
    pub answer: String,
    /// Related documents.
    #[serde(default)]
    pub related_documents: Vec<RelatedDocument>,
}

/// A document related to a FAQ entry or maintenance task.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RelatedDocument {
    /// Document label (may be translated).
    pub label: Option<String>,
    /// The document file (PDF only).
    pub document: Asset,
}

// =============================================================================
// urn:sib:product-maintenance-1 - Maintenance information (Experimental)
// =============================================================================

/// URN for the product maintenance block containing maintenance schedules (experimental).
pub const PRODUCT_MAINTENANCE_BLOCK_URN: &str = "urn:sib:product-maintenance-1";

/// Maintenance and replacement schedules.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductMaintenanceBlock {
    /// Product replacement cycle.
    pub replacement_cycle: Option<ReplacementCycle>,
    /// List of maintenance tasks.
    #[serde(default)]
    pub maintenance_tasks: Vec<MaintenanceTask>,
}

impl BlockDescriptor for ProductMaintenanceBlock {
    fn urn() -> &'static str {
        PRODUCT_MAINTENANCE_BLOCK_URN
    }
}

/// Product replacement cycle information.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReplacementCycle {
    /// Interval value.
    pub interval_value: Decimal,
    /// Interval unit: DAYS, MONTHS, or YEARS.
    pub interval_unit: String,
    /// Additional notes (may be translated).
    pub note: Option<String>,
}

/// A scheduled maintenance task.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceTask {
    /// Task name (may be translated).
    pub name: String,
    /// Task description (may be translated).
    pub description: Option<String>,
    /// Interval value.
    pub interval_value: Decimal,
    /// Interval unit: DAYS, MONTHS, or YEARS.
    pub interval_unit: String,
    /// Parts required for this maintenance task.
    #[serde(default)]
    pub required_parts: Vec<RequiredPart>,
    /// Related documents.
    #[serde(default)]
    pub related_documents: Vec<RelatedDocument>,
}

/// A part required for a maintenance task.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequiredPart {
    /// Item number of the required part.
    pub item_number: String,
    /// Part description (may be translated).
    pub description: Option<String>,
}

// =============================================================================
// urn:sib:product-lca-1 - Life Cycle Assessment (Experimental)
// =============================================================================

/// URN for the product LCA block containing life cycle assessment data (experimental).
pub const PRODUCT_LCA_BLOCK_URN: &str = "urn:sib:product-lca-1";

/// Life Cycle Assessment data (EN 15804:2012+A2:2019).
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProductLcaBlock {
    /// Environmental Product Declaration ID (ILCD UUID).
    pub epd_id: Option<String>,
    /// EPD version.
    pub epd_version: Option<String>,
    /// Public registration number assigned by the programme operator.
    pub registration_number: Option<String>,
    /// Name of the programme operator that published the EPD.
    pub programme_operator: Option<String>,
    /// EPD title (may be translated).
    pub title: Option<String>,
    /// Initial publication date of the EPD.
    #[serde(default, deserialize_with = "crate::dates::optional")]
    pub published_at: Option<Date>,
    /// Date of the most recent revision of the EPD.
    #[serde(default, deserialize_with = "crate::dates::optional")]
    pub version_date: Option<Date>,
    /// Validity end date.
    #[serde(default, deserialize_with = "crate::dates::optional")]
    pub valid_to: Option<Date>,
    /// Declared unit quantity (optional — some EPDs use only functional unit).
    pub declared_unit_quantity: Option<Decimal>,
    /// Declared unit: PCE, KGM, MTK, MTQ, MTR, KWH, or SET.
    pub declared_unit_unit: Option<String>,
    /// Functional unit quantity.
    pub functional_unit_quantity: Option<Decimal>,
    /// Functional unit: PCE, KGM, MTK, MTQ, MTR, KWH, or SET.
    pub functional_unit_unit: Option<String>,
    /// Functional unit description.
    pub functional_unit_description: Option<String>,
    /// Reference service life in years.
    pub reference_service_life: Option<Decimal>,
    /// Third party verification: none, internal, or external.
    pub third_party_verification: Option<String>,
    /// LCA scenarios.
    #[serde(default)]
    pub scenarios: Vec<LcaScenario>,
    /// Environmental impact indicators.
    #[serde(default)]
    pub impacts: Vec<LcaImpact>,
}

impl BlockDescriptor for ProductLcaBlock {
    fn urn() -> &'static str {
        PRODUCT_LCA_BLOCK_URN
    }
}

/// An LCA scenario.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LcaScenario {
    /// Scenario identifier.
    pub id: String,
    /// Scenario description (may be translated).
    pub description: Option<String>,
}

/// Environmental impact data for a life cycle stage.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LcaImpact {
    /// Life cycle stage (A1, A2, A3, A1-A3, A4, A5, B1-B7, C1-C4, D).
    pub stage: String,
    /// Whether this stage is declared.
    #[serde(default)]
    pub declared: bool,
    /// Scenario ID if applicable.
    pub scenario: Option<String>,
    // Environmental impact indicators (EN 15804:2012+A2:2019)
    /// Global Warming Potential - fossil (kg CO2 eq).
    #[serde(rename = "GWP_FOSSIL")]
    pub gwp_fossil: Option<Decimal>,
    /// Global Warming Potential - biogenic (kg CO2 eq).
    #[serde(rename = "GWP_BIOGENIC")]
    pub gwp_biogenic: Option<Decimal>,
    /// Global Warming Potential - land use (kg CO2 eq).
    #[serde(rename = "GWP_LULUC")]
    pub gwp_luluc: Option<Decimal>,
    /// Global Warming Potential - total (kg CO2 eq).
    #[serde(rename = "GWP_TOTAL")]
    pub gwp_total: Option<Decimal>,
    /// Ozone Depletion Potential (kg CFC-11 eq).
    #[serde(rename = "ODP")]
    pub odp: Option<Decimal>,
    /// Acidification Potential (mol H+ eq).
    #[serde(rename = "AP")]
    pub ap: Option<Decimal>,
    /// Eutrophication Potential - freshwater (kg P eq).
    #[serde(rename = "EP_FRESHWATER")]
    pub ep_freshwater: Option<Decimal>,
    /// Eutrophication Potential - marine (kg N eq).
    #[serde(rename = "EP_MARINE")]
    pub ep_marine: Option<Decimal>,
    /// Eutrophication Potential - terrestrial (mol N eq).
    #[serde(rename = "EP_TERRESTRIAL")]
    pub ep_terrestrial: Option<Decimal>,
    /// Photochemical Ozone Creation Potential (kg NMVOC eq).
    #[serde(rename = "POCP")]
    pub pocp: Option<Decimal>,
    /// Abiotic Depletion Potential - minerals and metals (kg Sb eq).
    #[serde(rename = "ADP_MINERALS_METALS")]
    pub adp_minerals_metals: Option<Decimal>,
    /// Abiotic Depletion Potential - fossil fuels (MJ).
    #[serde(rename = "ADP_FOSSIL")]
    pub adp_fossil: Option<Decimal>,
    /// Water Deprivation Potential (m³ world eq).
    #[serde(rename = "WDP")]
    pub wdp: Option<Decimal>,
    // Resource use indicators
    /// Primary Energy - renewable, energy (MJ).
    #[serde(rename = "PERE")]
    pub pere: Option<Decimal>,
    /// Primary Energy - renewable, material (MJ).
    #[serde(rename = "PERM")]
    pub perm: Option<Decimal>,
    /// Primary Energy - renewable, total (MJ).
    #[serde(rename = "PERT")]
    pub pert: Option<Decimal>,
    /// Primary Energy - non-renewable, energy (MJ).
    #[serde(rename = "PENRE")]
    pub penre: Option<Decimal>,
    /// Primary Energy - non-renewable, material (MJ).
    #[serde(rename = "PENRM")]
    pub penrm: Option<Decimal>,
    /// Primary Energy - non-renewable, total (MJ).
    #[serde(rename = "PENRT")]
    pub penrt: Option<Decimal>,
    /// Secondary Material (kg).
    #[serde(rename = "SM")]
    pub sm: Option<Decimal>,
    /// Renewable Secondary Fuels (MJ).
    #[serde(rename = "RSF")]
    pub rsf: Option<Decimal>,
    /// Non-renewable Secondary Fuels (MJ).
    #[serde(rename = "NRSF")]
    pub nrsf: Option<Decimal>,
    /// Fresh Water (m³).
    #[serde(rename = "FW")]
    pub fw: Option<Decimal>,
    // Waste indicators
    /// Hazardous Waste Disposed (kg).
    #[serde(rename = "HWD")]
    pub hwd: Option<Decimal>,
    /// Non-hazardous Waste Disposed (kg).
    #[serde(rename = "NHWD")]
    pub nhwd: Option<Decimal>,
    /// Radioactive Waste Disposed (kg).
    #[serde(rename = "RWD")]
    pub rwd: Option<Decimal>,
    // Output flows
    /// Components for Reuse (kg).
    #[serde(rename = "CRU")]
    pub cru: Option<Decimal>,
    /// Materials for Recycling (kg).
    #[serde(rename = "MFR")]
    pub mfr: Option<Decimal>,
    /// Materials for Energy Recovery (kg).
    #[serde(rename = "MER")]
    pub mer: Option<Decimal>,
    /// Exported electrical energy (MJ).
    #[serde(rename = "EEE")]
    pub eee: Option<Decimal>,
    /// Exported thermal energy (MJ).
    #[serde(rename = "EET")]
    pub eet: Option<Decimal>,
    // Additional indicators
    /// Particulate Matter emissions (disease incidence).
    #[serde(rename = "PM")]
    pub pm: Option<Decimal>,
    /// Ionising Radiation (kBq U235 eq).
    #[serde(rename = "IR")]
    pub ir: Option<Decimal>,
    /// Ecotoxicity - freshwater (CTUe).
    #[serde(rename = "ETP_FW")]
    pub etp_fw: Option<Decimal>,
    /// Human Toxicity - cancer (CTUh).
    #[serde(rename = "HTP_C")]
    pub htp_c: Option<Decimal>,
    /// Human Toxicity - non-cancer (CTUh).
    #[serde(rename = "HTP_NC")]
    pub htp_nc: Option<Decimal>,
    /// Soil Quality Potential (dimensionless).
    #[serde(rename = "SQP")]
    pub sqp: Option<Decimal>,
}

// =============================================================================
// urn:sib:links-1 - Entity linking
// =============================================================================

/// URN for the links block containing entity references for external system integration.
pub const LINKS_BLOCK_URN: &str = "urn:sib:links-1";

/// Entity linking mechanism for connecting to other systems.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LinksBlock {
    /// Upward links to parent entities.
    #[serde(default)]
    pub uplinks: Vec<EntityLink>,
    /// Effective date of the links.
    #[serde(default, deserialize_with = "crate::dates::optional")]
    pub effective_date: Option<Date>,
}

impl BlockDescriptor for LinksBlock {
    fn urn() -> &'static str {
        LINKS_BLOCK_URN
    }
}

/// A link to an external entity.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EntityLink {
    /// Type of the linked entity.
    pub entity_type: String,
    /// Identifier of the linked entity.
    pub entity_id: String,
}
