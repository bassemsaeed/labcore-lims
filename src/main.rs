#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod db;
mod domain;
mod i18n;
mod reports;
mod ui;

use crate::reports::typst_world::{FONT_BOLD, FONT_MEDIUM, FONT_REGULAR, FONT_SEMIBOLD};
use crate::ui::theme::APP_FONT;
use crate::ui::LabApp;
use iced::window;

fn main() -> iced::Result {
    iced::application(LabApp::boot, LabApp::update, LabApp::view)
        .title(LabApp::title)
        .theme(LabApp::theme)
        .font(FONT_REGULAR)
        .font(FONT_MEDIUM)
        .font(FONT_SEMIBOLD)
        .font(FONT_BOLD)
        .default_font(APP_FONT)
        .window(window::Settings {
            size: iced::Size::new(1280.0, 820.0),
            min_size: Some(iced::Size::new(960.0, 640.0)),
            ..Default::default()
        })
        .run()
}

#[cfg(test)]
mod integration_tests {
    use crate::db::repo::{CreateOrderInput, NewPatientInput, OrderSelection};
    use crate::db::Database;
    use crate::domain::formulas::{recompute_derived_results, FormulaContext};
    use crate::domain::{Language, OrderStatus, PaymentMethod, ResultFlag, Sex};
    use crate::reports::config::ReportTemplateConfig;
    use crate::reports::generator::{
        generate_intake_receipt, generate_lab_report, generate_revenue_report,
    };

    #[test]
    fn full_egyptian_lab_workflow_end_to_end() {
        let mut db = Database::open_in_memory().expect("open in-memory db");

        // 1. Auth & RBAC
        let admin = db.authenticate_user("admin", "admin123").unwrap().expect("admin login");
        let tech = db.authenticate_user("tech", "tech123").unwrap().expect("tech login");
        let recep = db.authenticate_user("reception", "recep123").unwrap().expect("recep login");
        assert!(admin.role.can_approve_reports());
        assert!(!tech.role.can_approve_reports());
        assert!(!recep.role.can_enter_results());

        // 2. White-label branding update
        let mut lab = db.get_lab_profile().unwrap();
        lab.name_ar = "معمل النيل للتحاليل الطبية".into();
        lab.name_en = "El-Nile Medical Labs".into();
        lab.brand_color_hex = "#1D4ED8".into();
        db.update_lab_profile(&lab, Some(admin.id)).unwrap();
        assert_eq!(db.get_lab_profile().unwrap().name_en, "El-Nile Medical Labs");

        // 3. Register patient (30yo Male)
        let pt = db
            .create_patient(
                &NewPatientInput {
                    full_name_ar: "أحمد حسن محمود".into(),
                    full_name_en: "Ahmed Hassan Mahmoud".into(),
                    sex: Sex::Male,
                    dob: "1996-06-15".into(),
                    is_pregnant: false,
                    phone: "01099887766".into(),
                    national_id: "29606150101234".into(),
                    notes: "".into(),
                },
                Some(recep.id),
            )
            .unwrap();

        // 4. Create Order combining overlapping Package (Basic Checkup includes CBC) + Standalone Hemoglobin + CBC Profile
        //    Verify automatic parameter deduplication!
        let pkgs = db.list_packages().unwrap();
        let basic_pkg = pkgs.iter().find(|p| p.code == "PKG_BASIC").unwrap();
        let profiles = db.list_profiles().unwrap();
        let cbc_prof = profiles.iter().find(|p| p.code == "CBC").unwrap();
        let params = db.list_all_parameters().unwrap();
        let hgb_param = params.iter().find(|p| p.code == "HGB").unwrap();
        let contracts = db.list_contracts().unwrap();
        let syndicate = &contracts[0]; // 25% discount

        let order = db
            .create_order(&CreateOrderInput {
                patient_id: pt.id,
                doctor_id: Some(1),
                contract_id: Some(syndicate.id),
                selections: vec![
                    OrderSelection::Package(basic_pkg.id),
                    OrderSelection::Profile(cbc_prof.id),
                    OrderSelection::Parameter(hgb_param.id),
                ],
                is_home_visit: true,
                home_visit_fee: 100.0,
                extra_discount: 0.0,
                initial_payment: 500.0,
                payment_method: PaymentMethod::InstaPay,
                clinical_comment: "Routine screening".into(),
                created_by: recep.id,
            })
            .unwrap();

        // Check deduplication: HGB should appear exactly ONCE in test_results
        let mut results = db.list_order_results(order.id).unwrap();
        let hgb_count = results.iter().filter(|r| r.parameter_code == "HGB").count();
        assert_eq!(hgb_count, 1, "Overlapping Package + Profile + Single Test must deduplicate HGB");

        // 5. Enter primary CBC values & verify auto-calc dependent results
        for r in &mut results {
            match r.parameter_code.as_str() {
                "HGB" => r.raw_value = "14.5".into(),
                "RBC" => r.raw_value = "5.0".into(),
                "HCT" => r.raw_value = "43.5".into(),
                "ALT" => r.raw_value = "72".into(), // High for adult male
                _ => {}
            }
        }
        let ctx = FormulaContext {
            age_years: 30.0,
            sex: Sex::Male,
            pt_control_sec: 12.0,
            pt_isi_factor: 1.0,
            last_edited_code: None,
        };
        recompute_derived_results(&mut results, &ctx);
        let mcv = results.iter().find(|r| r.parameter_code == "MCV").unwrap();
        assert_eq!(mcv.raw_value, "87.0");
        assert!(mcv.is_auto_calculated);

        db.save_order_results(order.id, &results, "Mild ALT elevation", tech.id).unwrap();
        let saved_results = db.list_order_results(order.id).unwrap();
        let alt = saved_results.iter().find(|r| r.parameter_code == "ALT").unwrap();
        assert_eq!(alt.flag, ResultFlag::High);

        // 6. RBAC sign-off check: Tech cannot approve, Admin can approve
        assert!(db.update_order_status(order.id, OrderStatus::Approved, &tech, "").is_err());
        db.update_order_status(order.id, OrderStatus::Approved, &admin, "Verified").unwrap();
        assert_eq!(db.get_order(order.id).unwrap().status, OrderStatus::Approved);

        // 7. Collect remaining balance & verify Revenue Summary
        let rem = db.get_order(order.id).unwrap().remaining_balance();
        assert!(rem > 0.0);
        let settled = db.record_payment(order.id, rem, PaymentMethod::Cash, recep.id).unwrap();
        assert!(settled.remaining_balance() < 0.01);

        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let rev = db.get_revenue_summary(&today, &today).unwrap();
        assert_eq!(rev.order_count, 1);
        assert!((rev.total_collected - settled.total_amount).abs() < 0.01);

        // 8. Generate Real PDFs (A4 Bilingual RTL Lab Report, Intake Receipt, Daily Revenue)
        let cfg = ReportTemplateConfig::default();
        let lab_pdf = generate_lab_report(&lab, &cfg, &settled, &saved_results).unwrap();
        assert!(lab_pdf.pdf_bytes.starts_with(b"%PDF-"));

        let items = db.list_order_items(order.id).unwrap();
        let receipt_pdf = generate_intake_receipt(&lab, &cfg, &settled, &items, Language::Arabic).unwrap();
        assert!(receipt_pdf.pdf_bytes.starts_with(b"%PDF-"));

        let rev_pdf = generate_revenue_report(&lab, &rev, Language::Arabic).unwrap();
        assert!(rev_pdf.pdf_bytes.starts_with(b"%PDF-"));
    }
}
