pub mod auth;
pub mod formulas;
pub mod ranges;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Arabic,
    English,
}

impl Language {
    pub fn is_rtl(self) -> bool {
        matches!(self, Language::Arabic)
    }

    pub fn toggle(self) -> Self {
        match self {
            Language::Arabic => Language::English,
            Language::English => Language::Arabic,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Receptionist,
    LabTechnician,
    AdminDoctor,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Receptionist => "receptionist",
            Role::LabTechnician => "lab_technician",
            Role::AdminDoctor => "admin_doctor",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "receptionist" => Role::Receptionist,
            "lab_technician" => Role::LabTechnician,
            _ => Role::AdminDoctor,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Role::Receptionist, Language::Arabic) => "الاستقبال",
            (Role::Receptionist, Language::English) => "Receptionist",
            (Role::LabTechnician, Language::Arabic) => "فني / أخصائي معمل",
            (Role::LabTechnician, Language::English) => "Lab Technician",
            (Role::AdminDoctor, Language::Arabic) => "المدير / دكتور التحاليل",
            (Role::AdminDoctor, Language::English) => "Admin / Lab Director",
        }
    }

    pub fn can_manage_patients_and_orders(self) -> bool {
        matches!(self, Role::Receptionist | Role::AdminDoctor)
    }

    pub fn can_enter_results(self) -> bool {
        matches!(self, Role::LabTechnician | Role::AdminDoctor)
    }

    pub fn can_approve_reports(self) -> bool {
        matches!(self, Role::AdminDoctor)
    }

    pub fn can_view_full_revenue(self) -> bool {
        matches!(self, Role::AdminDoctor)
    }

    pub fn can_manage_admin(self) -> bool {
        matches!(self, Role::AdminDoctor)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub full_name_ar: String,
    pub full_name_en: String,
    pub role: Role,
    pub is_active: bool,
    pub created_at: String,
}

impl User {
    pub fn display_name(&self, lang: Language) -> &str {
        match lang {
            Language::Arabic => {
                if self.full_name_ar.is_empty() {
                    &self.full_name_en
                } else {
                    &self.full_name_ar
                }
            }
            Language::English => {
                if self.full_name_en.is_empty() {
                    &self.full_name_ar
                } else {
                    &self.full_name_en
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabProfile {
    pub id: i64,
    pub name_ar: String,
    pub name_en: String,
    pub tagline_ar: String,
    pub tagline_en: String,
    pub logo_path: Option<String>,
    pub signature_path: Option<String>,
    pub stamp_path: Option<String>,
    pub director_name_ar: String,
    pub director_name_en: String,
    pub director_title_ar: String,
    pub director_title_en: String,
    pub address_ar: String,
    pub address_en: String,
    pub phone: String,
    pub whatsapp: String,
    pub currency_code: String,
    pub currency_symbol_ar: String,
    pub currency_symbol_en: String,
    pub brand_color_hex: String,
    pub pt_control_sec: f64,
    pub pt_isi_factor: f64,
    pub default_home_visit_fee: f64,
    pub setup_completed: bool,
}

impl Default for LabProfile {
    fn default() -> Self {
        Self {
            id: 1,
            name_ar: "معمل الشفاء للتحاليل الطبية".to_string(),
            name_en: "Al-Shifa Medical Laboratories".to_string(),
            tagline_ar: "دقة في التحليل .. ثقة في التشخيص".to_string(),
            tagline_en: "Precision Diagnostics & Clinical Excellence".to_string(),
            logo_path: None,
            signature_path: None,
            stamp_path: None,
            director_name_ar: "د. أحمد محمود".to_string(),
            director_name_en: "Dr. Ahmed Mahmoud".to_string(),
            director_title_ar: "استشاري الباثولوجيا الإكلينيكية".to_string(),
            director_title_en: "Consultant of Clinical Pathology".to_string(),
            address_ar: "القاهرة - مصر".to_string(),
            address_en: "Cairo, Egypt".to_string(),
            phone: "0100-000-0000".to_string(),
            whatsapp: "0100-000-0000".to_string(),
            currency_code: "EGP".to_string(),
            currency_symbol_ar: "ج.م".to_string(),
            currency_symbol_en: "EGP".to_string(),
            brand_color_hex: "#0F766E".to_string(),
            pt_control_sec: 12.0,
            pt_isi_factor: 1.0,
            default_home_visit_fee: 100.0,
            setup_completed: false,
        }
    }
}

impl LabProfile {
    pub fn display_name(&self, lang: Language) -> &str {
        match lang {
            Language::Arabic => &self.name_ar,
            Language::English => &self.name_en,
        }
    }

    pub fn currency_symbol(&self, lang: Language) -> &str {
        match lang {
            Language::Arabic => &self.currency_symbol_ar,
            Language::English => &self.currency_symbol_en,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sex {
    Male,
    Female,
}

impl Sex {
    pub fn as_str(self) -> &'static str {
        match self {
            Sex::Male => "male",
            Sex::Female => "female",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "female" | "f" => Sex::Female,
            _ => Sex::Male,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Sex::Male, Language::Arabic) => "ذكر",
            (Sex::Male, Language::English) => "Male",
            (Sex::Female, Language::Arabic) => "أنثى",
            (Sex::Female, Language::English) => "Female",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Patient {
    pub id: i64,
    pub patient_code: String,
    pub full_name_ar: String,
    pub full_name_en: String,
    pub sex: Sex,
    pub dob: String, // YYYY-MM-DD
    pub is_pregnant: bool,
    pub phone: String,
    pub national_id: String,
    pub notes: String,
    pub created_at: String,
}

impl Patient {
    pub fn display_name(&self, lang: Language) -> &str {
        match lang {
            Language::Arabic => {
                if !self.full_name_ar.trim().is_empty() {
                    &self.full_name_ar
                } else {
                    &self.full_name_en
                }
            }
            Language::English => {
                if !self.full_name_en.trim().is_empty() {
                    &self.full_name_en
                } else {
                    &self.full_name_ar
                }
            }
        }
    }

    pub fn age_days_on(&self, on_date: NaiveDate) -> i32 {
        NaiveDate::parse_from_str(&self.dob, "%Y-%m-%d")
            .map(|d| (on_date - d).num_days().max(0) as i32)
            .unwrap_or(30 * 365)
    }

    pub fn age_display(&self, on_date: NaiveDate, lang: Language) -> String {
        let days = self.age_days_on(on_date);
        if days < 30 {
            match lang {
                Language::Arabic => format!("{days} يوم"),
                Language::English => format!("{days} d"),
            }
        } else if days < 730 {
            let months = days / 30;
            match lang {
                Language::Arabic => format!("{months} شهر"),
                Language::English => format!("{months} mo"),
            }
        } else {
            let years = days / 365;
            match lang {
                Language::Arabic => format!("{years} سنة"),
                Language::English => format!("{years} yrs"),
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferringDoctor {
    pub id: i64,
    pub name_ar: String,
    pub name_en: String,
    pub specialty: String,
    pub phone: String,
    pub clinic_address: String,
    pub commission_pct: f64,
}

impl ReferringDoctor {
    pub fn display_name(&self, lang: Language) -> &str {
        match lang {
            Language::Arabic => {
                if !self.name_ar.is_empty() {
                    &self.name_ar
                } else {
                    &self.name_en
                }
            }
            Language::English => {
                if !self.name_en.is_empty() {
                    &self.name_en
                } else {
                    &self.name_ar
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    pub id: i64,
    pub name_ar: String,
    pub name_en: String,
    pub discount_pct: f64,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestProfile {
    pub id: i64,
    pub code: String,
    pub department: String,
    pub department_ar: String,
    pub name_en: String,
    pub name_ar: String,
    pub price: f64,
    pub is_standalone_orderable: bool,
    pub sample_type_en: String,
    pub sample_type_ar: String,
    pub tube_color: String,
    pub prep_en: String,
    pub prep_ar: String,
    pub description_en: String,
    pub description_ar: String,
    pub procedure_en: String,
    pub procedure_ar: String,
    pub turnaround_hours: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestParameter {
    pub id: i64,
    pub profile_id: i64,
    pub code: String,
    pub name_en: String,
    pub name_ar: String,
    pub unit: String,
    pub value_type: String, // "numeric" | "qualitative"
    pub is_standalone_orderable: bool,
    pub standalone_price: f64,
    pub formula_key: Option<String>,
    pub high_meaning_en: String,
    pub high_meaning_ar: String,
    pub low_meaning_en: String,
    pub low_meaning_ar: String,
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceRange {
    pub id: i64,
    pub parameter_id: i64,
    pub group_label_en: String,
    pub group_label_ar: String,
    pub sex: String, // "any" | "male" | "female"
    pub min_age_days: i32,
    pub max_age_days: i32,
    pub is_pregnant: bool,
    pub low_val: Option<f64>,
    pub high_val: Option<f64>,
    pub critical_low: Option<f64>,
    pub critical_high: Option<f64>,
    pub qualitative_normal: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestPackage {
    pub id: i64,
    pub code: String,
    pub name_en: String,
    pub name_ar: String,
    pub description_en: String,
    pub description_ar: String,
    pub category: String,
    pub package_price: f64,
    pub is_active: bool,
    pub item_labels_en: Vec<String>,
    pub item_labels_ar: Vec<String>,
    pub profile_ids: Vec<i64>,
    pub parameter_ids: Vec<i64>,
    pub individual_sum_price: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Registered,
    SampleCollected,
    InProgress,
    PendingReview,
    Approved,
    Delivered,
    Amended,
}

impl OrderStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            OrderStatus::Registered => "registered",
            OrderStatus::SampleCollected => "sample_collected",
            OrderStatus::InProgress => "in_progress",
            OrderStatus::PendingReview => "pending_review",
            OrderStatus::Approved => "approved",
            OrderStatus::Delivered => "delivered",
            OrderStatus::Amended => "amended",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "sample_collected" => OrderStatus::SampleCollected,
            "in_progress" => OrderStatus::InProgress,
            "pending_review" => OrderStatus::PendingReview,
            "approved" => OrderStatus::Approved,
            "delivered" => OrderStatus::Delivered,
            "amended" => OrderStatus::Amended,
            _ => OrderStatus::Registered,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (OrderStatus::Registered, Language::Arabic) => "مسجل",
            (OrderStatus::Registered, Language::English) => "Registered",
            (OrderStatus::SampleCollected, Language::Arabic) => "تم سحب العينة",
            (OrderStatus::SampleCollected, Language::English) => "Sample Collected",
            (OrderStatus::InProgress, Language::Arabic) => "قيد العمل",
            (OrderStatus::InProgress, Language::English) => "In Progress",
            (OrderStatus::PendingReview, Language::Arabic) => "بانتظار الاعتماد",
            (OrderStatus::PendingReview, Language::English) => "Pending Review",
            (OrderStatus::Approved, Language::Arabic) => "معتمد",
            (OrderStatus::Approved, Language::English) => "Approved",
            (OrderStatus::Delivered, Language::Arabic) => "تم التسليم",
            (OrderStatus::Delivered, Language::English) => "Delivered",
            (OrderStatus::Amended, Language::Arabic) => "معدل",
            (OrderStatus::Amended, Language::English) => "Amended",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResultFlag {
    Pending,
    Normal,
    Low,
    High,
    CriticalLow,
    CriticalHigh,
    QualitativeNormal,
    QualitativeAbnormal,
}

impl ResultFlag {
    pub fn as_str(self) -> &'static str {
        match self {
            ResultFlag::Pending => "pending",
            ResultFlag::Normal => "normal",
            ResultFlag::Low => "low",
            ResultFlag::High => "high",
            ResultFlag::CriticalLow => "critical_low",
            ResultFlag::CriticalHigh => "critical_high",
            ResultFlag::QualitativeNormal => "qual_normal",
            ResultFlag::QualitativeAbnormal => "qual_abnormal",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "normal" => ResultFlag::Normal,
            "low" => ResultFlag::Low,
            "high" => ResultFlag::High,
            "critical_low" => ResultFlag::CriticalLow,
            "critical_high" => ResultFlag::CriticalHigh,
            "qual_normal" => ResultFlag::QualitativeNormal,
            "qual_abnormal" => ResultFlag::QualitativeAbnormal,
            _ => ResultFlag::Pending,
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            ResultFlag::Pending => "",
            ResultFlag::Normal | ResultFlag::QualitativeNormal => "N",
            ResultFlag::Low => "L",
            ResultFlag::High => "H",
            ResultFlag::CriticalLow => "LL!",
            ResultFlag::CriticalHigh => "HH!",
            ResultFlag::QualitativeAbnormal => "ABN",
        }
    }

    pub fn is_abnormal(self) -> bool {
        matches!(
            self,
            ResultFlag::Low
                | ResultFlag::High
                | ResultFlag::CriticalLow
                | ResultFlag::CriticalHigh
                | ResultFlag::QualitativeAbnormal
        )
    }

    pub fn is_critical(self) -> bool {
        matches!(self, ResultFlag::CriticalLow | ResultFlag::CriticalHigh)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaymentMethod {
    Cash,
    Card,
    InstaPay,
    VodafoneCash,
    Insurance,
}

impl PaymentMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            PaymentMethod::Cash => "cash",
            PaymentMethod::Card => "card",
            PaymentMethod::InstaPay => "instapay",
            PaymentMethod::VodafoneCash => "vodafone_cash",
            PaymentMethod::Insurance => "insurance",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "card" => PaymentMethod::Card,
            "instapay" => PaymentMethod::InstaPay,
            "vodafone_cash" => PaymentMethod::VodafoneCash,
            "insurance" => PaymentMethod::Insurance,
            _ => PaymentMethod::Cash,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (PaymentMethod::Cash, Language::Arabic) => "نقدي (كاش)",
            (PaymentMethod::Cash, Language::English) => "Cash",
            (PaymentMethod::Card, Language::Arabic) => "بطاقة بنكية",
            (PaymentMethod::Card, Language::English) => "Card",
            (PaymentMethod::InstaPay, Language::Arabic) => "إنستا باي (InstaPay)",
            (PaymentMethod::InstaPay, Language::English) => "InstaPay",
            (PaymentMethod::VodafoneCash, Language::Arabic) => "فودافون كاش",
            (PaymentMethod::VodafoneCash, Language::English) => "Vodafone Cash",
            (PaymentMethod::Insurance, Language::Arabic) => "تأمين / تعاقد",
            (PaymentMethod::Insurance, Language::English) => "Insurance / Contract",
        }
    }

    pub const ALL: [PaymentMethod; 5] = [
        PaymentMethod::Cash,
        PaymentMethod::Card,
        PaymentMethod::InstaPay,
        PaymentMethod::VodafoneCash,
        PaymentMethod::Insurance,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub id: i64,
    pub order_id: i64,
    pub item_kind: String, // "package" | "profile" | "parameter"
    pub package_id: Option<i64>,
    pub profile_id: Option<i64>,
    pub parameter_id: Option<i64>,
    pub label_en: String,
    pub label_ar: String,
    pub unit_price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResultRow {
    pub id: i64,
    pub order_id: i64,
    pub parameter_id: i64,
    pub parameter_code: String,
    pub parameter_name_en: String,
    pub parameter_name_ar: String,
    pub profile_id: i64,
    pub profile_name_en: String,
    pub profile_name_ar: String,
    pub department: String,
    pub department_ar: String,
    pub unit: String,
    pub value_type: String,
    pub formula_key: Option<String>,
    pub raw_value: String,
    pub numeric_value: Option<f64>,
    pub flag: ResultFlag,
    pub is_auto_calculated: bool,
    pub is_manual_override: bool,
    pub matched_range_text: String,
    pub range_low: Option<f64>,
    pub range_high: Option<f64>,
    pub previous_value: Option<String>,
    pub note: String,
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabOrder {
    pub id: i64,
    pub order_number: String,
    pub patient_id: i64,
    pub patient_name_ar: String,
    pub patient_name_en: String,
    pub patient_code: String,
    pub patient_sex: Sex,
    pub patient_dob: String,
    pub patient_is_pregnant: bool,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
    pub contract_id: Option<i64>,
    pub contract_name: Option<String>,
    pub status: OrderStatus,
    pub is_home_visit: bool,
    pub home_visit_fee: f64,
    pub subtotal: f64,
    pub discount_amount: f64,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub created_by: i64,
    pub approved_by: Option<i64>,
    pub approved_by_name: Option<String>,
    pub approved_at: Option<String>,
    pub clinical_comment: String,
    pub created_at: String,
    pub has_critical: bool,
    pub result_count: i64,
    pub filled_count: i64,
}

impl LabOrder {
    pub fn remaining_balance(&self) -> f64 {
        (self.total_amount - self.paid_amount).max(0.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub id: i64,
    pub order_id: i64,
    pub amount: f64,
    pub method: PaymentMethod,
    pub received_by: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub today_orders: i64,
    pub pending_samples: i64,
    pub in_progress: i64,
    pub pending_review: i64,
    pub critical_alerts: i64,
    pub today_revenue_billed: f64,
    pub today_collected: f64,
    pub total_outstanding: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorRevenueRow {
    pub doctor_id: i64,
    pub name_ar: String,
    pub name_en: String,
    pub specialty: String,
    pub order_count: i64,
    pub total_billed: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopItemRow {
    pub label_en: String,
    pub label_ar: String,
    pub count: i64,
    pub revenue: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevenueSummary {
    pub date_from: String,
    pub date_to: String,
    pub order_count: i64,
    pub gross_subtotal: f64,
    pub total_discounts: f64,
    pub home_visit_total: f64,
    pub net_billed: f64,
    pub total_collected: f64,
    pub total_outstanding: f64,
    pub by_method: Vec<(PaymentMethod, f64)>,
    pub by_doctor: Vec<DoctorRevenueRow>,
    pub top_items: Vec<TopItemRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: i64,
    pub user_name: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub details: String,
    pub created_at: String,
}
