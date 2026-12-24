use crate::db::{Database, DbError, DbResult};
use crate::domain::auth::{hash_password, verify_password};
use crate::domain::ranges::{evaluate_result, format_range_text, match_reference_range};
use crate::domain::{
    AuditLogEntry, Contract, DashboardStats, DoctorRevenueRow, LabOrder, LabProfile, OrderItem,
    OrderStatus, Patient, Payment, PaymentMethod, ReferenceRange, ReferringDoctor, ResultFlag,
    RevenueSummary, Role, Sex, TestPackage, TestParameter, TestProfile, TestResultRow, TopItemRow,
    User,
};
use crate::reports::config::ReportTemplateConfig;
use chrono::{Local, NaiveDate};
use rusqlite::{params, OptionalExtension};
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone)]
pub enum OrderSelection {
    Package(i64),
    Profile(i64),
    Parameter(i64),
}

#[derive(Debug, Clone)]
pub struct CreateOrderInput {
    pub patient_id: i64,
    pub doctor_id: Option<i64>,
    pub contract_id: Option<i64>,
    pub selections: Vec<OrderSelection>,
    pub is_home_visit: bool,
    pub home_visit_fee: f64,
    pub extra_discount: f64,
    pub initial_payment: f64,
    pub payment_method: PaymentMethod,
    pub clinical_comment: String,
    pub created_by: i64,
}

#[derive(Debug, Clone)]
pub struct NewPatientInput {
    pub full_name_ar: String,
    pub full_name_en: String,
    pub sex: Sex,
    pub dob: String,
    pub is_pregnant: bool,
    pub phone: String,
    pub national_id: String,
    pub notes: String,
}

impl Database {
    // =========================================================================
    // LAB PROFILE & BRANDING
    // =========================================================================
    pub fn get_lab_profile(&self) -> DbResult<LabProfile> {
        let row = self.conn.query_row(
            "SELECT id, name_ar, name_en, tagline_ar, tagline_en,
                    logo_path, signature_path, stamp_path,
                    director_name_ar, director_name_en, director_title_ar, director_title_en,
                    address_ar, address_en, phone, whatsapp,
                    currency_code, currency_symbol_ar, currency_symbol_en,
                    brand_color_hex, pt_control_sec, pt_isi_factor,
                    default_home_visit_fee, setup_completed
             FROM lab_profile WHERE id = 1",
            [],
            |r| {
                Ok(LabProfile {
                    id: r.get(0)?,
                    name_ar: r.get(1)?,
                    name_en: r.get(2)?,
                    tagline_ar: r.get(3)?,
                    tagline_en: r.get(4)?,
                    logo_path: r.get(5)?,
                    signature_path: r.get(6)?,
                    stamp_path: r.get(7)?,
                    director_name_ar: r.get(8)?,
                    director_name_en: r.get(9)?,
                    director_title_ar: r.get(10)?,
                    director_title_en: r.get(11)?,
                    address_ar: r.get(12)?,
                    address_en: r.get(13)?,
                    phone: r.get(14)?,
                    whatsapp: r.get(15)?,
                    currency_code: r.get(16)?,
                    currency_symbol_ar: r.get(17)?,
                    currency_symbol_en: r.get(18)?,
                    brand_color_hex: r.get(19)?,
                    pt_control_sec: r.get(20)?,
                    pt_isi_factor: r.get(21)?,
                    default_home_visit_fee: r.get(22)?,
                    setup_completed: r.get::<_, i64>(23)? != 0,
                })
            },
        )?;
        Ok(row)
    }

    pub fn update_lab_profile(&self, p: &LabProfile, actor_id: Option<i64>) -> DbResult<()> {
        self.conn.execute(
            "UPDATE lab_profile SET
                name_ar = ?1, name_en = ?2, tagline_ar = ?3, tagline_en = ?4,
                logo_path = ?5, signature_path = ?6, stamp_path = ?7,
                director_name_ar = ?8, director_name_en = ?9,
                director_title_ar = ?10, director_title_en = ?11,
                address_ar = ?12, address_en = ?13, phone = ?14, whatsapp = ?15,
                currency_code = ?16, currency_symbol_ar = ?17, currency_symbol_en = ?18,
                brand_color_hex = ?19, pt_control_sec = ?20, pt_isi_factor = ?21,
                default_home_visit_fee = ?22, setup_completed = ?23
             WHERE id = 1",
            params![
                p.name_ar,
                p.name_en,
                p.tagline_ar,
                p.tagline_en,
                p.logo_path,
                p.signature_path,
                p.stamp_path,
                p.director_name_ar,
                p.director_name_en,
                p.director_title_ar,
                p.director_title_en,
                p.address_ar,
                p.address_en,
                p.phone,
                p.whatsapp,
                p.currency_code,
                p.currency_symbol_ar,
                p.currency_symbol_en,
                p.brand_color_hex,
                p.pt_control_sec,
                p.pt_isi_factor,
                p.default_home_visit_fee,
                if p.setup_completed { 1 } else { 0 }
            ],
        )?;
        self.log_audit(actor_id, "UPDATE_LAB_PROFILE", "lab_profile", "1", &p.name_en)?;
        Ok(())
    }

    // =========================================================================
    // REPORT TEMPLATE CONFIG
    // =========================================================================
    pub fn get_report_config(&self) -> DbResult<ReportTemplateConfig> {
        let json: String = self.conn.query_row(
            "SELECT config_json FROM report_templates WHERE id = 1",
            [],
            |r| r.get(0),
        )?;
        Ok(serde_json::from_str(&json).unwrap_or_default())
    }

    pub fn save_report_config(
        &self,
        cfg: &ReportTemplateConfig,
        actor_id: Option<i64>,
    ) -> DbResult<()> {
        let json = serde_json::to_string(cfg).map_err(|e| DbError::Domain(e.to_string()))?;
        self.conn.execute(
            "UPDATE report_templates SET config_json = ?1 WHERE id = 1",
            params![json],
        )?;
        self.log_audit(actor_id, "UPDATE_REPORT_TEMPLATE", "report_templates", "1", "Updated report layout")?;
        Ok(())
    }

    // =========================================================================
    // USERS & AUTH
    // =========================================================================
    pub fn authenticate_user(&self, username: &str, password: &str) -> DbResult<Option<User>> {
        let row: Option<(i64, String, String, String, String, String, i64, String)> = self
            .conn
            .query_row(
                "SELECT id, username, password_hash, full_name_ar, full_name_en, role, is_active, created_at
                 FROM users WHERE LOWER(username) = LOWER(?1)",
                params![username.trim()],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ))
                },
            )
            .optional()?;

        if let Some((id, uname, hash, name_ar, name_en, role_str, active, created_at)) = row {
            if active != 0 && verify_password(password, &hash) {
                self.log_audit(Some(id), "LOGIN", "user", &id.to_string(), &uname)?;
                return Ok(Some(User {
                    id,
                    username: uname,
                    full_name_ar: name_ar,
                    full_name_en: name_en,
                    role: Role::from_db(&role_str),
                    is_active: true,
                    created_at,
                }));
            }
        }
        Ok(None)
    }

    pub fn list_users(&self) -> DbResult<Vec<User>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, username, full_name_ar, full_name_en, role, is_active, created_at
             FROM users ORDER BY id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(User {
                id: r.get(0)?,
                username: r.get(1)?,
                full_name_ar: r.get(2)?,
                full_name_en: r.get(3)?,
                role: Role::from_db(&r.get::<_, String>(4)?),
                is_active: r.get::<_, i64>(5)? != 0,
                created_at: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn create_user(
        &self,
        username: &str,
        password: &str,
        full_name_ar: &str,
        full_name_en: &str,
        role: Role,
        actor_id: Option<i64>,
    ) -> DbResult<i64> {
        let hash = hash_password(password).map_err(DbError::Domain)?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        self.conn.execute(
            "INSERT INTO users (username, password_hash, full_name_ar, full_name_en, role, is_active, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
            params![username.trim(), hash, full_name_ar.trim(), full_name_en.trim(), role.as_str(), now],
        )?;
        let id = self.conn.last_insert_rowid();
        self.log_audit(actor_id, "CREATE_USER", "user", &id.to_string(), username)?;
        Ok(id)
    }

    pub fn set_user_active(&self, user_id: i64, active: bool, actor_id: Option<i64>) -> DbResult<()> {
        self.conn.execute(
            "UPDATE users SET is_active = ?1 WHERE id = ?2",
            params![if active { 1 } else { 0 }, user_id],
        )?;
        self.log_audit(
            actor_id,
            if active { "ACTIVATE_USER" } else { "DEACTIVATE_USER" },
            "user",
            &user_id.to_string(),
            "",
        )?;
        Ok(())
    }

    // =========================================================================
    // REFERRING DOCTORS & CONTRACTS
    // =========================================================================
    pub fn list_doctors(&self) -> DbResult<Vec<ReferringDoctor>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name_ar, name_en, specialty, phone, clinic_address, commission_pct
             FROM referring_doctors ORDER BY name_ar ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ReferringDoctor {
                id: r.get(0)?,
                name_ar: r.get(1)?,
                name_en: r.get(2)?,
                specialty: r.get(3)?,
                phone: r.get(4)?,
                clinic_address: r.get(5)?,
                commission_pct: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn create_doctor(
        &self,
        name_ar: &str,
        name_en: &str,
        specialty: &str,
        phone: &str,
        clinic_address: &str,
    ) -> DbResult<i64> {
        self.conn.execute(
            "INSERT INTO referring_doctors (name_ar, name_en, specialty, phone, clinic_address)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![name_ar.trim(), name_en.trim(), specialty.trim(), phone.trim(), clinic_address.trim()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_contracts(&self) -> DbResult<Vec<Contract>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name_ar, name_en, discount_pct, is_active
             FROM contracts WHERE is_active = 1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Contract {
                id: r.get(0)?,
                name_ar: r.get(1)?,
                name_en: r.get(2)?,
                discount_pct: r.get(3)?,
                is_active: r.get::<_, i64>(4)? != 0,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    // =========================================================================
    // PATIENTS
    // =========================================================================
    pub fn create_patient(&self, input: &NewPatientInput, actor_id: Option<i64>) -> DbResult<Patient> {
        let now = Local::now();
        let year = now.format("%Y").to_string();
        let seq: i64 = self
            .conn
            .query_row("SELECT COALESCE(MAX(id), 0) + 1 FROM patients", [], |r| r.get(0))?;
        let code = format!("PT-{year}-{seq:04}");
        let created_at = now.format("%Y-%m-%d %H:%M:%S").to_string();

        self.conn.execute(
            "INSERT INTO patients (patient_code, full_name_ar, full_name_en, sex, dob, is_pregnant, phone, national_id, notes, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                code,
                input.full_name_ar.trim(),
                input.full_name_en.trim(),
                input.sex.as_str(),
                input.dob.trim(),
                if input.is_pregnant && input.sex == Sex::Female { 1 } else { 0 },
                input.phone.trim(),
                input.national_id.trim(),
                input.notes.trim(),
                created_at
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        self.log_audit(actor_id, "CREATE_PATIENT", "patient", &code, &input.full_name_ar)?;
        self.get_patient(id)
    }

    pub fn update_patient(&self, id: i64, input: &NewPatientInput, actor_id: Option<i64>) -> DbResult<Patient> {
        self.conn.execute(
            "UPDATE patients SET full_name_ar = ?1, full_name_en = ?2, sex = ?3, dob = ?4,
                is_pregnant = ?5, phone = ?6, national_id = ?7, notes = ?8
             WHERE id = ?9",
            params![
                input.full_name_ar.trim(),
                input.full_name_en.trim(),
                input.sex.as_str(),
                input.dob.trim(),
                if input.is_pregnant && input.sex == Sex::Female { 1 } else { 0 },
                input.phone.trim(),
                input.national_id.trim(),
                input.notes.trim(),
                id
            ],
        )?;
        self.log_audit(actor_id, "UPDATE_PATIENT", "patient", &id.to_string(), &input.full_name_ar)?;
        self.get_patient(id)
    }

    pub fn get_patient(&self, id: i64) -> DbResult<Patient> {
        let p = self.conn.query_row(
            "SELECT id, patient_code, full_name_ar, full_name_en, sex, dob, is_pregnant, phone, national_id, notes, created_at
             FROM patients WHERE id = ?1",
            params![id],
            Self::map_patient,
        )?;
        Ok(p)
    }

    pub fn search_patients(&self, query: &str) -> DbResult<Vec<Patient>> {
        let q = query.trim();
        if q.is_empty() {
            let mut stmt = self.conn.prepare(
                "SELECT id, patient_code, full_name_ar, full_name_en, sex, dob, is_pregnant, phone, national_id, notes, created_at
                 FROM patients ORDER BY id DESC LIMIT 100",
            )?;
            let rows = stmt.query_map([], Self::map_patient)?;
            return Ok(rows.collect::<Result<Vec<_>, _>>()?);
        }
        let like = format!("%{q}%");
        let mut stmt = self.conn.prepare(
            "SELECT id, patient_code, full_name_ar, full_name_en, sex, dob, is_pregnant, phone, national_id, notes, created_at
             FROM patients
             WHERE full_name_ar LIKE ?1 OR LOWER(full_name_en) LIKE LOWER(?1)
                OR phone LIKE ?1 OR patient_code LIKE ?1 OR national_id LIKE ?1
             ORDER BY id DESC LIMIT 100",
        )?;
        let rows = stmt.query_map(params![like], Self::map_patient)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn map_patient(r: &rusqlite::Row<'_>) -> rusqlite::Result<Patient> {
        Ok(Patient {
            id: r.get(0)?,
            patient_code: r.get(1)?,
            full_name_ar: r.get(2)?,
            full_name_en: r.get(3)?,
            sex: Sex::from_db(&r.get::<_, String>(4)?),
            dob: r.get(5)?,
            is_pregnant: r.get::<_, i64>(6)? != 0,
            phone: r.get(7)?,
            national_id: r.get(8)?,
            notes: r.get(9)?,
            created_at: r.get(10)?,
        })
    }

    // =========================================================================
    // CATALOG: PROFILES, PARAMETERS, RANGES, PACKAGES
    // =========================================================================
    pub fn list_profiles(&self) -> DbResult<Vec<TestProfile>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, code, department, department_ar, name_en, name_ar, price, is_standalone_orderable,
                    sample_type_en, sample_type_ar, tube_color, prep_en, prep_ar,
                    description_en, description_ar, procedure_en, procedure_ar, turnaround_hours
             FROM test_profiles ORDER BY id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(TestProfile {
                id: r.get(0)?,
                code: r.get(1)?,
                department: r.get(2)?,
                department_ar: r.get(3)?,
                name_en: r.get(4)?,
                name_ar: r.get(5)?,
                price: r.get(6)?,
                is_standalone_orderable: r.get::<_, i64>(7)? != 0,
                sample_type_en: r.get(8)?,
                sample_type_ar: r.get(9)?,
                tube_color: r.get(10)?,
                prep_en: r.get(11)?,
                prep_ar: r.get(12)?,
                description_en: r.get(13)?,
                description_ar: r.get(14)?,
                procedure_en: r.get(15)?,
                procedure_ar: r.get(16)?,
                turnaround_hours: r.get(17)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_all_parameters(&self) -> DbResult<Vec<TestParameter>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, profile_id, code, name_en, name_ar, unit, value_type,
                    is_standalone_orderable, standalone_price, formula_key,
                    high_meaning_en, high_meaning_ar, low_meaning_en, low_meaning_ar, display_order
             FROM test_parameters ORDER BY profile_id ASC, display_order ASC, id ASC",
        )?;
        let rows = stmt.query_map([], Self::map_parameter)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_parameters_for_profile(&self, profile_id: i64) -> DbResult<Vec<TestParameter>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, profile_id, code, name_en, name_ar, unit, value_type,
                    is_standalone_orderable, standalone_price, formula_key,
                    high_meaning_en, high_meaning_ar, low_meaning_en, low_meaning_ar, display_order
             FROM test_parameters WHERE profile_id = ?1 ORDER BY display_order ASC, id ASC",
        )?;
        let rows = stmt.query_map(params![profile_id], Self::map_parameter)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn map_parameter(r: &rusqlite::Row<'_>) -> rusqlite::Result<TestParameter> {
        Ok(TestParameter {
            id: r.get(0)?,
            profile_id: r.get(1)?,
            code: r.get(2)?,
            name_en: r.get(3)?,
            name_ar: r.get(4)?,
            unit: r.get(5)?,
            value_type: r.get(6)?,
            is_standalone_orderable: r.get::<_, i64>(7)? != 0,
            standalone_price: r.get(8)?,
            formula_key: r.get(9)?,
            high_meaning_en: r.get(10)?,
            high_meaning_ar: r.get(11)?,
            low_meaning_en: r.get(12)?,
            low_meaning_ar: r.get(13)?,
            display_order: r.get(14)?,
        })
    }

    pub fn list_ranges_for_parameter(&self, parameter_id: i64) -> DbResult<Vec<ReferenceRange>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, parameter_id, group_label_en, group_label_ar, sex, min_age_days, max_age_days,
                    is_pregnant, low_val, high_val, critical_low, critical_high, qualitative_normal
             FROM reference_ranges WHERE parameter_id = ?1 ORDER BY min_age_days ASC, id ASC",
        )?;
        let rows = stmt.query_map(params![parameter_id], |r| {
            Ok(ReferenceRange {
                id: r.get(0)?,
                parameter_id: r.get(1)?,
                group_label_en: r.get(2)?,
                group_label_ar: r.get(3)?,
                sex: r.get(4)?,
                min_age_days: r.get(5)?,
                max_age_days: r.get(6)?,
                is_pregnant: r.get::<_, i64>(7)? != 0,
                low_val: r.get(8)?,
                high_val: r.get(9)?,
                critical_low: r.get(10)?,
                critical_high: r.get(11)?,
                qualitative_normal: r.get(12)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_packages(&self) -> DbResult<Vec<TestPackage>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, code, name_en, name_ar, description_en, description_ar, category, package_price, is_active
             FROM test_packages WHERE is_active = 1 ORDER BY id ASC",
        )?;
        let mut pkgs: Vec<TestPackage> = stmt
            .query_map([], |r| {
                Ok(TestPackage {
                    id: r.get(0)?,
                    code: r.get(1)?,
                    name_en: r.get(2)?,
                    name_ar: r.get(3)?,
                    description_en: r.get(4)?,
                    description_ar: r.get(5)?,
                    category: r.get(6)?,
                    package_price: r.get(7)?,
                    is_active: r.get::<_, i64>(8)? != 0,
                    item_labels_en: Vec::new(),
                    item_labels_ar: Vec::new(),
                    profile_ids: Vec::new(),
                    parameter_ids: Vec::new(),
                    individual_sum_price: 0.0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        for pkg in &mut pkgs {
            let mut item_stmt = self.conn.prepare(
                "SELECT pi.profile_id, pi.parameter_id,
                        p.name_en, p.name_ar, p.price,
                        tp.name_en, tp.name_ar, tp.standalone_price
                 FROM package_items pi
                 LEFT JOIN test_profiles p ON p.id = pi.profile_id
                 LEFT JOIN test_parameters tp ON tp.id = pi.parameter_id
                 WHERE pi.package_id = ?1",
            )?;
            let rows = item_stmt.query_map(params![pkg.id], |r| {
                Ok((
                    r.get::<_, Option<i64>>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<f64>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, Option<f64>>(7)?,
                ))
            })?;
            for row in rows {
                let (prof_id, param_id, p_en, p_ar, p_price, tp_en, tp_ar, tp_price) = row?;
                if let Some(pid) = prof_id {
                    pkg.profile_ids.push(pid);
                    if let Some(s) = p_en {
                        pkg.item_labels_en.push(s);
                    }
                    if let Some(s) = p_ar {
                        pkg.item_labels_ar.push(s);
                    }
                    pkg.individual_sum_price += p_price.unwrap_or(0.0);
                } else if let Some(tid) = param_id {
                    pkg.parameter_ids.push(tid);
                    if let Some(s) = tp_en {
                        pkg.item_labels_en.push(s);
                    }
                    if let Some(s) = tp_ar {
                        pkg.item_labels_ar.push(s);
                    }
                    pkg.individual_sum_price += tp_price.unwrap_or(0.0);
                }
            }
        }
        Ok(pkgs)
    }

    pub fn update_profile_price(&self, profile_id: i64, new_price: f64, actor_id: Option<i64>) -> DbResult<()> {
        self.conn.execute(
            "UPDATE test_profiles SET price = ?1 WHERE id = ?2",
            params![new_price.max(0.0), profile_id],
        )?;
        self.log_audit(actor_id, "UPDATE_PROFILE_PRICE", "test_profile", &profile_id.to_string(), &format!("{new_price:.2}"))?;
        Ok(())
    }

    pub fn update_package_price(&self, package_id: i64, new_price: f64, actor_id: Option<i64>) -> DbResult<()> {
        self.conn.execute(
            "UPDATE test_packages SET package_price = ?1 WHERE id = ?2",
            params![new_price.max(0.0), package_id],
        )?;
        self.log_audit(actor_id, "UPDATE_PACKAGE_PRICE", "test_package", &package_id.to_string(), &format!("{new_price:.2}"))?;
        Ok(())
    }

    // =========================================================================
    // SMART ORDER CREATION (PACKAGES + PROFILES + STANDALONE + DEDUPLICATION)
    // =========================================================================
    pub fn create_order(&mut self, input: &CreateOrderInput) -> DbResult<LabOrder> {
        if input.selections.is_empty() {
            return Err(DbError::Domain("Order must contain at least one test or package".into()));
        }
        let patient = self.get_patient(input.patient_id)?;
        let today = Local::now().date_naive();
        let age_days = patient.age_days_on(today);

        // Compute contract discount percentage if selected
        let contract_pct: f64 = if let Some(cid) = input.contract_id {
            self.conn
                .query_row(
                    "SELECT discount_pct FROM contracts WHERE id = ?1",
                    params![cid],
                    |r| r.get(0),
                )
                .optional()?
                .unwrap_or(0.0)
        } else {
            0.0
        };

        let mut subtotal = 0.0_f64;
        let mut items_to_insert: Vec<(String, Option<i64>, Option<i64>, Option<i64>, String, String, f64)> =
            Vec::new();
        let mut unique_param_ids: BTreeSet<i64> = BTreeSet::new();

        for sel in &input.selections {
            match *sel {
                OrderSelection::Package(pkg_id) => {
                    let (en, ar, price): (String, String, f64) = self.conn.query_row(
                        "SELECT name_en, name_ar, package_price FROM test_packages WHERE id = ?1",
                        params![pkg_id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )?;
                    subtotal += price;
                    items_to_insert.push(("package".into(), Some(pkg_id), None, None, en, ar, price));

                    // Expand package items into unique parameters
                    let mut stmt = self.conn.prepare(
                        "SELECT profile_id, parameter_id FROM package_items WHERE package_id = ?1",
                    )?;
                    let pairs: Vec<(Option<i64>, Option<i64>)> = stmt
                        .query_map(params![pkg_id], |r| Ok((r.get(0)?, r.get(1)?)))?
                        .collect::<Result<Vec<_>, _>>()?;
                    for (prof_id, param_id) in pairs {
                        if let Some(pid) = prof_id {
                            for tp in self.list_parameters_for_profile(pid)? {
                                unique_param_ids.insert(tp.id);
                            }
                        }
                        if let Some(tid) = param_id {
                            unique_param_ids.insert(tid);
                        }
                    }
                }
                OrderSelection::Profile(prof_id) => {
                    let (en, ar, price): (String, String, f64) = self.conn.query_row(
                        "SELECT name_en, name_ar, price FROM test_profiles WHERE id = ?1",
                        params![prof_id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )?;
                    subtotal += price;
                    items_to_insert.push(("profile".into(), None, Some(prof_id), None, en, ar, price));
                    for tp in self.list_parameters_for_profile(prof_id)? {
                        unique_param_ids.insert(tp.id);
                    }
                }
                OrderSelection::Parameter(param_id) => {
                    let (en, ar, price): (String, String, f64) = self.conn.query_row(
                        "SELECT name_en, name_ar, standalone_price FROM test_parameters WHERE id = ?1",
                        params![param_id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )?;
                    subtotal += price;
                    items_to_insert.push(("parameter".into(), None, None, Some(param_id), en, ar, price));
                    unique_param_ids.insert(param_id);
                }
            }
        }

        let home_fee = if input.is_home_visit {
            input.home_visit_fee.max(0.0)
        } else {
            0.0
        };
        let contract_discount = (subtotal * (contract_pct / 100.0)).round();
        let discount_amount = (contract_discount + input.extra_discount.max(0.0)).min(subtotal);
        let total_amount = (subtotal - discount_amount + home_fee).max(0.0);
        let paid_amount = input.initial_payment.clamp(0.0, total_amount);

        let now = Local::now();
        let date_tag = now.format("%Y%m%d").to_string();
        let seq: i64 = self
            .conn
            .query_row("SELECT COALESCE(MAX(id), 0) + 1 FROM lab_orders", [], |r| r.get(0))?;
        let order_number = format!("ORD-{date_tag}-{seq:04}");
        let created_at = now.format("%Y-%m-%d %H:%M:%S").to_string();

        // Pre-resolve matched reference ranges for each unique parameter
        let mut matched_ranges: HashMap<i64, String> = HashMap::new();
        for &pid in &unique_param_ids {
            let ranges = self.list_ranges_for_parameter(pid)?;
            let matched = match_reference_range(&ranges, age_days, patient.sex, patient.is_pregnant);
            matched_ranges.insert(pid, matched.map(format_range_text).unwrap_or_default());
        }

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO lab_orders (
                order_number, patient_id, doctor_id, contract_id, status,
                is_home_visit, home_visit_fee, subtotal, discount_amount, total_amount, paid_amount,
                created_by, clinical_comment, created_at
            ) VALUES (?1, ?2, ?3, ?4, 'registered', ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                order_number,
                input.patient_id,
                input.doctor_id,
                input.contract_id,
                if input.is_home_visit { 1 } else { 0 },
                home_fee,
                subtotal,
                discount_amount,
                total_amount,
                paid_amount,
                input.created_by,
                input.clinical_comment.trim(),
                created_at
            ],
        )?;
        let order_id = tx.last_insert_rowid();

        for (kind, pkg_id, prof_id, param_id, label_en, label_ar, unit_price) in items_to_insert {
            tx.execute(
                "INSERT INTO order_items (order_id, item_kind, package_id, profile_id, parameter_id, label_en, label_ar, unit_price)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![order_id, kind, pkg_id, prof_id, param_id, label_en, label_ar, unit_price],
            )?;
        }

        for pid in unique_param_ids {
            let range_txt = matched_ranges.get(&pid).cloned().unwrap_or_default();
            tx.execute(
                "INSERT OR IGNORE INTO test_results (order_id, parameter_id, raw_value, flag, matched_range_text, updated_at)
                 VALUES (?1, ?2, '', 'pending', ?3, ?4)",
                params![order_id, pid, range_txt, created_at],
            )?;
        }

        if paid_amount > 0.0 {
            tx.execute(
                "INSERT INTO payments (order_id, amount, method, received_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![order_id, paid_amount, input.payment_method.as_str(), input.created_by, created_at],
            )?;
        }

        tx.commit()?;
        self.log_audit(
            Some(input.created_by),
            "CREATE_ORDER",
            "lab_order",
            &order_number,
            &format!("Total: {total_amount:.2}, Paid: {paid_amount:.2}"),
        )?;
        self.get_order(order_id)
    }

    pub fn get_order(&self, order_id: i64) -> DbResult<LabOrder> {
        let mut list = self.query_orders(Some(order_id), None, None, None)?;
        list.pop()
            .ok_or_else(|| DbError::Domain(format!("Order {order_id} not found")))
    }

    pub fn list_orders(
        &self,
        status_filter: Option<OrderStatus>,
        patient_id: Option<i64>,
        search: Option<&str>,
    ) -> DbResult<Vec<LabOrder>> {
        self.query_orders(None, status_filter, patient_id, search)
    }

    fn query_orders(
        &self,
        exact_id: Option<i64>,
        status_filter: Option<OrderStatus>,
        patient_id: Option<i64>,
        search: Option<&str>,
    ) -> DbResult<Vec<LabOrder>> {
        let mut sql = String::from(
            "SELECT o.id, o.order_number, o.patient_id,
                    p.full_name_ar, p.full_name_en, p.patient_code, p.sex, p.dob, p.is_pregnant,
                    o.doctor_id, d.name_ar, o.contract_id, c.name_ar,
                    o.status, o.is_home_visit, o.home_visit_fee,
                    o.subtotal, o.discount_amount, o.total_amount, o.paid_amount,
                    o.created_by, o.approved_by, u.full_name_ar, o.approved_at,
                    o.clinical_comment, o.created_at,
                    (SELECT COUNT(*) FROM test_results tr WHERE tr.order_id = o.id AND tr.flag IN ('critical_low','critical_high')) AS crit_cnt,
                    (SELECT COUNT(*) FROM test_results tr WHERE tr.order_id = o.id) AS total_res,
                    (SELECT COUNT(*) FROM test_results tr WHERE tr.order_id = o.id AND TRIM(tr.raw_value) != '') AS filled_res
             FROM lab_orders o
             JOIN patients p ON p.id = o.patient_id
             LEFT JOIN referring_doctors d ON d.id = o.doctor_id
             LEFT JOIN contracts c ON c.id = o.contract_id
             LEFT JOIN users u ON u.id = o.approved_by
             WHERE 1=1 ",
        );

        let mut dyn_params: Vec<rusqlite::types::Value> = Vec::new();
        if let Some(id) = exact_id {
            sql.push_str(" AND o.id = ?");
            dyn_params.push(id.into());
        }
        if let Some(st) = status_filter {
            sql.push_str(" AND o.status = ?");
            dyn_params.push(st.as_str().to_string().into());
        }
        if let Some(pid) = patient_id {
            sql.push_str(" AND o.patient_id = ?");
            dyn_params.push(pid.into());
        }
        if let Some(q) = search {
            let trimmed = q.trim();
            if !trimmed.is_empty() {
                sql.push_str(
                    " AND (o.order_number LIKE ? OR p.full_name_ar LIKE ? OR LOWER(p.full_name_en) LIKE LOWER(?) OR p.phone LIKE ?)",
                );
                let like = format!("%{trimmed}%");
                for _ in 0..4 {
                    dyn_params.push(like.clone().into());
                }
            }
        }
        sql.push_str(" ORDER BY o.id DESC LIMIT 200");

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(dyn_params), |r| {
            Ok(LabOrder {
                id: r.get(0)?,
                order_number: r.get(1)?,
                patient_id: r.get(2)?,
                patient_name_ar: r.get(3)?,
                patient_name_en: r.get(4)?,
                patient_code: r.get(5)?,
                patient_sex: Sex::from_db(&r.get::<_, String>(6)?),
                patient_dob: r.get(7)?,
                patient_is_pregnant: r.get::<_, i64>(8)? != 0,
                doctor_id: r.get(9)?,
                doctor_name: r.get(10)?,
                contract_id: r.get(11)?,
                contract_name: r.get(12)?,
                status: OrderStatus::from_db(&r.get::<_, String>(13)?),
                is_home_visit: r.get::<_, i64>(14)? != 0,
                home_visit_fee: r.get(15)?,
                subtotal: r.get(16)?,
                discount_amount: r.get(17)?,
                total_amount: r.get(18)?,
                paid_amount: r.get(19)?,
                created_by: r.get(20)?,
                approved_by: r.get(21)?,
                approved_by_name: r.get(22)?,
                approved_at: r.get(23)?,
                clinical_comment: r.get(24)?,
                created_at: r.get(25)?,
                has_critical: r.get::<_, i64>(26)? > 0,
                result_count: r.get(27)?,
                filled_count: r.get(28)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_order_items(&self, order_id: i64) -> DbResult<Vec<OrderItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, order_id, item_kind, package_id, profile_id, parameter_id, label_en, label_ar, unit_price
             FROM order_items WHERE order_id = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![order_id], |r| {
            Ok(OrderItem {
                id: r.get(0)?,
                order_id: r.get(1)?,
                item_kind: r.get(2)?,
                package_id: r.get(3)?,
                profile_id: r.get(4)?,
                parameter_id: r.get(5)?,
                label_en: r.get(6)?,
                label_ar: r.get(7)?,
                unit_price: r.get(8)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    // =========================================================================
    // RESULTS ENTRY, PREVIOUS TRENDS & DOCTOR SIGN-OFF
    // =========================================================================
    pub fn list_order_results(&self, order_id: i64) -> DbResult<Vec<TestResultRow>> {
        let order = self.get_order(order_id)?;
        let order_date = NaiveDate::parse_from_str(&order.created_at[..10], "%Y-%m-%d")
            .unwrap_or_else(|_| Local::now().date_naive());
        let patient = self.get_patient(order.patient_id)?;
        let age_days = patient.age_days_on(order_date);

        let mut stmt = self.conn.prepare(
            "SELECT tr.id, tr.order_id, tr.parameter_id, tp.code, tp.name_en, tp.name_ar,
                    tp.profile_id, pf.name_en, pf.name_ar, pf.department, pf.department_ar,
                    tp.unit, tp.value_type, tp.formula_key,
                    tr.raw_value, tr.numeric_value, tr.flag,
                    tr.is_auto_calculated, tr.is_manual_override,
                    tr.matched_range_text, tr.note, tp.display_order
             FROM test_results tr
             JOIN test_parameters tp ON tp.id = tr.parameter_id
             JOIN test_profiles pf ON pf.id = tp.profile_id
             WHERE tr.order_id = ?1
             ORDER BY pf.id ASC, tp.display_order ASC, tp.id ASC",
        )?;
        let mut results: Vec<TestResultRow> = stmt
            .query_map(params![order_id], |r| {
                Ok(TestResultRow {
                    id: r.get(0)?,
                    order_id: r.get(1)?,
                    parameter_id: r.get(2)?,
                    parameter_code: r.get(3)?,
                    parameter_name_en: r.get(4)?,
                    parameter_name_ar: r.get(5)?,
                    profile_id: r.get(6)?,
                    profile_name_en: r.get(7)?,
                    profile_name_ar: r.get(8)?,
                    department: r.get(9)?,
                    department_ar: r.get(10)?,
                    unit: r.get(11)?,
                    value_type: r.get(12)?,
                    formula_key: r.get(13)?,
                    raw_value: r.get(14)?,
                    numeric_value: r.get(15)?,
                    flag: ResultFlag::from_db(&r.get::<_, String>(16)?),
                    is_auto_calculated: r.get::<_, i64>(17)? != 0,
                    is_manual_override: r.get::<_, i64>(18)? != 0,
                    matched_range_text: r.get(19)?,
                    range_low: None,
                    range_high: None,
                    previous_value: None,
                    note: r.get(20)?,
                    display_order: r.get(21)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        // Hydrate range_low/high & previous result for trend column
        for row in &mut results {
            let ranges = self.list_ranges_for_parameter(row.parameter_id)?;
            if let Some(m) = match_reference_range(&ranges, age_days, patient.sex, patient.is_pregnant) {
                row.range_low = m.low_val;
                row.range_high = m.high_val;
                if row.matched_range_text.is_empty() {
                    row.matched_range_text = format_range_text(m);
                }
            }
            let prev: Option<String> = self
                .conn
                .query_row(
                    "SELECT tr.raw_value FROM test_results tr
                     JOIN lab_orders o ON o.id = tr.order_id
                     WHERE o.patient_id = ?1 AND tr.parameter_id = ?2
                       AND o.id < ?3 AND TRIM(tr.raw_value) != ''
                     ORDER BY o.id DESC LIMIT 1",
                    params![order.patient_id, row.parameter_id, order_id],
                    |r| r.get(0),
                )
                .optional()?;
            row.previous_value = prev;
        }

        Ok(results)
    }

    pub fn save_order_results(
        &mut self,
        order_id: i64,
        rows: &[TestResultRow],
        clinical_comment: &str,
        actor_id: i64,
    ) -> DbResult<()> {
        let order = self.get_order(order_id)?;
        let patient = self.get_patient(order.patient_id)?;
        let order_date = NaiveDate::parse_from_str(&order.created_at[..10], "%Y-%m-%d")
            .unwrap_or_else(|_| Local::now().date_naive());
        let age_days = patient.age_days_on(order_date);
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        // Pre-evaluate flags before opening transaction
        let mut evaluated: Vec<(i64, String, Option<f64>, ResultFlag, bool, bool, String, String)> =
            Vec::with_capacity(rows.len());
        for r in rows {
            let ranges = self.list_ranges_for_parameter(r.parameter_id)?;
            let matched = match_reference_range(&ranges, age_days, patient.sex, patient.is_pregnant);
            let parsed_num = r.raw_value.trim().parse::<f64>().ok();
            let flag = evaluate_result(&r.raw_value, parsed_num, matched);
            let range_text = matched.map(format_range_text).unwrap_or_else(|| r.matched_range_text.clone());
            evaluated.push((
                r.parameter_id,
                r.raw_value.trim().to_string(),
                parsed_num,
                flag,
                r.is_auto_calculated,
                r.is_manual_override,
                range_text,
                r.note.trim().to_string(),
            ));
        }

        let tx = self.conn.transaction()?;
        for (pid, raw, num, flag, is_auto, is_override, range_txt, note) in evaluated {
            tx.execute(
                "UPDATE test_results SET
                    raw_value = ?1, numeric_value = ?2, flag = ?3,
                    is_auto_calculated = ?4, is_manual_override = ?5,
                    matched_range_text = ?6, note = ?7, entered_by = ?8, updated_at = ?9
                 WHERE order_id = ?10 AND parameter_id = ?11",
                params![
                    raw,
                    num,
                    flag.as_str(),
                    if is_auto { 1 } else { 0 },
                    if is_override { 1 } else { 0 },
                    range_txt,
                    note,
                    actor_id,
                    now,
                    order_id,
                    pid
                ],
            )?;
        }

        let next_status = if matches!(order.status, OrderStatus::Registered | OrderStatus::SampleCollected) {
            OrderStatus::InProgress
        } else {
            order.status
        };
        tx.execute(
            "UPDATE lab_orders SET clinical_comment = ?1, status = ?2 WHERE id = ?3",
            params![clinical_comment.trim(), next_status.as_str(), order_id],
        )?;
        tx.commit()?;
        self.log_audit(Some(actor_id), "SAVE_RESULTS", "lab_order", &order.order_number, "")?;
        Ok(())
    }

    pub fn update_order_status(
        &self,
        order_id: i64,
        new_status: OrderStatus,
        actor: &User,
        reason: &str,
    ) -> DbResult<()> {
        if new_status == OrderStatus::Approved && !actor.role.can_approve_reports() {
            return Err(DbError::Domain("Only Admin/Lab Director can approve reports".into()));
        }
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        if new_status == OrderStatus::Approved {
            self.conn.execute(
                "UPDATE lab_orders SET status = 'approved', approved_by = ?1, approved_at = ?2 WHERE id = ?3",
                params![actor.id, now, order_id],
            )?;
        } else {
            self.conn.execute(
                "UPDATE lab_orders SET status = ?1 WHERE id = ?2",
                params![new_status.as_str(), order_id],
            )?;
        }
        self.log_audit(
            Some(actor.id),
            &format!("STATUS_{}", new_status.as_str().to_uppercase()),
            "lab_order",
            &order_id.to_string(),
            reason,
        )?;
        Ok(())
    }

    // =========================================================================
    // PAYMENTS & REVENUE ANALYTICS
    // =========================================================================
    pub fn record_payment(
        &mut self,
        order_id: i64,
        amount: f64,
        method: PaymentMethod,
        actor_id: i64,
    ) -> DbResult<LabOrder> {
        if amount <= 0.0 {
            return Err(DbError::Domain("Payment amount must be positive".into()));
        }
        let order = self.get_order(order_id)?;
        let applied = amount.min(order.remaining_balance());
        if applied <= 0.0 {
            return Ok(order);
        }
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO payments (order_id, amount, method, received_by, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![order_id, applied, method.as_str(), actor_id, now],
        )?;
        tx.execute(
            "UPDATE lab_orders SET paid_amount = paid_amount + ?1 WHERE id = ?2",
            params![applied, order_id],
        )?;
        tx.commit()?;
        self.log_audit(
            Some(actor_id),
            "RECORD_PAYMENT",
            "lab_order",
            &order.order_number,
            &format!("{applied:.2} ({})", method.as_str()),
        )?;
        self.get_order(order_id)
    }

    pub fn list_payments_for_order(&self, order_id: i64) -> DbResult<Vec<Payment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, order_id, amount, method, received_by, created_at
             FROM payments WHERE order_id = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![order_id], |r| {
            Ok(Payment {
                id: r.get(0)?,
                order_id: r.get(1)?,
                amount: r.get(2)?,
                method: PaymentMethod::from_db(&r.get::<_, String>(3)?),
                received_by: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn get_dashboard_stats(&self) -> DbResult<DashboardStats> {
        let today = Local::now().format("%Y-%m-%d").to_string();
        let today_like = format!("{today}%");

        let today_orders: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM lab_orders WHERE created_at LIKE ?1",
            params![today_like],
            |r| r.get(0),
        )?;
        let pending_samples: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM lab_orders WHERE status IN ('registered','sample_collected')",
            [],
            |r| r.get(0),
        )?;
        let in_progress: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM lab_orders WHERE status = 'in_progress'",
            [],
            |r| r.get(0),
        )?;
        let pending_review: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM lab_orders WHERE status = 'pending_review'",
            [],
            |r| r.get(0),
        )?;
        let critical_alerts: i64 = self.conn.query_row(
            "SELECT COUNT(DISTINCT order_id) FROM test_results WHERE flag IN ('critical_low','critical_high')",
            [],
            |r| r.get(0),
        )?;
        let today_revenue_billed: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(total_amount), 0.0) FROM lab_orders WHERE created_at LIKE ?1",
            params![today_like],
            |r| r.get(0),
        )?;
        let today_collected: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(amount), 0.0) FROM payments WHERE created_at LIKE ?1",
            params![today_like],
            |r| r.get(0),
        )?;
        let total_outstanding: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(MAX(total_amount - paid_amount, 0.0)), 0.0) FROM lab_orders",
            [],
            |r| r.get(0),
        )?;

        Ok(DashboardStats {
            today_orders,
            pending_samples,
            in_progress,
            pending_review,
            critical_alerts,
            today_revenue_billed,
            today_collected,
            total_outstanding,
        })
    }

    pub fn get_revenue_summary(&self, date_from: &str, date_to: &str) -> DbResult<RevenueSummary> {
        let from_ts = format!("{date_from} 00:00:00");
        let to_ts = format!("{date_to} 23:59:59");

        let (order_count, gross_subtotal, total_discounts, home_visit_total, net_billed, total_outstanding): (
            i64,
            f64,
            f64,
            f64,
            f64,
            f64,
        ) = self.conn.query_row(
            "SELECT COUNT(*),
                    COALESCE(SUM(subtotal), 0.0),
                    COALESCE(SUM(discount_amount), 0.0),
                    COALESCE(SUM(home_visit_fee), 0.0),
                    COALESCE(SUM(total_amount), 0.0),
                    COALESCE(SUM(MAX(total_amount - paid_amount, 0.0)), 0.0)
             FROM lab_orders WHERE created_at >= ?1 AND created_at <= ?2",
            params![from_ts, to_ts],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )?;

        let total_collected: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(amount), 0.0) FROM payments WHERE created_at >= ?1 AND created_at <= ?2",
            params![from_ts, to_ts],
            |r| r.get(0),
        )?;

        let mut by_method_stmt = self.conn.prepare(
            "SELECT method, COALESCE(SUM(amount), 0.0) FROM payments
             WHERE created_at >= ?1 AND created_at <= ?2 GROUP BY method",
        )?;
        let by_method: Vec<(PaymentMethod, f64)> = by_method_stmt
            .query_map(params![from_ts, to_ts], |r| {
                Ok((PaymentMethod::from_db(&r.get::<_, String>(0)?), r.get(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut by_doc_stmt = self.conn.prepare(
            "SELECT d.id, d.name_ar, d.name_en, d.specialty, COUNT(o.id), COALESCE(SUM(o.total_amount), 0.0)
             FROM referring_doctors d
             JOIN lab_orders o ON o.doctor_id = d.id
             WHERE o.created_at >= ?1 AND o.created_at <= ?2
             GROUP BY d.id ORDER BY SUM(o.total_amount) DESC",
        )?;
        let by_doctor: Vec<DoctorRevenueRow> = by_doc_stmt
            .query_map(params![from_ts, to_ts], |r| {
                Ok(DoctorRevenueRow {
                    doctor_id: r.get(0)?,
                    name_ar: r.get(1)?,
                    name_en: r.get(2)?,
                    specialty: r.get(3)?,
                    order_count: r.get(4)?,
                    total_billed: r.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut top_stmt = self.conn.prepare(
            "SELECT oi.label_en, oi.label_ar, COUNT(*), COALESCE(SUM(oi.unit_price), 0.0)
             FROM order_items oi
             JOIN lab_orders o ON o.id = oi.order_id
             WHERE o.created_at >= ?1 AND o.created_at <= ?2
             GROUP BY oi.label_en, oi.label_ar
             ORDER BY COUNT(*) DESC LIMIT 10",
        )?;
        let top_items: Vec<TopItemRow> = top_stmt
            .query_map(params![from_ts, to_ts], |r| {
                Ok(TopItemRow {
                    label_en: r.get(0)?,
                    label_ar: r.get(1)?,
                    count: r.get(2)?,
                    revenue: r.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(RevenueSummary {
            date_from: date_from.to_string(),
            date_to: date_to.to_string(),
            order_count,
            gross_subtotal,
            total_discounts,
            home_visit_total,
            net_billed,
            total_collected,
            total_outstanding,
            by_method,
            by_doctor,
            top_items,
        })
    }

    // =========================================================================
    // AUDIT LOGS
    // =========================================================================
    pub fn log_audit(
        &self,
        user_id: Option<i64>,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
    ) -> DbResult<()> {
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        self.conn.execute(
            "INSERT INTO audit_logs (user_id, action, entity_type, entity_id, details, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![user_id, action, entity_type, entity_id, details, now],
        )?;
        Ok(())
    }

    pub fn list_audit_logs(&self, limit: i64) -> DbResult<Vec<AuditLogEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT a.id, COALESCE(u.username, 'system'), a.action, a.entity_type, a.entity_id, a.details, a.created_at
             FROM audit_logs a
             LEFT JOIN users u ON u.id = a.user_id
             ORDER BY a.id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |r| {
            Ok(AuditLogEntry {
                id: r.get(0)?,
                user_name: r.get(1)?,
                action: r.get(2)?,
                entity_type: r.get(3)?,
                entity_id: r.get(4)?,
                details: r.get(5)?,
                created_at: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
