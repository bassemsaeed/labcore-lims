use crate::catalog::seed_data;
use crate::db::DbResult;
use crate::domain::auth::hash_password;
use rusqlite::{params, Connection};

pub fn run_migrations(conn: &mut Connection) -> DbResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS lab_profile (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            name_ar TEXT NOT NULL,
            name_en TEXT NOT NULL,
            tagline_ar TEXT NOT NULL,
            tagline_en TEXT NOT NULL,
            logo_path TEXT,
            signature_path TEXT,
            stamp_path TEXT,
            director_name_ar TEXT NOT NULL,
            director_name_en TEXT NOT NULL,
            director_title_ar TEXT NOT NULL,
            director_title_en TEXT NOT NULL,
            address_ar TEXT NOT NULL,
            address_en TEXT NOT NULL,
            phone TEXT NOT NULL,
            whatsapp TEXT NOT NULL,
            currency_code TEXT NOT NULL DEFAULT 'EGP',
            currency_symbol_ar TEXT NOT NULL DEFAULT 'ج.م',
            currency_symbol_en TEXT NOT NULL DEFAULT 'EGP',
            brand_color_hex TEXT NOT NULL DEFAULT '#0F766E',
            pt_control_sec REAL NOT NULL DEFAULT 12.0,
            pt_isi_factor REAL NOT NULL DEFAULT 1.0,
            default_home_visit_fee REAL NOT NULL DEFAULT 100.0,
            setup_completed INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS report_templates (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            config_json TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL,
            full_name_ar TEXT NOT NULL,
            full_name_en TEXT NOT NULL,
            role TEXT NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS referring_doctors (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name_ar TEXT NOT NULL,
            name_en TEXT NOT NULL,
            specialty TEXT NOT NULL DEFAULT '',
            phone TEXT NOT NULL DEFAULT '',
            clinic_address TEXT NOT NULL DEFAULT '',
            commission_pct REAL NOT NULL DEFAULT 0.0
        );

        CREATE TABLE IF NOT EXISTS contracts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name_ar TEXT NOT NULL,
            name_en TEXT NOT NULL,
            discount_pct REAL NOT NULL DEFAULT 0.0,
            is_active INTEGER NOT NULL DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS patients (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            patient_code TEXT NOT NULL UNIQUE,
            full_name_ar TEXT NOT NULL,
            full_name_en TEXT NOT NULL DEFAULT '',
            sex TEXT NOT NULL,
            dob TEXT NOT NULL,
            is_pregnant INTEGER NOT NULL DEFAULT 0,
            phone TEXT NOT NULL DEFAULT '',
            national_id TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_patients_phone ON patients(phone);
        CREATE INDEX IF NOT EXISTS idx_patients_name_ar ON patients(full_name_ar);

        CREATE TABLE IF NOT EXISTS test_profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            code TEXT NOT NULL UNIQUE,
            department TEXT NOT NULL,
            department_ar TEXT NOT NULL,
            name_en TEXT NOT NULL,
            name_ar TEXT NOT NULL,
            price REAL NOT NULL DEFAULT 0.0,
            is_standalone_orderable INTEGER NOT NULL DEFAULT 1,
            sample_type_en TEXT NOT NULL DEFAULT '',
            sample_type_ar TEXT NOT NULL DEFAULT '',
            tube_color TEXT NOT NULL DEFAULT 'Purple (EDTA)',
            prep_en TEXT NOT NULL DEFAULT '',
            prep_ar TEXT NOT NULL DEFAULT '',
            description_en TEXT NOT NULL DEFAULT '',
            description_ar TEXT NOT NULL DEFAULT '',
            procedure_en TEXT NOT NULL DEFAULT '',
            procedure_ar TEXT NOT NULL DEFAULT '',
            turnaround_hours INTEGER NOT NULL DEFAULT 4
        );

        CREATE TABLE IF NOT EXISTS test_parameters (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id INTEGER NOT NULL REFERENCES test_profiles(id) ON DELETE CASCADE,
            code TEXT NOT NULL UNIQUE,
            name_en TEXT NOT NULL,
            name_ar TEXT NOT NULL,
            unit TEXT NOT NULL DEFAULT '',
            value_type TEXT NOT NULL DEFAULT 'numeric',
            is_standalone_orderable INTEGER NOT NULL DEFAULT 0,
            standalone_price REAL NOT NULL DEFAULT 0.0,
            formula_key TEXT,
            high_meaning_en TEXT NOT NULL DEFAULT '',
            high_meaning_ar TEXT NOT NULL DEFAULT '',
            low_meaning_en TEXT NOT NULL DEFAULT '',
            low_meaning_ar TEXT NOT NULL DEFAULT '',
            display_order INTEGER NOT NULL DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS idx_params_profile ON test_parameters(profile_id);

        CREATE TABLE IF NOT EXISTS reference_ranges (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            parameter_id INTEGER NOT NULL REFERENCES test_parameters(id) ON DELETE CASCADE,
            group_label_en TEXT NOT NULL,
            group_label_ar TEXT NOT NULL,
            sex TEXT NOT NULL DEFAULT 'any',
            min_age_days INTEGER NOT NULL DEFAULT 0,
            max_age_days INTEGER NOT NULL DEFAULT 45000,
            is_pregnant INTEGER NOT NULL DEFAULT 0,
            low_val REAL,
            high_val REAL,
            critical_low REAL,
            critical_high REAL,
            qualitative_normal TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_ranges_param ON reference_ranges(parameter_id);

        CREATE TABLE IF NOT EXISTS test_packages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            code TEXT NOT NULL UNIQUE,
            name_en TEXT NOT NULL,
            name_ar TEXT NOT NULL,
            description_en TEXT NOT NULL DEFAULT '',
            description_ar TEXT NOT NULL DEFAULT '',
            category TEXT NOT NULL DEFAULT 'Checkup',
            package_price REAL NOT NULL DEFAULT 0.0,
            is_active INTEGER NOT NULL DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS package_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            package_id INTEGER NOT NULL REFERENCES test_packages(id) ON DELETE CASCADE,
            profile_id INTEGER REFERENCES test_profiles(id) ON DELETE CASCADE,
            parameter_id INTEGER REFERENCES test_parameters(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS lab_orders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            order_number TEXT NOT NULL UNIQUE,
            patient_id INTEGER NOT NULL REFERENCES patients(id),
            doctor_id INTEGER REFERENCES referring_doctors(id),
            contract_id INTEGER REFERENCES contracts(id),
            status TEXT NOT NULL DEFAULT 'registered',
            is_home_visit INTEGER NOT NULL DEFAULT 0,
            home_visit_fee REAL NOT NULL DEFAULT 0.0,
            subtotal REAL NOT NULL DEFAULT 0.0,
            discount_amount REAL NOT NULL DEFAULT 0.0,
            total_amount REAL NOT NULL DEFAULT 0.0,
            paid_amount REAL NOT NULL DEFAULT 0.0,
            created_by INTEGER NOT NULL REFERENCES users(id),
            approved_by INTEGER REFERENCES users(id),
            approved_at TEXT,
            clinical_comment TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_orders_created ON lab_orders(created_at);
        CREATE INDEX IF NOT EXISTS idx_orders_patient ON lab_orders(patient_id);

        CREATE TABLE IF NOT EXISTS order_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            order_id INTEGER NOT NULL REFERENCES lab_orders(id) ON DELETE CASCADE,
            item_kind TEXT NOT NULL,
            package_id INTEGER REFERENCES test_packages(id),
            profile_id INTEGER REFERENCES test_profiles(id),
            parameter_id INTEGER REFERENCES test_parameters(id),
            label_en TEXT NOT NULL,
            label_ar TEXT NOT NULL,
            unit_price REAL NOT NULL DEFAULT 0.0
        );

        CREATE TABLE IF NOT EXISTS test_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            order_id INTEGER NOT NULL REFERENCES lab_orders(id) ON DELETE CASCADE,
            parameter_id INTEGER NOT NULL REFERENCES test_parameters(id),
            raw_value TEXT NOT NULL DEFAULT '',
            numeric_value REAL,
            flag TEXT NOT NULL DEFAULT 'pending',
            is_auto_calculated INTEGER NOT NULL DEFAULT 0,
            is_manual_override INTEGER NOT NULL DEFAULT 0,
            matched_range_text TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            entered_by INTEGER REFERENCES users(id),
            updated_at TEXT NOT NULL DEFAULT '',
            UNIQUE(order_id, parameter_id)
        );

        CREATE INDEX IF NOT EXISTS idx_results_order ON test_results(order_id);

        CREATE TABLE IF NOT EXISTS payments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            order_id INTEGER NOT NULL REFERENCES lab_orders(id) ON DELETE CASCADE,
            amount REAL NOT NULL,
            method TEXT NOT NULL DEFAULT 'cash',
            received_by INTEGER NOT NULL REFERENCES users(id),
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS audit_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER REFERENCES users(id),
            action TEXT NOT NULL,
            entity_type TEXT NOT NULL,
            entity_id TEXT NOT NULL,
            details TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );
        ",
    )?;

    seed_defaults_if_empty(conn)?;
    Ok(())
}

fn seed_defaults_if_empty(conn: &mut Connection) -> DbResult<()> {
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    // 1. Lab Profile
    let profile_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM lab_profile", [], |r| r.get(0))?;
    if profile_count == 0 {
        let p = crate::domain::LabProfile::default();
        conn.execute(
            "INSERT INTO lab_profile (
                id, name_ar, name_en, tagline_ar, tagline_en,
                director_name_ar, director_name_en, director_title_ar, director_title_en,
                address_ar, address_en, phone, whatsapp,
                currency_code, currency_symbol_ar, currency_symbol_en,
                brand_color_hex, pt_control_sec, pt_isi_factor, default_home_visit_fee, setup_completed
            ) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, 0)",
            params![
                p.name_ar, p.name_en, p.tagline_ar, p.tagline_en,
                p.director_name_ar, p.director_name_en, p.director_title_ar, p.director_title_en,
                p.address_ar, p.address_en, p.phone, p.whatsapp,
                p.currency_code, p.currency_symbol_ar, p.currency_symbol_en,
                p.brand_color_hex, p.pt_control_sec, p.pt_isi_factor, p.default_home_visit_fee
            ],
        )?;
    }

    // 2. Default Report Template
    let tpl_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM report_templates", [], |r| r.get(0))?;
    if tpl_count == 0 {
        let cfg = crate::reports::config::ReportTemplateConfig::default();
        let json = serde_json::to_string(&cfg).unwrap_or_else(|_| "{}".to_string());
        conn.execute(
            "INSERT INTO report_templates (id, config_json) VALUES (1, ?1)",
            params![json],
        )?;
    }

    // 3. Default Users (Admin/Doctor, Lab Tech, Receptionist)
    let user_count: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
    if user_count == 0 {
        let admin_hash = hash_password("admin123").map_err(crate::db::DbError::Domain)?;
        let tech_hash = hash_password("tech123").map_err(crate::db::DbError::Domain)?;
        let recep_hash = hash_password("recep123").map_err(crate::db::DbError::Domain)?;
        conn.execute(
            "INSERT INTO users (username, password_hash, full_name_ar, full_name_en, role, is_active, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
            params!["admin", admin_hash, "د. أحمد محمود", "Dr. Ahmed Mahmoud", "admin_doctor", now],
        )?;
        conn.execute(
            "INSERT INTO users (username, password_hash, full_name_ar, full_name_en, role, is_active, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
            params!["tech", tech_hash, "أ. سارة علي", "Sara Ali (Lab Specialist)", "lab_technician", now],
        )?;
        conn.execute(
            "INSERT INTO users (username, password_hash, full_name_ar, full_name_en, role, is_active, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)",
            params!["reception", recep_hash, "أ. كريم حسن", "Karim Hassan (Reception)", "receptionist", now],
        )?;
    }

    // 4. Default Egyptian Contracts / Syndicates
    let contract_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM contracts", [], |r| r.get(0))?;
    if contract_count == 0 {
        let defaults = [
            ("نقابة المهندسين", "Engineers Syndicate", 25.0),
            ("نقابة الأطباء والصيادلة", "Doctors & Pharmacists Syndicate", 30.0),
            ("نقابة المعلمين", "Teachers Syndicate", 20.0),
            ("تأمين طبي خاص (تعاقد شركات)", "Corporate Medical Insurance", 20.0),
            ("خصم أصحاب المعاشات وكبار السن", "Senior Citizens Discount", 15.0),
        ];
        for (ar, en, pct) in defaults {
            conn.execute(
                "INSERT INTO contracts (name_ar, name_en, discount_pct, is_active) VALUES (?1, ?2, ?3, 1)",
                params![ar, en, pct],
            )?;
        }
    }

    // 5. Default Sample Referring Doctors
    let doc_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM referring_doctors", [], |r| r.get(0))?;
    if doc_count == 0 {
        let docs = [
            ("د. محمد عبد الرحمن", "Dr. Mohamed Abdelrahman", "باطنة وسكر / Internal Medicine", "01012345678"),
            ("د. منى الشاذلي", "Dr. Mona El-Shazly", "نساء وتوليد / OB-GYN", "01123456789"),
            ("د. طارق منصور", "Dr. Tarek Mansour", "أطفال وحديثي الولادة / Pediatrics", "01234567890"),
        ];
        for (ar, en, spec, phone) in docs {
            conn.execute(
                "INSERT INTO referring_doctors (name_ar, name_en, specialty, phone) VALUES (?1, ?2, ?3, ?4)",
                params![ar, en, spec, phone],
            )?;
        }
    }

    // 6. Clinical Profiles, Parameters, Reference Ranges & Egyptian Packages
    let profiles_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM test_profiles", [], |r| r.get(0))?;
    if profiles_count == 0 {
        seed_data::seed_egyptian_lab_catalog(conn)?;
    }

    Ok(())
}
