pub mod theme;
pub mod views;
pub mod widgets;

use crate::db::repo::{CreateOrderInput, NewPatientInput, OrderSelection};
use crate::db::Database;
use crate::domain::formulas::{recompute_derived_results, ClinicalWarning, FormulaContext};
use crate::domain::ranges::{evaluate_result, match_reference_range};
use crate::domain::{
    AuditLogEntry, Contract, DashboardStats, LabOrder, LabProfile, Language, OrderStatus, Patient,
    PaymentMethod, ReferenceRange, ReferringDoctor, RevenueSummary, Role, Sex, TestPackage,
    TestParameter, TestProfile, TestResultRow, User,
};
use crate::i18n::tr;
use crate::reports::config::{HeaderStyle, ReceiptFormat, ReportLanguageMode, ReportTemplateConfig};
use crate::reports::generator::{
    generate_intake_receipt, generate_lab_report, generate_revenue_report,
    render_sample_report_preview_png,
};
use crate::reports::printer::{dispatch_pdf_to_os, save_pdf};
use chrono::{Duration, Local, NaiveDate};
use iced::widget::{button, column, container, image, row, scrollable, Space};
use iced::{Alignment, Element, Length, Task, Theme};
use std::collections::HashMap;
use theme::{palette, Palette};
use widgets::txt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Patients,
    NewOrder,
    Worklist,
    ResultEntry,
    Encyclopedia,
    Finance,
    ReportDesigner,
    Admin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogTab {
    Packages,
    Profiles,
    SingleTests,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeSimGroup {
    Newborn,
    Infant,
    Child,
    TeenMale,
    TeenFemale,
    AdultMale,
    AdultFemale,
    Pregnant,
}

impl AgeSimGroup {
    pub const ALL: [AgeSimGroup; 8] = [
        AgeSimGroup::Newborn,
        AgeSimGroup::Infant,
        AgeSimGroup::Child,
        AgeSimGroup::TeenMale,
        AgeSimGroup::TeenFemale,
        AgeSimGroup::AdultMale,
        AgeSimGroup::AdultFemale,
        AgeSimGroup::Pregnant,
    ];

    pub fn params(self) -> (i32, Sex, bool) {
        match self {
            AgeSimGroup::Newborn => (7, Sex::Male, false),
            AgeSimGroup::Infant => (180, Sex::Male, false),
            AgeSimGroup::Child => (7 * 365, Sex::Male, false),
            AgeSimGroup::TeenMale => (15 * 365, Sex::Male, false),
            AgeSimGroup::TeenFemale => (15 * 365, Sex::Female, false),
            AgeSimGroup::AdultMale => (32 * 365, Sex::Male, false),
            AgeSimGroup::AdultFemale => (32 * 365, Sex::Female, false),
            AgeSimGroup::Pregnant => (28 * 365, Sex::Female, true),
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (AgeSimGroup::Newborn, Language::Arabic) => "حديثي الولادة (7 أيام)",
            (AgeSimGroup::Newborn, Language::English) => "Newborn (7d)",
            (AgeSimGroup::Infant, Language::Arabic) => "رضيع (6 شهور)",
            (AgeSimGroup::Infant, Language::English) => "Infant (6m)",
            (AgeSimGroup::Child, Language::Arabic) => "طفل (7 سنوات)",
            (AgeSimGroup::Child, Language::English) => "Child (7y)",
            (AgeSimGroup::TeenMale, Language::Arabic) => "مراهق ذكر (15 سنة)",
            (AgeSimGroup::TeenMale, Language::English) => "Teen Male (15y)",
            (AgeSimGroup::TeenFemale, Language::Arabic) => "مراهقة أنثى (15 سنة)",
            (AgeSimGroup::TeenFemale, Language::English) => "Teen Female (15y)",
            (AgeSimGroup::AdultMale, Language::Arabic) => "رجل بالغ",
            (AgeSimGroup::AdultMale, Language::English) => "Adult Male",
            (AgeSimGroup::AdultFemale, Language::Arabic) => "امرأة بالغة",
            (AgeSimGroup::AdultFemale, Language::English) => "Adult Female",
            (AgeSimGroup::Pregnant, Language::Arabic) => "سيدة حامل",
            (AgeSimGroup::Pregnant, Language::English) => "Pregnant",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    // Global
    ToggleLanguage,
    ToggleDarkMode,
    Navigate(Screen),
    Logout,
    ClearToast,

    // Login
    LoginUserChanged(String),
    LoginPassChanged(String),
    QuickFillRole(&'static str, &'static str),
    SubmitLogin,

    // Patients
    PatientSearchChanged(String),
    PatientFormNameAr(String),
    PatientFormNameEn(String),
    PatientFormSex(Sex),
    PatientFormAgeYears(String),
    PatientFormDob(String),
    PatientFormPregnant(bool),
    PatientFormPhone(String),
    PatientFormNationalId(String),
    PatientFormNotes(String),
    SavePatient,
    SelectPatientHistory(i64),
    StartOrderForPatient(i64),

    // New Order
    OrderCatalogTab(CatalogTab),
    OrderCatalogSearch(String),
    TogglePackageSelection(i64),
    ToggleProfileSelection(i64),
    ToggleParameterSelection(i64),
    OrderSelectDoctor(Option<i64>),
    OrderSelectContract(Option<i64>),
    OrderToggleHomeVisit(bool),
    OrderExtraDiscountChanged(String),
    OrderInitialPaymentChanged(String),
    OrderPaymentMethodChanged(PaymentMethod),
    OrderCommentChanged(String),
    SubmitNewOrder(bool), // bool = also print intake slip

    // Worklist & Result Entry
    WorklistSearchChanged(String),
    WorklistStatusFilter(Option<OrderStatus>),
    OpenOrderResults(i64),
    ResultValueChanged(usize, String),
    ResultResetAuto(usize),
    ResultCommentChanged(String),
    SaveOrderResults,
    SetOrderStatus(OrderStatus),
    PrintOrderReport(bool), // true = print, false = export/open PDF
    PrintIntakeSlip(i64),
    JumpToEncyclopedia(i64),

    // Encyclopedia
    EncycSearchChanged(String),
    EncycDeptFilter(Option<String>),
    EncycSelectProfile(i64),
    EncycAgeSim(AgeSimGroup),

    // Finance & Doctors
    FinanceFromChanged(String),
    FinanceToChanged(String),
    RefreshFinance,
    CollectRemainingBalance(i64),
    PrintRevenueReport,
    DocNameArChanged(String),
    DocNameEnChanged(String),
    DocSpecialtyChanged(String),
    DocPhoneChanged(String),
    AddReferringDoctor,

    // Report Designer & Lab Branding
    BrandNameAr(String),
    BrandNameEn(String),
    BrandTaglineAr(String),
    BrandTaglineEn(String),
    BrandDirectorAr(String),
    BrandDirectorEn(String),
    BrandDirectorTitleAr(String),
    BrandDirectorTitleEn(String),
    BrandAddressAr(String),
    BrandAddressEn(String),
    BrandPhone(String),
    BrandWhatsapp(String),
    BrandColorHex(String),
    PickLogoFile,
    ClearLogoFile,
    PickSignatureFile,
    PickStampFile,
    ReportLangMode(ReportLanguageMode),
    ReportHeaderStyle(HeaderStyle),
    ReportLetterheadTop(String),
    ReportLetterheadBottom(String),
    ReportToggleRangeBar(bool),
    ReportToggleFlagBadges(bool),
    ReportTogglePrevResult(bool),
    ReportToggleQr(bool),
    ReportToggleSignature(bool),
    ReportToggleDisclaimer(bool),
    ReportTogglePageBreak(bool),
    ReportReceiptFormat(ReceiptFormat),
    SaveBrandingAndTemplate,
    RefreshReportPreview,

    // Admin
    AdminProfilePriceInput(i64, String),
    AdminSaveProfilePrice(i64),
    AdminPackagePriceInput(i64, String),
    AdminSavePackagePrice(i64),
    AdminNewUserUsername(String),
    AdminNewUserPassword(String),
    AdminNewUserNameAr(String),
    AdminNewUserNameEn(String),
    AdminNewUserRole(Role),
    AdminCreateUser,
    AdminToggleUserActive(i64, bool),
    AdminBackupDatabase,
}

pub struct LabApp {
    pub db: Database,
    pub lang: Language,
    pub dark_mode: bool,
    pub screen: Screen,
    pub current_user: Option<User>,
    pub lab_profile: LabProfile,
    pub report_config: ReportTemplateConfig,
    pub logo_handle: Option<image::Handle>,
    pub toast: Option<(String, bool)>, // (message, is_error)

    // Login state
    pub login_username: String,
    pub login_password: String,
    pub login_error: Option<String>,

    // Cached lists
    pub stats: DashboardStats,
    pub patients: Vec<Patient>,
    pub doctors: Vec<ReferringDoctor>,
    pub contracts: Vec<Contract>,
    pub profiles: Vec<TestProfile>,
    pub all_parameters: Vec<TestParameter>,
    pub packages: Vec<TestPackage>,
    pub orders: Vec<LabOrder>,
    pub users: Vec<User>,
    pub audit_logs: Vec<AuditLogEntry>,

    // Patient screen state
    pub patient_search: String,
    pub pt_name_ar: String,
    pub pt_name_en: String,
    pub pt_sex: Sex,
    pub pt_age_years: String,
    pub pt_dob: String,
    pub pt_pregnant: bool,
    pub pt_phone: String,
    pub pt_national_id: String,
    pub pt_notes: String,
    pub selected_patient_id: Option<i64>,
    pub selected_patient_orders: Vec<LabOrder>,

    // New Order state
    pub order_patient: Option<Patient>,
    pub order_catalog_tab: CatalogTab,
    pub order_catalog_search: String,
    pub selected_package_ids: Vec<i64>,
    pub selected_profile_ids: Vec<i64>,
    pub selected_param_ids: Vec<i64>,
    pub order_doctor_id: Option<i64>,
    pub order_contract_id: Option<i64>,
    pub order_is_home_visit: bool,
    pub order_extra_discount: String,
    pub order_initial_payment: String,
    pub order_payment_method: PaymentMethod,
    pub order_comment: String,

    // Worklist & Result Entry state
    pub worklist_search: String,
    pub worklist_status_filter: Option<OrderStatus>,
    pub active_order: Option<LabOrder>,
    pub active_results: Vec<TestResultRow>,
    pub active_warnings: Vec<ClinicalWarning>,
    pub active_comment: String,

    // Encyclopedia state
    pub encyc_search: String,
    pub encyc_dept_filter: Option<String>,
    pub encyc_selected_profile_id: Option<i64>,
    pub encyc_params: Vec<TestParameter>,
    pub encyc_ranges: HashMap<i64, Vec<ReferenceRange>>,
    pub encyc_age_sim: AgeSimGroup,

    // Finance state
    pub finance_from: String,
    pub finance_to: String,
    pub revenue_summary: RevenueSummary,
    pub doc_name_ar: String,
    pub doc_name_en: String,
    pub doc_specialty: String,
    pub doc_phone: String,

    // Report Designer state
    pub letterhead_top_input: String,
    pub letterhead_bottom_input: String,
    pub preview_handle: Option<image::Handle>,

    // Admin state
    pub admin_profile_prices: HashMap<i64, String>,
    pub admin_package_prices: HashMap<i64, String>,
    pub new_user_username: String,
    pub new_user_password: String,
    pub new_user_name_ar: String,
    pub new_user_name_en: String,
    pub new_user_role: Role,
}

impl LabApp {
    pub fn boot() -> (Self, Task<Message>) {
        let db_path = Database::default_db_path();
        let db = Database::open(&db_path).expect("Failed to initialize SQLite database");
        let lab_profile = db.get_lab_profile().unwrap_or_default();
        let report_config = db.get_report_config().unwrap_or_default();
        let logo_handle = load_image_handle(&lab_profile.logo_path);

        let stats = db.get_dashboard_stats().unwrap_or(DashboardStats {
            today_orders: 0,
            pending_samples: 0,
            in_progress: 0,
            pending_review: 0,
            critical_alerts: 0,
            today_revenue_billed: 0.0,
            today_collected: 0.0,
            total_outstanding: 0.0,
        });
        let patients = db.search_patients("").unwrap_or_default();
        let doctors = db.list_doctors().unwrap_or_default();
        let contracts = db.list_contracts().unwrap_or_default();
        let profiles = db.list_profiles().unwrap_or_default();
        let all_parameters = db.list_all_parameters().unwrap_or_default();
        let packages = db.list_packages().unwrap_or_default();
        let orders = db.list_orders(None, None, None).unwrap_or_default();
        let users = db.list_users().unwrap_or_default();
        let audit_logs = db.list_audit_logs(50).unwrap_or_default();

        let today = Local::now().format("%Y-%m-%d").to_string();
        let revenue_summary = db.get_revenue_summary(&today, &today).unwrap_or(RevenueSummary {
            date_from: today.clone(),
            date_to: today.clone(),
            order_count: 0,
            gross_subtotal: 0.0,
            total_discounts: 0.0,
            home_visit_total: 0.0,
            net_billed: 0.0,
            total_collected: 0.0,
            total_outstanding: 0.0,
            by_method: Vec::new(),
            by_doctor: Vec::new(),
            top_items: Vec::new(),
        });

        let first_prof_id = profiles.first().map(|p| p.id);
        let mut admin_profile_prices = HashMap::new();
        for p in &profiles {
            admin_profile_prices.insert(p.id, format!("{:.0}", p.price));
        }
        let mut admin_package_prices = HashMap::new();
        for pkg in &packages {
            admin_package_prices.insert(pkg.id, format!("{:.0}", pkg.package_price));
        }

        let mut app = Self {
            db,
            lang: Language::Arabic,
            dark_mode: false,
            screen: Screen::Dashboard,
            current_user: None,
            letterhead_top_input: format!("{:.0}", report_config.letterhead_top_mm),
            letterhead_bottom_input: format!("{:.0}", report_config.letterhead_bottom_mm),
            lab_profile,
            report_config,
            logo_handle,
            toast: None,
            login_username: "admin".into(),
            login_password: String::new(),
            login_error: None,
            stats,
            patients,
            doctors,
            contracts,
            profiles,
            all_parameters,
            packages,
            orders,
            users,
            audit_logs,
            patient_search: String::new(),
            pt_name_ar: String::new(),
            pt_name_en: String::new(),
            pt_sex: Sex::Male,
            pt_age_years: "30".into(),
            pt_dob: (Local::now().date_naive() - Duration::days(30 * 365))
                .format("%Y-%m-%d")
                .to_string(),
            pt_pregnant: false,
            pt_phone: String::new(),
            pt_national_id: String::new(),
            pt_notes: String::new(),
            selected_patient_id: None,
            selected_patient_orders: Vec::new(),
            order_patient: None,
            order_catalog_tab: CatalogTab::Packages,
            order_catalog_search: String::new(),
            selected_package_ids: Vec::new(),
            selected_profile_ids: Vec::new(),
            selected_param_ids: Vec::new(),
            order_doctor_id: None,
            order_contract_id: None,
            order_is_home_visit: false,
            order_extra_discount: "0".into(),
            order_initial_payment: String::new(),
            order_payment_method: PaymentMethod::Cash,
            order_comment: String::new(),
            worklist_search: String::new(),
            worklist_status_filter: None,
            active_order: None,
            active_results: Vec::new(),
            active_warnings: Vec::new(),
            active_comment: String::new(),
            encyc_search: String::new(),
            encyc_dept_filter: None,
            encyc_selected_profile_id: first_prof_id,
            encyc_params: Vec::new(),
            encyc_ranges: HashMap::new(),
            encyc_age_sim: AgeSimGroup::AdultMale,
            finance_from: today.clone(),
            finance_to: today,
            revenue_summary,
            doc_name_ar: String::new(),
            doc_name_en: String::new(),
            doc_specialty: String::new(),
            doc_phone: String::new(),
            preview_handle: None,
            admin_profile_prices,
            admin_package_prices,
            new_user_username: String::new(),
            new_user_password: String::new(),
            new_user_name_ar: String::new(),
            new_user_name_en: String::new(),
            new_user_role: Role::LabTechnician,
        };

        if let Some(pid) = first_prof_id {
            app.load_encyclopedia_profile(pid);
        }

        (app, Task::none())
    }

    pub fn title(&self) -> String {
        format!("{} — LIMS", self.lab_profile.display_name(self.lang))
    }

    pub fn theme(&self) -> Theme {
        if self.dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        }
    }

    pub fn refresh_all(&mut self) {
        if let Ok(s) = self.db.get_dashboard_stats() {
            self.stats = s;
        }
        if let Ok(p) = self.db.search_patients(&self.patient_search) {
            self.patients = p;
        }
        if let Ok(o) = self
            .db
            .list_orders(self.worklist_status_filter, None, Some(&self.worklist_search))
        {
            self.orders = o;
        }
        if let Ok(d) = self.db.list_doctors() {
            self.doctors = d;
        }
        if let Ok(u) = self.db.list_users() {
            self.users = u;
        }
        if let Ok(a) = self.db.list_audit_logs(60) {
            self.audit_logs = a;
        }
        if let Ok(r) = self.db.get_revenue_summary(&self.finance_from, &self.finance_to) {
            self.revenue_summary = r;
        }
    }

    fn load_encyclopedia_profile(&mut self, profile_id: i64) {
        self.encyc_selected_profile_id = Some(profile_id);
        self.encyc_params = self
            .db
            .list_parameters_for_profile(profile_id)
            .unwrap_or_default();
        self.encyc_ranges.clear();
        for p in &self.encyc_params {
            if let Ok(r) = self.db.list_ranges_for_parameter(p.id) {
                self.encyc_ranges.insert(p.id, r);
            }
        }
    }

    fn refresh_report_preview(&mut self) {
        match render_sample_report_preview_png(&self.lab_profile, &self.report_config) {
            Ok(png_bytes) => {
                self.preview_handle = Some(image::Handle::from_bytes(png_bytes));
            }
            Err(e) => {
                self.toast = Some((format!("Preview error: {e}"), true));
            }
        }
    }

    pub fn recompute_active_results(&mut self, edited_code: Option<String>) {
        let Some(order) = self.active_order.clone() else {
            return;
        };
        let order_date = NaiveDate::parse_from_str(
            order.created_at.get(..10).unwrap_or("2026-01-01"),
            "%Y-%m-%d",
        )
        .unwrap_or_else(|_| Local::now().date_naive());
        let age_days = NaiveDate::parse_from_str(&order.patient_dob, "%Y-%m-%d")
            .map(|d| (order_date - d).num_days().max(0) as i32)
            .unwrap_or(30 * 365);

        let ctx = FormulaContext {
            age_years: age_days as f64 / 365.25,
            sex: order.patient_sex,
            pt_control_sec: self.lab_profile.pt_control_sec,
            pt_isi_factor: self.lab_profile.pt_isi_factor,
            last_edited_code: edited_code,
        };
        self.active_warnings = recompute_derived_results(&mut self.active_results, &ctx);

        // Live re-evaluate Normal/High/Low/Critical flags
        for row in &mut self.active_results {
            if let Ok(ranges) = self.db.list_ranges_for_parameter(row.parameter_id) {
                let matched = match_reference_range(
                    &ranges,
                    age_days,
                    order.patient_sex,
                    order.patient_is_pregnant,
                );
                row.numeric_value = row.raw_value.trim().parse::<f64>().ok();
                row.flag = evaluate_result(&row.raw_value, row.numeric_value, matched);
            }
        }
    }

    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::ToggleLanguage => {
                self.lang = self.lang.toggle();
            }
            Message::ToggleDarkMode => {
                self.dark_mode = !self.dark_mode;
            }
            Message::ClearToast => {
                self.toast = None;
            }
            Message::Logout => {
                self.current_user = None;
                self.login_password.clear();
                self.screen = Screen::Dashboard;
            }
            Message::Navigate(scr) => {
                self.screen = scr;
                self.toast = None;
                match scr {
                    Screen::Dashboard | Screen::Worklist | Screen::Finance | Screen::Admin => {
                        self.refresh_all();
                    }
                    Screen::ReportDesigner => {
                        if self.preview_handle.is_none() {
                            self.refresh_report_preview();
                        }
                    }
                    _ => {}
                }
            }

            // ---- LOGIN ----
            Message::LoginUserChanged(v) => self.login_username = v,
            Message::LoginPassChanged(v) => self.login_password = v,
            Message::QuickFillRole(u, p) => {
                self.login_username = u.to_string();
                self.login_password = p.to_string();
                self.login_error = None;
            }
            Message::SubmitLogin => {
                match self.db.authenticate_user(&self.login_username, &self.login_password) {
                    Ok(Some(user)) => {
                        self.current_user = Some(user);
                        self.login_error = None;
                        self.screen = Screen::Dashboard;
                        self.refresh_all();
                    }
                    Ok(None) => {
                        self.login_error = Some(
                            tr(
                                self.lang,
                                "اسم المستخدم أو كلمة المرور غير صحيحة",
                                "Invalid username or password",
                            )
                            .to_string(),
                        );
                    }
                    Err(e) => self.login_error = Some(e.to_string()),
                }
            }

            // ---- PATIENTS ----
            Message::PatientSearchChanged(q) => {
                self.patient_search = q;
                self.patients = self.db.search_patients(&self.patient_search).unwrap_or_default();
            }
            Message::PatientFormNameAr(v) => self.pt_name_ar = v,
            Message::PatientFormNameEn(v) => self.pt_name_en = v,
            Message::PatientFormSex(s) => {
                self.pt_sex = s;
                if s == Sex::Male {
                    self.pt_pregnant = false;
                }
            }
            Message::PatientFormAgeYears(v) => {
                self.pt_age_years = v.clone();
                if let Ok(yrs) = v.trim().parse::<f64>() {
                    if (0.0..=120.0).contains(&yrs) {
                        let days = (yrs * 365.25).round() as i64;
                        let dob = Local::now().date_naive() - Duration::days(days);
                        self.pt_dob = dob.format("%Y-%m-%d").to_string();
                    }
                }
            }
            Message::PatientFormDob(v) => self.pt_dob = v,
            Message::PatientFormPregnant(b) => self.pt_pregnant = b,
            Message::PatientFormPhone(v) => self.pt_phone = v,
            Message::PatientFormNationalId(v) => self.pt_national_id = v,
            Message::PatientFormNotes(v) => self.pt_notes = v,
            Message::SavePatient => {
                if self.pt_name_ar.trim().is_empty() && self.pt_name_en.trim().is_empty() {
                    self.toast = Some((
                        tr(self.lang, "يرجى إدخال اسم المريض", "Please enter patient name").into(),
                        true,
                    ));
                    return Task::none();
                }
                let input = NewPatientInput {
                    full_name_ar: if self.pt_name_ar.trim().is_empty() {
                        self.pt_name_en.clone()
                    } else {
                        self.pt_name_ar.clone()
                    },
                    full_name_en: if self.pt_name_en.trim().is_empty() {
                        self.pt_name_ar.clone()
                    } else {
                        self.pt_name_en.clone()
                    },
                    sex: self.pt_sex,
                    dob: self.pt_dob.clone(),
                    is_pregnant: self.pt_pregnant,
                    phone: self.pt_phone.clone(),
                    national_id: self.pt_national_id.clone(),
                    notes: self.pt_notes.clone(),
                };
                let actor_id = self.current_user.as_ref().map(|u| u.id);
                match self.db.create_patient(&input, actor_id) {
                    Ok(pt) => {
                        self.toast = Some((
                            format!(
                                "{} ({})",
                                tr(self.lang, "تم تسجيل المريض بنجاح", "Patient registered"),
                                pt.patient_code
                            ),
                            false,
                        ));
                        self.pt_name_ar.clear();
                        self.pt_name_en.clear();
                        self.pt_phone.clear();
                        self.pt_national_id.clear();
                        self.pt_notes.clear();
                        self.selected_patient_id = Some(pt.id);
                        self.refresh_all();
                    }
                    Err(e) => self.toast = Some((e.to_string(), true)),
                }
            }
            Message::SelectPatientHistory(pid) => {
                self.selected_patient_id = Some(pid);
                self.selected_patient_orders =
                    self.db.list_orders(None, Some(pid), None).unwrap_or_default();
            }
            Message::StartOrderForPatient(pid) => {
                if let Ok(pt) = self.db.get_patient(pid) {
                    self.order_patient = Some(pt);
                    self.selected_package_ids.clear();
                    self.selected_profile_ids.clear();
                    self.selected_param_ids.clear();
                    self.order_extra_discount = "0".into();
                    self.order_initial_payment.clear();
                    self.order_is_home_visit = false;
                    self.order_comment.clear();
                    self.screen = Screen::NewOrder;
                }
            }

            // ---- NEW ORDER ----
            Message::OrderCatalogTab(t) => self.order_catalog_tab = t,
            Message::OrderCatalogSearch(q) => self.order_catalog_search = q,
            Message::TogglePackageSelection(id) => toggle_vec(&mut self.selected_package_ids, id),
            Message::ToggleProfileSelection(id) => toggle_vec(&mut self.selected_profile_ids, id),
            Message::ToggleParameterSelection(id) => toggle_vec(&mut self.selected_param_ids, id),
            Message::OrderSelectDoctor(id) => self.order_doctor_id = id,
            Message::OrderSelectContract(id) => self.order_contract_id = id,
            Message::OrderToggleHomeVisit(b) => self.order_is_home_visit = b,
            Message::OrderExtraDiscountChanged(v) => self.order_extra_discount = v,
            Message::OrderInitialPaymentChanged(v) => self.order_initial_payment = v,
            Message::OrderPaymentMethodChanged(m) => self.order_payment_method = m,
            Message::OrderCommentChanged(v) => self.order_comment = v,
            Message::SubmitNewOrder(print_slip) => {
                let Some(pt) = self.order_patient.clone() else {
                    self.toast = Some((
                        tr(self.lang, "يرجى اختيار مريض أولاً", "Please select a patient first").into(),
                        true,
                    ));
                    return Task::none();
                };
                let mut selections = Vec::new();
                for &id in &self.selected_package_ids {
                    selections.push(OrderSelection::Package(id));
                }
                for &id in &self.selected_profile_ids {
                    selections.push(OrderSelection::Profile(id));
                }
                for &id in &self.selected_param_ids {
                    selections.push(OrderSelection::Parameter(id));
                }
                if selections.is_empty() {
                    self.toast = Some((
                        tr(self.lang, "اختر باقة أو تحليل واحد على الأقل", "Select at least one package or test").into(),
                        true,
                    ));
                    return Task::none();
                }
                let extra_disc = self.order_extra_discount.trim().parse::<f64>().unwrap_or(0.0);
                let init_pay = self.order_initial_payment.trim().parse::<f64>().unwrap_or(0.0);
                let actor_id = self.current_user.as_ref().map(|u| u.id).unwrap_or(1);

                let input = CreateOrderInput {
                    patient_id: pt.id,
                    doctor_id: self.order_doctor_id,
                    contract_id: self.order_contract_id,
                    selections,
                    is_home_visit: self.order_is_home_visit,
                    home_visit_fee: self.lab_profile.default_home_visit_fee,
                    extra_discount: extra_disc,
                    initial_payment: init_pay,
                    payment_method: self.order_payment_method,
                    clinical_comment: self.order_comment.clone(),
                    created_by: actor_id,
                };
                match self.db.create_order(&input) {
                    Ok(order) => {
                        let oid = order.id;
                        self.toast = Some((
                            format!(
                                "{} {}",
                                tr(self.lang, "تم إنشاء الطلب بنجاح:", "Order created:"),
                                order.order_number
                            ),
                            false,
                        ));
                        self.selected_package_ids.clear();
                        self.selected_profile_ids.clear();
                        self.selected_param_ids.clear();
                        self.refresh_all();
                        if print_slip {
                            return self.update(Message::PrintIntakeSlip(oid));
                        }
                        self.screen = Screen::Worklist;
                    }
                    Err(e) => self.toast = Some((e.to_string(), true)),
                }
            }

            // ---- WORKLIST & RESULT ENTRY ----
            Message::WorklistSearchChanged(q) => {
                self.worklist_search = q;
                self.orders = self
                    .db
                    .list_orders(self.worklist_status_filter, None, Some(&self.worklist_search))
                    .unwrap_or_default();
            }
            Message::WorklistStatusFilter(st) => {
                self.worklist_status_filter = st;
                self.orders = self
                    .db
                    .list_orders(self.worklist_status_filter, None, Some(&self.worklist_search))
                    .unwrap_or_default();
            }
            Message::OpenOrderResults(oid) => {
                if let (Ok(order), Ok(results)) =
                    (self.db.get_order(oid), self.db.list_order_results(oid))
                {
                    self.active_comment = order.clinical_comment.clone();
                    self.active_order = Some(order);
                    self.active_results = results;
                    self.recompute_active_results(None);
                    self.screen = Screen::ResultEntry;
                }
            }
            Message::ResultValueChanged(idx, val) => {
                if let Some(row) = self.active_results.get_mut(idx) {
                    let edited_code = row.parameter_code.clone();
                    row.raw_value = val;
                    if row.formula_key.is_some() {
                        row.is_manual_override = !row.raw_value.trim().is_empty();
                        row.is_auto_calculated = false;
                    }
                    self.recompute_active_results(Some(edited_code));
                }
            }
            Message::ResultResetAuto(idx) => {
                if let Some(row) = self.active_results.get_mut(idx) {
                    row.is_manual_override = false;
                    row.raw_value.clear();
                    self.recompute_active_results(None);
                }
            }
            Message::ResultCommentChanged(v) => self.active_comment = v,
            Message::SaveOrderResults => {
                if let (Some(order), Some(user)) = (self.active_order.clone(), self.current_user.clone()) {
                    if !user.role.can_enter_results() {
                        self.toast = Some((
                            tr(self.lang, "ليس لديك صلاحية إدخال النتائج", "No permission to edit results").into(),
                            true,
                        ));
                        return Task::none();
                    }
                    match self.db.save_order_results(
                        order.id,
                        &self.active_results,
                        &self.active_comment,
                        user.id,
                    ) {
                        Ok(()) => {
                            self.active_order = self.db.get_order(order.id).ok();
                            self.toast = Some((
                                tr(self.lang, "تم حفظ النتائج بنجاح", "Results saved successfully").into(),
                                false,
                            ));
                            self.refresh_all();
                        }
                        Err(e) => self.toast = Some((e.to_string(), true)),
                    }
                }
            }
            Message::SetOrderStatus(st) => {
                if let (Some(order), Some(user)) = (self.active_order.clone(), self.current_user.clone()) {
                    let _ = self.db.save_order_results(
                        order.id,
                        &self.active_results,
                        &self.active_comment,
                        user.id,
                    );
                    match self.db.update_order_status(order.id, st, &user, "") {
                        Ok(()) => {
                            self.active_order = self.db.get_order(order.id).ok();
                            self.toast = Some((
                                format!(
                                    "{}: {}",
                                    tr(self.lang, "تم تحديث الحالة", "Status updated"),
                                    st.label(self.lang)
                                ),
                                false,
                            ));
                            self.refresh_all();
                        }
                        Err(e) => self.toast = Some((e.to_string(), true)),
                    }
                }
            }
            Message::PrintOrderReport(print_directly) => {
                if let Some(order) = &self.active_order {
                    match generate_lab_report(
                        &self.lab_profile,
                        &self.report_config,
                        order,
                        &self.active_results,
                    ) {
                        Ok(compiled) => {
                            let out_path = std::path::PathBuf::from("reports_out")
                                .join(format!("{}.pdf", order.order_number));
                            if let Err(e) = save_pdf(&out_path, &compiled.pdf_bytes) {
                                self.toast = Some((e, true));
                            } else {
                                let _ = dispatch_pdf_to_os(&out_path, print_directly);
                                self.toast = Some((
                                    format!(
                                        "{}: {}",
                                        tr(self.lang, "تم إنشاء التقرير بنجاح", "Report generated"),
                                        out_path.display()
                                    ),
                                    false,
                                ));
                            }
                        }
                        Err(e) => self.toast = Some((format!("PDF Error: {e}"), true)),
                    }
                }
            }
            Message::PrintIntakeSlip(oid) => {
                if let (Ok(order), Ok(items)) = (self.db.get_order(oid), self.db.list_order_items(oid)) {
                    match generate_intake_receipt(
                        &self.lab_profile,
                        &self.report_config,
                        &order,
                        &items,
                        self.lang,
                    ) {
                        Ok(compiled) => {
                            let out_path = std::path::PathBuf::from("reports_out")
                                .join(format!("receipt_{}.pdf", order.order_number));
                            if let Err(e) = save_pdf(&out_path, &compiled.pdf_bytes) {
                                self.toast = Some((e, true));
                            } else {
                                let _ = dispatch_pdf_to_os(&out_path, true);
                                self.toast = Some((
                                    format!(
                                        "{}: {}",
                                        tr(self.lang, "تم إنشاء إيصال الاستلام", "Intake slip generated"),
                                        out_path.display()
                                    ),
                                    false,
                                ));
                            }
                        }
                        Err(e) => self.toast = Some((e, true)),
                    }
                }
            }
            Message::JumpToEncyclopedia(profile_id) => {
                self.load_encyclopedia_profile(profile_id);
                self.screen = Screen::Encyclopedia;
            }

            // ---- ENCYCLOPEDIA ----
            Message::EncycSearchChanged(q) => self.encyc_search = q,
            Message::EncycDeptFilter(d) => self.encyc_dept_filter = d,
            Message::EncycSelectProfile(pid) => self.load_encyclopedia_profile(pid),
            Message::EncycAgeSim(g) => self.encyc_age_sim = g,

            // ---- FINANCE & DOCTORS ----
            Message::FinanceFromChanged(v) => self.finance_from = v,
            Message::FinanceToChanged(v) => self.finance_to = v,
            Message::RefreshFinance => {
                if let Ok(r) = self.db.get_revenue_summary(&self.finance_from, &self.finance_to) {
                    self.revenue_summary = r;
                }
                self.refresh_all();
            }
            Message::CollectRemainingBalance(oid) => {
                if let Ok(order) = self.db.get_order(oid) {
                    let rem = order.remaining_balance();
                    let actor_id = self.current_user.as_ref().map(|u| u.id).unwrap_or(1);
                    if rem > 0.0 {
                        if let Err(e) = self.db.record_payment(oid, rem, PaymentMethod::Cash, actor_id) {
                            self.toast = Some((e.to_string(), true));
                        } else {
                            self.toast = Some((
                                tr(self.lang, "تم تحصيل المبلغ المتبقي بالكامل", "Remaining balance collected").into(),
                                false,
                            ));
                            self.refresh_all();
                        }
                    }
                }
            }
            Message::PrintRevenueReport => {
                match generate_revenue_report(&self.lab_profile, &self.revenue_summary, self.lang) {
                    Ok(compiled) => {
                        let out_path = std::path::PathBuf::from("reports_out")
                            .join(format!("revenue_{}_to_{}.pdf", self.finance_from, self.finance_to));
                        if let Err(e) = save_pdf(&out_path, &compiled.pdf_bytes) {
                            self.toast = Some((e, true));
                        } else {
                            let _ = dispatch_pdf_to_os(&out_path, false);
                            self.toast = Some((
                                format!(
                                    "{}: {}",
                                    tr(self.lang, "تم تصدير تقرير الإيرادات", "Revenue report saved"),
                                    out_path.display()
                                ),
                                false,
                            ));
                        }
                    }
                    Err(e) => self.toast = Some((e, true)),
                }
            }
            Message::DocNameArChanged(v) => self.doc_name_ar = v,
            Message::DocNameEnChanged(v) => self.doc_name_en = v,
            Message::DocSpecialtyChanged(v) => self.doc_specialty = v,
            Message::DocPhoneChanged(v) => self.doc_phone = v,
            Message::AddReferringDoctor => {
                if !self.doc_name_ar.trim().is_empty() || !self.doc_name_en.trim().is_empty() {
                    let ar = if self.doc_name_ar.trim().is_empty() {
                        self.doc_name_en.clone()
                    } else {
                        self.doc_name_ar.clone()
                    };
                    let en = if self.doc_name_en.trim().is_empty() {
                        self.doc_name_ar.clone()
                    } else {
                        self.doc_name_en.clone()
                    };
                    if self
                        .db
                        .create_doctor(&ar, &en, &self.doc_specialty, &self.doc_phone, "")
                        .is_ok()
                    {
                        self.doc_name_ar.clear();
                        self.doc_name_en.clear();
                        self.doc_specialty.clear();
                        self.doc_phone.clear();
                        self.refresh_all();
                        self.toast = Some((
                            tr(self.lang, "تمت إضافة الطبيب المحول", "Referring doctor added").into(),
                            false,
                        ));
                    }
                }
            }

            // ---- REPORT DESIGNER & BRANDING ----
            Message::BrandNameAr(v) => self.lab_profile.name_ar = v,
            Message::BrandNameEn(v) => self.lab_profile.name_en = v,
            Message::BrandTaglineAr(v) => self.lab_profile.tagline_ar = v,
            Message::BrandTaglineEn(v) => self.lab_profile.tagline_en = v,
            Message::BrandDirectorAr(v) => self.lab_profile.director_name_ar = v,
            Message::BrandDirectorEn(v) => self.lab_profile.director_name_en = v,
            Message::BrandDirectorTitleAr(v) => self.lab_profile.director_title_ar = v,
            Message::BrandDirectorTitleEn(v) => self.lab_profile.director_title_en = v,
            Message::BrandAddressAr(v) => self.lab_profile.address_ar = v,
            Message::BrandAddressEn(v) => self.lab_profile.address_en = v,
            Message::BrandPhone(v) => self.lab_profile.phone = v,
            Message::BrandWhatsapp(v) => self.lab_profile.whatsapp = v,
            Message::BrandColorHex(hex) => {
                self.lab_profile.brand_color_hex = hex;
                self.refresh_report_preview();
            }
            Message::PickLogoFile => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "svg"])
                    .pick_file()
                {
                    self.lab_profile.logo_path = Some(path.to_string_lossy().to_string());
                    self.logo_handle = load_image_handle(&self.lab_profile.logo_path);
                    self.refresh_report_preview();
                }
            }
            Message::ClearLogoFile => {
                self.lab_profile.logo_path = None;
                self.logo_handle = None;
                self.refresh_report_preview();
            }
            Message::PickSignatureFile => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg"])
                    .pick_file()
                {
                    self.lab_profile.signature_path = Some(path.to_string_lossy().to_string());
                    self.refresh_report_preview();
                }
            }
            Message::PickStampFile => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg"])
                    .pick_file()
                {
                    self.lab_profile.stamp_path = Some(path.to_string_lossy().to_string());
                    self.refresh_report_preview();
                }
            }
            Message::ReportLangMode(m) => {
                self.report_config.language_mode = m;
                self.refresh_report_preview();
            }
            Message::ReportHeaderStyle(h) => {
                self.report_config.header_style = h;
                self.refresh_report_preview();
            }
            Message::ReportLetterheadTop(v) => {
                self.letterhead_top_input = v.clone();
                if let Ok(mm) = v.trim().parse::<f32>() {
                    self.report_config.letterhead_top_mm = mm.clamp(10.0, 90.0);
                }
            }
            Message::ReportLetterheadBottom(v) => {
                self.letterhead_bottom_input = v.clone();
                if let Ok(mm) = v.trim().parse::<f32>() {
                    self.report_config.letterhead_bottom_mm = mm.clamp(10.0, 60.0);
                }
            }
            Message::ReportToggleRangeBar(b) => {
                self.report_config.show_range_bar = b;
                self.refresh_report_preview();
            }
            Message::ReportToggleFlagBadges(b) => {
                self.report_config.show_flag_badges = b;
                self.refresh_report_preview();
            }
            Message::ReportTogglePrevResult(b) => {
                self.report_config.show_previous_result = b;
                self.refresh_report_preview();
            }
            Message::ReportToggleQr(b) => {
                self.report_config.show_qr_code = b;
                self.refresh_report_preview();
            }
            Message::ReportToggleSignature(b) => {
                self.report_config.show_signature_block = b;
                self.refresh_report_preview();
            }
            Message::ReportToggleDisclaimer(b) => {
                self.report_config.show_clinical_disclaimer = b;
                self.refresh_report_preview();
            }
            Message::ReportTogglePageBreak(b) => {
                self.report_config.page_break_per_department = b;
                self.refresh_report_preview();
            }
            Message::ReportReceiptFormat(f) => {
                self.report_config.receipt_format = f;
            }
            Message::RefreshReportPreview => {
                self.refresh_report_preview();
            }
            Message::SaveBrandingAndTemplate => {
                let actor_id = self.current_user.as_ref().map(|u| u.id);
                self.lab_profile.setup_completed = true;
                let r1 = self.db.update_lab_profile(&self.lab_profile, actor_id);
                let r2 = self.db.save_report_config(&self.report_config, actor_id);
                match (r1, r2) {
                    (Ok(()), Ok(())) => {
                        self.refresh_report_preview();
                        self.toast = Some((
                            tr(
                                self.lang,
                                "تم حفظ هوية المعمل وإعدادات التقرير بنجاح",
                                "Lab branding & report template saved",
                            )
                            .into(),
                            false,
                        ));
                    }
                    (Err(e), _) | (_, Err(e)) => self.toast = Some((e.to_string(), true)),
                }
            }

            // ---- ADMIN ----
            Message::AdminProfilePriceInput(id, v) => {
                self.admin_profile_prices.insert(id, v);
            }
            Message::AdminSaveProfilePrice(id) => {
                if let Some(Ok(price)) = self.admin_profile_prices.get(&id).map(|s| s.trim().parse::<f64>()) {
                    let actor = self.current_user.as_ref().map(|u| u.id);
                    if self.db.update_profile_price(id, price, actor).is_ok() {
                        self.profiles = self.db.list_profiles().unwrap_or_default();
                        self.toast = Some((tr(self.lang, "تم تحديث السعر", "Price updated").into(), false));
                    }
                }
            }
            Message::AdminPackagePriceInput(id, v) => {
                self.admin_package_prices.insert(id, v);
            }
            Message::AdminSavePackagePrice(id) => {
                if let Some(Ok(price)) = self.admin_package_prices.get(&id).map(|s| s.trim().parse::<f64>()) {
                    let actor = self.current_user.as_ref().map(|u| u.id);
                    if self.db.update_package_price(id, price, actor).is_ok() {
                        self.packages = self.db.list_packages().unwrap_or_default();
                        self.toast = Some((tr(self.lang, "تم تحديث سعر الباقة", "Package price updated").into(), false));
                    }
                }
            }
            Message::AdminNewUserUsername(v) => self.new_user_username = v,
            Message::AdminNewUserPassword(v) => self.new_user_password = v,
            Message::AdminNewUserNameAr(v) => self.new_user_name_ar = v,
            Message::AdminNewUserNameEn(v) => self.new_user_name_en = v,
            Message::AdminNewUserRole(r) => self.new_user_role = r,
            Message::AdminCreateUser => {
                if !self.new_user_username.trim().is_empty() && self.new_user_password.len() >= 4 {
                    let actor = self.current_user.as_ref().map(|u| u.id);
                    match self.db.create_user(
                        &self.new_user_username,
                        &self.new_user_password,
                        &self.new_user_name_ar,
                        &self.new_user_name_en,
                        self.new_user_role,
                        actor,
                    ) {
                        Ok(_) => {
                            self.new_user_username.clear();
                            self.new_user_password.clear();
                            self.new_user_name_ar.clear();
                            self.new_user_name_en.clear();
                            self.refresh_all();
                            self.toast = Some((tr(self.lang, "تم إنشاء المستخدم", "User created").into(), false));
                        }
                        Err(e) => self.toast = Some((e.to_string(), true)),
                    }
                }
            }
            Message::AdminToggleUserActive(uid, active) => {
                let actor = self.current_user.as_ref().map(|u| u.id);
                let _ = self.db.set_user_active(uid, active, actor);
                self.refresh_all();
            }
            Message::AdminBackupDatabase => {
                let stamp = Local::now().format("%Y%m%d_%H%M%S");
                let dest = std::path::PathBuf::from("backups").join(format!("labcore_backup_{stamp}.db"));
                let _ = std::fs::create_dir_all("backups");
                match self.db.backup_to(&dest) {
                    Ok(()) => {
                        self.toast = Some((
                            format!(
                                "{}: {}",
                                tr(self.lang, "تم أخذ نسخة احتياطية بنجاح", "Backup created"),
                                dest.display()
                            ),
                            false,
                        ));
                    }
                    Err(e) => self.toast = Some((e.to_string(), true)),
                }
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let p = palette(self.dark_mode, &self.lab_profile.brand_color_hex);

        if self.current_user.is_none() {
            return views::login::view(self, p);
        }

        let sidebar = self.view_sidebar(p);
        let topbar = self.view_topbar(p);

        let body: Element<'_, Message> = match self.screen {
            Screen::Dashboard => views::dashboard::view(self, p),
            Screen::Patients => views::patients::view(self, p),
            Screen::NewOrder => views::new_order::view(self, p),
            Screen::Worklist => views::worklist::view_worklist(self, p),
            Screen::ResultEntry => views::worklist::view_result_entry(self, p),
            Screen::Encyclopedia => views::encyclopedia::view(self, p),
            Screen::Finance => views::finance::view(self, p),
            Screen::ReportDesigner => views::designer::view(self, p),
            Screen::Admin => views::admin::view(self, p),
        };

        let mut main_col = column![topbar];
        if let Some((ref msg, is_err)) = self.toast {
            let (bg, fg) = if is_err {
                (p.danger_soft, p.danger)
            } else {
                (p.success_soft, p.success)
            };
            main_col = main_col.push(
                container(
                    row![
                        txt(msg).size(13).color(fg),
                        Space::new().width(Length::Fill),
                        button(txt("✕").size(12))
                            .style(theme::secondary_btn(p))
                            .padding([2, 8])
                            .on_press(Message::ClearToast)
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([8, 16])
                .width(Length::Fill)
                .style(theme::pill_style(bg, fg)),
            );
        }
        main_col = main_col.push(
            container(scrollable(container(body).padding(20).width(Length::Fill)))
                .width(Length::Fill)
                .height(Length::Fill),
        );

        let content_area = container(main_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| iced::widget::container::Style {
                background: Some(p.bg.into()),
                ..Default::default()
            });

        // Mirror sidebar to Right in Arabic RTL, Left in English LTR
        if self.lang.is_rtl() {
            row![content_area, sidebar].height(Length::Fill).into()
        } else {
            row![sidebar, content_area].height(Length::Fill).into()
        }
    }

    fn view_sidebar(&self, p: Palette) -> Element<'_, Message> {
        let user = self.current_user.as_ref();
        let role = user.map(|u| u.role).unwrap_or(Role::Receptionist);

        let mut brand_header = column![].spacing(6).align_x(Alignment::Center);
        if let Some(ref handle) = self.logo_handle {
            brand_header = brand_header.push(image(handle.clone()).width(56).height(56));
        } else {
            brand_header = brand_header.push(
                container(txt("LAB").size(16).color(iced::Color::WHITE))
                    .padding([10, 16])
                    .style(theme::pill_style(p.accent, iced::Color::WHITE)),
            );
        }
        brand_header = brand_header
            .push(txt(self.lab_profile.display_name(self.lang)).size(14).color(p.text))
            .push(
                txt(if self.lang.is_rtl() {
                    &self.lab_profile.tagline_ar
                } else {
                    &self.lab_profile.tagline_en
                })
                .size(10)
                .color(p.text_muted),
            );

        let nav_item = |scr: Screen, ar: &str, en: &str| {
            let active = self.screen == scr
                || (scr == Screen::Worklist && self.screen == Screen::ResultEntry);
            button(
                txt(tr(self.lang, ar, en))
                    .size(13)
                    .width(Length::Fill)
                    .align_x(if self.lang.is_rtl() {
                        iced::alignment::Horizontal::Right
                    } else {
                        iced::alignment::Horizontal::Left
                    }),
            )
            .width(Length::Fill)
            .padding([10, 14])
            .style(theme::nav_btn(p, active))
            .on_press(Message::Navigate(scr))
        };

        let mut nav_col = column![
            nav_item(Screen::Dashboard, "لوحة التحكم", "Dashboard"),
            nav_item(Screen::Patients, "المرضى والسجلات", "Patients"),
            nav_item(Screen::NewOrder, "طلب تحليل / باقة جديدة", "New Order & Packages"),
            nav_item(Screen::Worklist, "قائمة العمل والنتائج", "Worklist & Results"),
            nav_item(Screen::Encyclopedia, "دليل التحاليل الطبية", "Test Encyclopedia"),
        ]
        .spacing(6);

        if role.can_manage_patients_and_orders() {
            nav_col = nav_col.push(nav_item(
                Screen::Finance,
                "الحسابات والأطباء والإيرادات",
                "Finance & Doctors",
            ));
        }
        if role.can_manage_admin() {
            nav_col = nav_col
                .push(nav_item(
                    Screen::ReportDesigner,
                    "هوية المعمل وتصميم التقارير",
                    "Lab Branding & Reports",
                ))
                .push(nav_item(
                    Screen::Admin,
                    "الإدارة والأسعار والنسخ الاحتياطي",
                    "Admin, Prices & Backup",
                ));
        }

        let user_footer = if let Some(u) = user {
            column![
                txt(u.display_name(self.lang)).size(12).color(p.text),
                txt(u.role.label(self.lang)).size(11).color(p.accent),
                button(txt(tr(self.lang, "تسجيل الخروج", "Sign Out")).size(12))
                    .width(Length::Fill)
                    .padding([7, 10])
                    .style(theme::secondary_btn(p))
                    .on_press(Message::Logout),
            ]
            .spacing(6)
        } else {
            column![]
        };

        container(
            column![
                container(brand_header).padding([16, 12]).width(Length::Fill),
                Space::new().height(8),
                scrollable(container(nav_col).padding([4, 10])).height(Length::Fill),
                container(user_footer).padding(12).width(Length::Fill),
            ]
            .height(Length::Fill),
        )
        .width(245)
        .height(Length::Fill)
        .style(theme::sidebar_style(p))
        .into()
    }

    fn view_topbar(&self, p: Palette) -> Element<'_, Message> {
        let screen_title = match self.screen {
            Screen::Dashboard => tr(self.lang, "لوحة التحكم اليومية", "Daily Overview"),
            Screen::Patients => tr(self.lang, "سجل المرضى", "Patient Directory"),
            Screen::NewOrder => tr(self.lang, "إنشاء طلب تحاليل جديد", "New Lab Order"),
            Screen::Worklist => tr(self.lang, "قائمة العينات والنتائج", "Sample Worklist"),
            Screen::ResultEntry => tr(self.lang, "إدخال واعتماد النتائج", "Result Entry & Sign-Off"),
            Screen::Encyclopedia => tr(self.lang, "دليل التحاليل والمعدلات الطبيعية", "Clinical Test Encyclopedia"),
            Screen::Finance => tr(self.lang, "الحسابات والأطباء المحولون والإيرادات", "Finance, Doctors & Revenue"),
            Screen::ReportDesigner => tr(self.lang, "تخصيص هوية المعمل والتقارير", "Lab Branding & Report Designer"),
            Screen::Admin => tr(self.lang, "إدارة النظام والأسعار والمستخدمين", "System Administration"),
        };

        let controls = row![
            button(txt(if self.lang.is_rtl() { "English" } else { "العربية" }).size(12))
                .padding([6, 12])
                .style(theme::secondary_btn(p))
                .on_press(Message::ToggleLanguage),
            button(
                txt(if self.dark_mode {
                    tr(self.lang, "وضع فاتح", "Light")
                } else {
                    tr(self.lang, "وضع داكن", "Dark")
                })
                .size(12)
            )
            .padding([6, 12])
            .style(theme::secondary_btn(p))
            .on_press(Message::ToggleDarkMode),
        ]
        .spacing(8);

        let bar_row = if self.lang.is_rtl() {
            row![controls, Space::new().width(Length::Fill), txt(screen_title).size(17).color(p.text)]
        } else {
            row![txt(screen_title).size(17).color(p.text), Space::new().width(Length::Fill), controls]
        };

        container(bar_row.align_y(Alignment::Center))
            .padding([12, 20])
            .width(Length::Fill)
            .style(move |_| iced::widget::container::Style {
                background: Some(p.surface.into()),
                border: iced::Border {
                    color: p.border,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            })
            .into()
    }
}

fn toggle_vec(v: &mut Vec<i64>, id: i64) {
    if let Some(pos) = v.iter().position(|&x| x == id) {
        v.remove(pos);
    } else {
        v.push(id);
    }
}

fn load_image_handle(path: &Option<String>) -> Option<image::Handle> {
    let p = path.as_deref()?.trim();
    if p.is_empty() {
        return None;
    }
    let bytes = std::fs::read(p).ok()?;
    Some(image::Handle::from_bytes(bytes))
}
