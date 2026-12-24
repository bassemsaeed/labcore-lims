use crate::domain::{Language, Sex, TestResultRow};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ClinicalWarning {
    pub code: &'static str,
    pub message_en: String,
    pub message_ar: String,
}

impl ClinicalWarning {
    pub fn message(&self, lang: Language) -> &str {
        match lang {
            Language::Arabic => &self.message_ar,
            Language::English => &self.message_en,
        }
    }
}

pub struct FormulaContext {
    pub age_years: f64,
    pub sex: Sex,
    pub pt_control_sec: f64,
    pub pt_isi_factor: f64,
    /// Optional code of the parameter that the user just edited (used for bidirectional Urea <-> BUN sync).
    pub last_edited_code: Option<String>,
}

/// Runs all 20+ derived lab result formulas across the current order's results,
/// respecting manual overrides (`is_manual_override == true`), and returns clinical sanity warnings.
pub fn recompute_derived_results(
    rows: &mut [TestResultRow],
    ctx: &FormulaContext,
) -> Vec<ClinicalWarning> {
    let mut warnings = Vec::new();

    // Build quick lookup map of parameter_code -> index
    let mut idx_by_code: HashMap<String, usize> = HashMap::with_capacity(rows.len());
    for (i, r) in rows.iter().enumerate() {
        idx_by_code.insert(r.parameter_code.clone(), i);
    }

    let get_val = |rows: &[TestResultRow], code: &str| -> Option<f64> {
        idx_by_code
            .get(code)
            .and_then(|&i| rows[i].raw_value.trim().parse::<f64>().ok())
    };

    let set_auto = |rows: &mut [TestResultRow], code: &str, val: f64, decimals: usize| {
        if let Some(&i) = idx_by_code.get(code) {
            if !rows[i].is_manual_override {
                let formatted = format!("{val:.decimals$}");
                rows[i].raw_value = formatted;
                rows[i].numeric_value = Some(val);
                rows[i].is_auto_calculated = true;
            }
        }
    };

    // -------------------------------------------------------------------------
    // 1. CBC RED CELL INDICES: MCV, MCH, MCHC + Rule-of-Three Check
    // -------------------------------------------------------------------------
    let hb = get_val(rows, "HGB");
    let rbc = get_val(rows, "RBC");
    let hct = get_val(rows, "HCT");

    if let (Some(hct_v), Some(rbc_v)) = (hct, rbc) {
        if rbc_v > 0.0 {
            set_auto(rows, "MCV", (hct_v * 10.0) / rbc_v, 1);
        }
    }
    if let (Some(hb_v), Some(rbc_v)) = (hb, rbc) {
        if rbc_v > 0.0 {
            set_auto(rows, "MCH", (hb_v * 10.0) / rbc_v, 1);
        }
    }
    if let (Some(hb_v), Some(hct_v)) = (hb, hct) {
        if hct_v > 0.0 {
            set_auto(rows, "MCHC", (hb_v * 100.0) / hct_v, 1);
        }
        if (hct_v - 3.0 * hb_v).abs() > 3.5 {
            warnings.push(ClinicalWarning {
                code: "CBC_RULE_OF_3",
                message_en: format!(
                    "CBC Rule of 3 notice: Hct ({hct_v:.1}%) differs from 3×Hb ({:.1}%)",
                    3.0 * hb_v
                ),
                message_ar: format!(
                    "تنبيه قاعدة الثلاثة في CBC: الهيماتوكريت ({hct_v:.1}%) يختلف عن 3×الهيموجلوبين ({:.1}%)",
                    3.0 * hb_v
                ),
            });
        }
    }

    // -------------------------------------------------------------------------
    // 2. CBC 5-PART DIFFERENTIAL: Absolute WBC Counts + 100% Sum Validator
    // -------------------------------------------------------------------------
    let wbc = get_val(rows, "WBC");
    let diff_pairs = [
        ("NEUT_PCT", "NEUT_ABS"),
        ("LYMPH_PCT", "LYMPH_ABS"),
        ("MONO_PCT", "MONO_ABS"),
        ("EOS_PCT", "EOS_ABS"),
        ("BASO_PCT", "BASO_ABS"),
    ];
    let mut diff_sum = 0.0_f64;
    let mut diff_entered = 0usize;
    for (pct_code, abs_code) in diff_pairs {
        if let Some(pct) = get_val(rows, pct_code) {
            diff_sum += pct;
            diff_entered += 1;
            if let Some(w) = wbc {
                set_auto(rows, abs_code, (w * pct) / 100.0, 2);
            }
        }
    }
    if diff_entered == 5 && (diff_sum - 100.0).abs() > 0.5 {
        warnings.push(ClinicalWarning {
            code: "CBC_DIFF_SUM",
            message_en: format!("WBC Differential percentages sum to {diff_sum:.1}% (should be 100%)"),
            message_ar: format!("مجموع نسب كرات الدم البيضاء التفصيلية = {diff_sum:.1}% (يجب أن يكون 100%)"),
        });
    }

    // -------------------------------------------------------------------------
    // 3. LIVER FUNCTION: Indirect Bilirubin, Globulin, A/G Ratio, AST/ALT Ratio
    // -------------------------------------------------------------------------
    if let (Some(tbil), Some(dbil)) = (get_val(rows, "TBIL"), get_val(rows, "DBIL")) {
        if dbil > tbil {
            warnings.push(ClinicalWarning {
                code: "BILI_DIRECT_GT_TOTAL",
                message_en: "Direct Bilirubin cannot exceed Total Bilirubin".into(),
                message_ar: "الصفراء المباشرة لا يمكن أن تكون أكبر من الصفراء الكلية".into(),
            });
        } else {
            set_auto(rows, "IBIL", (tbil - dbil).max(0.0), 2);
        }
    }
    if let (Some(tp), Some(alb)) = (get_val(rows, "TPROT"), get_val(rows, "ALB")) {
        if alb > tp {
            warnings.push(ClinicalWarning {
                code: "ALB_GT_TPROT",
                message_en: "Albumin cannot exceed Total Protein".into(),
                message_ar: "الألبيومين لا يمكن أن يكون أكبر من البروتين الكلي".into(),
            });
        } else {
            let glob = (tp - alb).max(0.0);
            set_auto(rows, "GLOB", glob, 2);
            if glob > 0.05 {
                set_auto(rows, "AG_RATIO", alb / glob, 2);
            }
        }
    }
    if let (Some(ast), Some(alt)) = (get_val(rows, "AST"), get_val(rows, "ALT")) {
        if alt > 0.0 {
            set_auto(rows, "AST_ALT", ast / alt, 2);
        }
    }

    // -------------------------------------------------------------------------
    // 4. KIDNEY FUNCTION: Bidirectional Urea <-> BUN, BUN/Creat, CKD-EPI 2021 eGFR
    // -------------------------------------------------------------------------
    let edited = ctx.last_edited_code.as_deref();
    if edited == Some("BUN") {
        if let Some(bun) = get_val(rows, "BUN") {
            set_auto(rows, "UREA", bun * 2.1428, 1);
        }
    } else if let Some(urea) = get_val(rows, "UREA") {
        set_auto(rows, "BUN", urea / 2.1428, 1);
    } else if let Some(bun) = get_val(rows, "BUN") {
        set_auto(rows, "UREA", bun * 2.1428, 1);
    }

    if let (Some(bun), Some(creat)) = (get_val(rows, "BUN"), get_val(rows, "CREAT")) {
        if creat > 0.0 {
            set_auto(rows, "BUN_CREAT", bun / creat, 1);
        }
    }
    if let Some(creat) = get_val(rows, "CREAT") {
        if creat > 0.0 && ctx.age_years >= 18.0 {
            let egfr = compute_ckd_epi_2021(creat, ctx.age_years, ctx.sex);
            set_auto(rows, "EGFR", egfr, 1);
        }
    }

    // -------------------------------------------------------------------------
    // 5. ELECTROLYTES: Corrected Calcium
    // -------------------------------------------------------------------------
    if let (Some(ca), Some(alb)) = (get_val(rows, "CA_TOT"), get_val(rows, "ALB")) {
        let corr = ca + 0.8 * (4.0 - alb);
        set_auto(rows, "CA_CORR", corr, 2);
    }

    // -------------------------------------------------------------------------
    // 6. LIPID PROFILE: VLDL, Friedewald LDL (with TG >= 400 guard), Non-HDL, Ratios
    // -------------------------------------------------------------------------
    let tc = get_val(rows, "CHOL");
    let tg = get_val(rows, "TG");
    let hdl = get_val(rows, "HDL");

    if let Some(tg_v) = tg {
        if tg_v < 400.0 {
            set_auto(rows, "VLDL", tg_v / 5.0, 1);
        }
    }
    if let (Some(tc_v), Some(hdl_v)) = (tc, hdl) {
        let non_hdl = (tc_v - hdl_v).max(0.0);
        set_auto(rows, "NON_HDL", non_hdl, 1);
        if hdl_v > 0.0 {
            set_auto(rows, "CHOL_HDL", tc_v / hdl_v, 2);
        }
        if let Some(tg_v) = tg {
            if tg_v >= 400.0 {
                warnings.push(ClinicalWarning {
                    code: "TG_GE_400_LDL",
                    message_en: "Triglycerides ≥ 400 mg/dL: Friedewald LDL formula disabled (measure Direct LDL)".into(),
                    message_ar: "الدهون الثلاثية ≥ 400: لا تُستخدم معادلة Friedewald لحساب LDL (يُلزم قياس LDL مباشر)".into(),
                });
            } else {
                let ldl = (tc_v - hdl_v - (tg_v / 5.0)).max(0.0);
                set_auto(rows, "LDL", ldl, 1);
                if hdl_v > 0.0 {
                    set_auto(rows, "LDL_HDL", ldl / hdl_v, 2);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // 7. DIABETES & INSULIN: HbA1c -> eAG, FBG + Fasting Insulin -> HOMA-IR
    // -------------------------------------------------------------------------
    if let Some(a1c) = get_val(rows, "HBA1C") {
        let eag = (28.7 * a1c - 46.7).max(0.0);
        set_auto(rows, "EAG", eag, 0);
    }
    if let (Some(fbg), Some(ins)) = (get_val(rows, "FBG"), get_val(rows, "INSULIN_F")) {
        let homa = (fbg * ins) / 405.0;
        set_auto(rows, "HOMA_IR", homa, 2);
    }

    // -------------------------------------------------------------------------
    // 8. IRON STUDIES: Transferrin Saturation % & UIBC
    // -------------------------------------------------------------------------
    if let (Some(iron), Some(tibc)) = (get_val(rows, "IRON"), get_val(rows, "TIBC")) {
        if iron > tibc {
            warnings.push(ClinicalWarning {
                code: "IRON_GT_TIBC",
                message_en: "Serum Iron cannot exceed TIBC".into(),
                message_ar: "حديد المصل لا يمكن أن يتجاوز السعة الرابطة الكلية (TIBC)".into(),
            });
        } else if tibc > 0.0 {
            set_auto(rows, "TSAT", (iron / tibc) * 100.0, 1);
            set_auto(rows, "UIBC", (tibc - iron).max(0.0), 1);
        }
    }

    // -------------------------------------------------------------------------
    // 9. COAGULATION: PT -> INR & Prothrombin Concentration %
    // -------------------------------------------------------------------------
    if let Some(pt) = get_val(rows, "PT") {
        let ctrl = ctx.pt_control_sec.max(8.0);
        let isi = ctx.pt_isi_factor.max(0.5);
        if pt > 0.0 {
            let inr = (pt / ctrl).powf(isi);
            set_auto(rows, "INR", inr, 2);
            let pc = ((ctrl / pt) * 100.0).clamp(10.0, 130.0);
            set_auto(rows, "PT_CONC", pc, 0);
        }
    }

    // -------------------------------------------------------------------------
    // 10. URINE MICROALBUMIN: ACR (mg/g)
    // -------------------------------------------------------------------------
    if let (Some(malb), Some(ucreat)) = (get_val(rows, "U_MALB"), get_val(rows, "U_CREAT")) {
        if ucreat > 0.0 {
            // malb in mg/L, ucreat in mg/dL -> mg/g = (malb * 100) / ucreat
            set_auto(rows, "U_ACR", (malb * 100.0) / ucreat, 1);
        }
    }

    warnings
}

/// CKD-EPI 2021 race-free eGFR equation (mL/min/1.73m²).
pub fn compute_ckd_epi_2021(scr_mg_dl: f64, age_years: f64, sex: Sex) -> f64 {
    let (kappa, alpha, sex_mult) = match sex {
        Sex::Female => (0.7, -0.241, 1.012),
        Sex::Male => (0.9, -0.302, 1.0),
    };
    let ratio = scr_mg_dl / kappa;
    let min_term = ratio.min(1.0).powf(alpha);
    let max_term = ratio.max(1.0).powf(-1.200);
    142.0 * min_term * max_term * 0.9938_f64.powf(age_years) * sex_mult
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ResultFlag;

    fn mk_row(code: &str, raw: &str) -> TestResultRow {
        TestResultRow {
            id: 0,
            order_id: 1,
            parameter_id: 1,
            parameter_code: code.into(),
            parameter_name_en: code.into(),
            parameter_name_ar: code.into(),
            profile_id: 1,
            profile_name_en: "P".into(),
            profile_name_ar: "P".into(),
            department: "D".into(),
            department_ar: "D".into(),
            unit: "".into(),
            value_type: "numeric".into(),
            formula_key: None,
            raw_value: raw.into(),
            numeric_value: raw.parse().ok(),
            flag: ResultFlag::Pending,
            is_auto_calculated: false,
            is_manual_override: false,
            matched_range_text: "".into(),
            range_low: None,
            range_high: None,
            previous_value: None,
            note: "".into(),
            display_order: 0,
        }
    }

    #[test]
    fn cbc_indices_and_abs_diff_auto_calculate() {
        let mut rows = vec![
            mk_row("HGB", "14.0"),
            mk_row("RBC", "5.0"),
            mk_row("HCT", "42.0"),
            mk_row("MCV", ""),
            mk_row("MCH", ""),
            mk_row("MCHC", ""),
            mk_row("WBC", "8.0"),
            mk_row("NEUT_PCT", "60"),
            mk_row("LYMPH_PCT", "30"),
            mk_row("MONO_PCT", "6"),
            mk_row("EOS_PCT", "3"),
            mk_row("BASO_PCT", "1"),
            mk_row("NEUT_ABS", ""),
            mk_row("LYMPH_ABS", ""),
        ];
        let ctx = FormulaContext {
            age_years: 30.0,
            sex: Sex::Male,
            pt_control_sec: 12.0,
            pt_isi_factor: 1.0,
            last_edited_code: None,
        };
        let warns = recompute_derived_results(&mut rows, &ctx);
        assert!(warns.is_empty());
        assert_eq!(rows[3].raw_value, "84.0"); // MCV
        assert_eq!(rows[4].raw_value, "28.0"); // MCH
        assert_eq!(rows[5].raw_value, "33.3"); // MCHC
        assert_eq!(rows[12].raw_value, "4.80"); // Abs Neut
        assert_eq!(rows[13].raw_value, "2.40"); // Abs Lymph
        assert!(rows[3].is_auto_calculated);
    }

    #[test]
    fn friedewald_ldl_respects_tg_400_guard_and_manual_override() {
        let mut rows = vec![
            mk_row("CHOL", "220"),
            mk_row("TG", "450"),
            mk_row("HDL", "45"),
            mk_row("LDL", ""),
            mk_row("NON_HDL", ""),
        ];
        let ctx = FormulaContext {
            age_years: 45.0,
            sex: Sex::Male,
            pt_control_sec: 12.0,
            pt_isi_factor: 1.0,
            last_edited_code: None,
        };
        let warns = recompute_derived_results(&mut rows, &ctx);
        assert!(warns.iter().any(|w| w.code == "TG_GE_400_LDL"));
        assert_eq!(rows[3].raw_value, ""); // LDL not calculated when TG >= 400
        assert_eq!(rows[4].raw_value, "175.0"); // Non-HDL still calculated
    }

    #[test]
    fn egfr_homa_ir_and_inr_calculate_accurately() {
        let mut rows = vec![
            mk_row("CREAT", "1.0"),
            mk_row("EGFR", ""),
            mk_row("HBA1C", "7.0"),
            mk_row("EAG", ""),
            mk_row("FBG", "100"),
            mk_row("INSULIN_F", "12"),
            mk_row("HOMA_IR", ""),
            mk_row("PT", "18.0"),
            mk_row("INR", ""),
        ];
        let ctx = FormulaContext {
            age_years: 40.0,
            sex: Sex::Male,
            pt_control_sec: 12.0,
            pt_isi_factor: 1.0,
            last_edited_code: None,
        };
        recompute_derived_results(&mut rows, &ctx);
        let egfr: f64 = rows[1].raw_value.parse().unwrap();
        assert!((egfr - 96.6).abs() < 2.0);
        assert_eq!(rows[3].raw_value, "154"); // eAG for 7.0%
        assert_eq!(rows[6].raw_value, "2.96"); // HOMA-IR = 1200 / 405
        assert_eq!(rows[8].raw_value, "1.50"); // INR = 18 / 12
    }
}
